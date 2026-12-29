// Ported from pkg/regex/l2_regex_fast_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/l2_regex_fast_tests.blood:5
pub fn l2_rfind_nl_scalar(mut d: &[u8], mut floor: usize, mut hit: usize) -> usize {
    let mut p: usize = hit;
    while (p > floor) {
        p = (p - 1);
        if ((d)[p] == 10u8) {
            return (p + 1);
        };
    }
    floor
}

// pkg/regex/l2_regex_fast_tests.blood:14
pub fn l2_span_eq(mut a: Option<Span>, mut b: Option<Span>) -> bool {
    match a {
        None => {
            matches!(b, None)
        }
        Some(sa) => match b {
            Some(sb) => ((sa.lo == sb.lo) && (sa.hi == sb.hi)),
            None => false,
        },
    }
}

// pkg/regex/l2_regex_fast_tests.blood:24
/// l2: fwd64 prefilter jumps match the slow concurrent oracle
#[test]
fn test_l2_regex_fast_tests_24() -> Result<(), TestError> {
    let mut pats: &[String] = &([
        "[a-z_][a-z0-9_]{12,}foo".to_owned(),
        "[a-z_][a-z0-9_]{12,}".to_owned(),
        "\\b[a-z_][a-z0-9_]{12,}foo\\b".to_owned(),
        "\\b[a-z_]{12,}\\b".to_owned(),
        "(?:[0-9]{4}-){3}[0-9]{4}".to_owned(),
        "[0-9]{4}x?-[0-9]{2}".to_owned(),
        "a[ab]{10}\\b".to_owned(),
    ]);
    let mut hays: &[String] = &([
        "".to_owned(),
        "zzzzzzzzzzzzzzzzzzzz".to_owned(),
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
        "aaaaaaaaaaaaaafoo".to_owned(),
        "x aaaaaaaaaaaaaafoo y".to_owned(),
        "aaaaaaaaaaaaaa\nfoo\n".to_owned(),
        "line one\naaaaaaaaaaaaaafoo tail".to_owned(),
        "2024-05-03 1999-01-31 2024x-05".to_owned(),
        "prefix abcdefghijklmno suffix".to_owned(),
        "aaaaaaaaaaaaaaaaaaaaaaaaéfoo".to_owned(),
        "é é é aaaaaaaaaaaaaafoo é".to_owned(),
        "a b c d e f g h i j k l m n o p foo".to_owned(),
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
            let mut hay: String = (hays)[hi].clone();
            let mut data: &[u8] = (hay).as_bytes();
            for from in 0..(data.len() + 1) {
                let mut fast: Option<Span> = if ((m.fwd.trans).len() > 0)
                    && ((m.un.trans).len() == 0)
                    && ((m.accepts).len() <= 64)
                {
                    bytes_search_fwd64(&(m), data, from)
                } else {
                    bytes_search_slow(&(m), data, from)
                };
                let mut slow: Option<Span> = bytes_search_slow(&(m), data, from);
                assert!(l2_span_eq(fast, slow));
                let mut direct: Option<Span> = find_at(&(m), &(hay), from);
                assert!(l2_span_eq(direct, slow));
            }
        }
    }
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:68
/// l2: fwd64 overflow prefilter preserves word boundaries and line anchors
#[test]
fn test_l2_regex_fast_tests_68() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile(
        "[a-z_][a-z0-9_]{12,}foo",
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
        ((((m.fwd.trans).len() > 0) && ((m.un.trans).len() == 0)) && ((m.accepts).len() <= 64))
    );
    let mut hay: String = "short\n\nxxxxxxxxxxxxxxxxfoo\nword aaaaaaaaaaaaaafoo end\n".to_owned();
    let mut got: Option<Span> = find(&(m), &(hay));
    assert!(matches!(got, Some(Span { lo: 7, hi: 26 })));
    assert!(matches!(
        find_at(&(m), &(hay), 26),
        Some(Span { lo: 32, hi: 49 })
    ));
    let mut wb: Matcher = (Matcher_compile(
        "\\b[a-z_][a-z0-9_]{12,}foo\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut why: String = "z aaaaaaaaaaaaaafoo\nzaaaaaaaaaaaaaaafoo b\n".to_owned();
    assert!(matches!(find(&(wb), &(why)), Some(Span { lo: 2, hi: 19 })));
    let mut ml: Matcher = (Matcher_compile(
        "(?m)^[a-z_][a-z0-9_]{12,}foo$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mh: String = "x\n  aaaaaaaaaaaaaafoo\naaaaaaaaaaaaaafoo\nzzz".to_owned();
    assert!(matches!(find(&(ml), &(mh)), Some(Span { lo: 22, hi: 39 })));
    assert!(((Matcher_captures_all(&(ml), &(mh))).len() == 1));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(ml), &(mh)))[0]), 0),
        Some((22, 39))
    ));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:87
/// l2: rfind_nl_after SIMD matches scalar on every floor and hit
#[test]
fn test_l2_regex_fast_tests_87() -> Result<(), TestError> {
    let mut data: Bytes = Vec::<u8>::new();
    for i in 0..140 {
        if ((((((((i == 0) || (i == 31)) || (i == 32)) || (i == 33)) || (i == 63)) || (i == 64))
            || (i == 95))
            || (i == 127))
        {
            (data).push(10u8);
        } else {
            (data).push((65u8 + ((i % 26) as u8)));
        };
    }
    let mut d: &[u8] = (data).as_slice();
    for hit in 0..(d.len() + 1) {
        for floor in 0..(hit + 1) {
            let mut want: usize = l2_rfind_nl_scalar(d, floor, hit);
            let mut got: usize = rfind_nl_after(d, floor, hit);
            assert!((got == want));
        }
    }
    let mut flat: Bytes = Vec::<u8>::new();
    for i in 0..1031 {
        (flat).push((97u8 + ((i % 26) as u8)));
    }
    let mut fd: &[u8] = (flat).as_slice();
    for floor in ([0usize, 1, 31, 32, 100, 777, 999, 1030]).iter().cloned() {
        for hit in ([floor, (floor + 1), 32, 33, 500, 1000, 1030, 1031])
            .iter()
            .cloned()
        {
            if (floor <= hit) && (hit <= fd.len()) {
                assert!((rfind_nl_after(fd, floor, hit) == floor));
            };
        }
    }
    let mut one: Bytes = Vec::<u8>::new();
    for _i in 0..600 {
        (one).push(b'x');
    }
    (one).push(10u8);
    for _i in 0..600 {
        (one).push(b'y');
    }
    (one).push(10u8);
    for _i in 0..47 {
        (one).push(b'z');
    }
    let mut od: &[u8] = (one).as_slice();
    assert!((od.len() == 1249));
    assert!((rfind_nl_after(od, 0, od.len()) == 1202));
    assert!((rfind_nl_after(od, 601, od.len()) == 1202));
    assert!((rfind_nl_after(od, 0, 1200) == 601));
    assert!((rfind_nl_after(od, 610, 1240) == 1202));
    assert!((rfind_nl_after(od, 1220, od.len()) == 1220));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:131
/// l2: pike captures keep leftmost-first slots across failing branches
#[test]
fn test_l2_regex_fast_tests_131() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile(
        "(a|ab)(c|bcd)(d*)",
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
        Captures_group(&((Matcher_captures_all(&(m), "abcd"))[0]), 0),
        Some((0, 4))
    ));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(m), "abcd"))[0]), 1),
        Some((0, 1))
    ));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(m), "abcd"))[0]), 2),
        Some((1, 4))
    ));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(m), "abcd"))[0]), 3),
        Some((4, 4))
    ));
    let mut lazy: Matcher = (Matcher_compile(
        "(a+?)(a+?)(a+)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut c = (Matcher_captures_all(&(lazy), "aaaaa"))[0].clone();
    assert!(matches!(Captures_group(&(c), 0), Some((0, 5))));
    assert!(matches!(Captures_group(&(c), 1), Some((0, 1))));
    assert!(matches!(Captures_group(&(c), 2), Some((1, 2))));
    assert!(matches!(Captures_group(&(c), 3), Some((2, 5))));
    let mut alt: Matcher = (Matcher_compile(
        "(?:(x)(y|yz)|(xz))(z)?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut ca = (Matcher_captures_all(&(alt), "xyz"))[0].clone();
    assert!(matches!(Captures_group(&(ca), 0), Some((0, 3))));
    assert!(matches!(Captures_group(&(ca), 1), Some((0, 1))));
    assert!(matches!(Captures_group(&(ca), 2), Some((1, 2))));
    assert!(matches!(Captures_group(&(ca), 3), None));
    assert!(matches!(Captures_group(&(ca), 4), Some((2, 3))));
    let mut raw: Matcher = (Matcher_compile(
        "(\\xff|[a-z]+?)(b|bc)?",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut rb = (pike_captures_all_bytes(&(raw), b"\xffbc"))[0].clone();
    assert!(matches!(Captures_group(&(rb), 0), Some((0, 2))));
    assert!(matches!(Captures_group(&(rb), 1), Some((0, 1))));
    assert!(matches!(Captures_group(&(rb), 2), Some((1, 2))));
    let mut big: String = "".to_owned();
    for _i in 0..200 {
        (big).push_str("ab");
    }
    let mut rep: Matcher = (Matcher_compile(
        "(?:ab|a)(b+?)d?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut always = format!("{}c", big);
    let mut cr = Matcher_captures_all(&(rep), &(always));
    assert!(((cr).len() == 200));
    for i in 0..(cr).len() {
        let mut g0 = Captures_get(&((cr)[i]), 0);
        if let Some(s0) = (g0) {
            assert!(((s0.lo == (i * 2)) && (s0.hi == ((i * 2) + 2))));
        } else {
            assert!(false);
        };
        let mut g1 = Captures_get(&((cr)[i]), 1);
        if let Some(s1) = (g1) {
            assert!(((s1.lo == ((i * 2) + 1)) && (s1.hi == ((i * 2) + 2))));
        } else {
            assert!(false);
        };
    }
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:182
/// l2: fwd64 inner-anchor watermark stays linear on a long idle line
#[test]
fn test_l2_regex_fast_tests_182() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile(
        "[a-z_][a-z0-9_]{12,}foo",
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
        ((((m.fwd.trans).len() > 0) && ((m.un.trans).len() == 0)) && ((m.accepts).len() <= 64))
    );
    let mut no: Bytes = Vec::<u8>::new();
    for _i in 0..262_144 {
        (no).push(b' ');
    }
    (no).extend_from_slice(("foo").as_bytes());
    let mut no_bytes: &[u8] = (no).as_slice();
    let mut no_text: String = String::from_utf8_lossy(no_bytes).into_owned();
    let mut yes: Bytes = Vec::<u8>::new();
    for _i in 0..262_144 {
        (yes).push(b' ');
    }
    (yes).extend_from_slice(("abcdefghijklmfoo").as_bytes());
    let mut yes_bytes: &[u8] = (yes).as_slice();
    let mut yes_text: String = String::from_utf8_lossy(yes_bytes).into_owned();
    let mut t0: usize = std_perf_now_ns();
    assert!(matches!(bytes_search_fwd64(&(m), no_bytes, 0), None));
    assert!(matches!(find(&(m), &(no_text)), None));
    assert!(matches!(
        bytes_search_fwd64(&(m), yes_bytes, 0),
        Some(Span {
            lo: 262_144,
            hi: 262_160
        })
    ));
    assert!(matches!(
        find(&(m), &(yes_text)),
        Some(Span {
            lo: 262_144,
            hi: 262_160
        })
    ));
    let mut dt: usize = (std_perf_now_ns() - t0);
    assert!((dt < 2_000_000_000usize));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:204
pub fn l2_spans_eq(mut a: &Vec<Span>, mut b: &Vec<Span>) -> bool {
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

// pkg/regex/l2_regex_fast_tests.blood:214
pub fn l2_oracle_find_all(mut m: &Matcher, mut d: &[u8], mut out: &mut Vec<Span>) -> () {
    (*out).clear();
    let mut at: usize = 0usize;
    let mut last_end: Option<usize> = None;
    while (at <= d.len()) {
        match search_at(&(*m), d, at, false) {
            Some(sp) => {
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode(d, sp.lo, (*m).prog.byte_mode);
                } else {
                    (*out).push(sp);
                    last_end = Some(sp.hi);
                    at = pike_advance_mode(d, sp, (*m).prog.byte_mode);
                };
            }
            None => break,
        };
    }
}

// pkg/regex/l2_regex_fast_tests.blood:234
/// l2: find_all_lead_exact_into and rarest-byte exact literal match search_at across boundaries, anchors, UTF-8, and fallbacks
#[test]
fn test_l2_regex_fast_tests_234() -> Result<(), TestError> {
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut pats: Vec<String> = vec![
        "ab".to_owned(),
        "abc".to_owned(),
        "abcd".to_owned(),
        "abcdefg".to_owned(),
        "abcdefgh".to_owned(),
        "2026-12-10T".to_owned(),
        "0123456789abcdef".to_owned(),
        "0123456789abcdefG".to_owned(),
        "0123456789abcdef01234567".to_owned(),
        "ab[0-9]+".to_owned(),
        "abcd[0-9]".to_owned(),
        "abcdefgh[a-z]+".to_owned(),
        "2026-12-10T[0-9]{2}:[0-9]{2}:[0-9]{2}Z".to_owned(),
        "0123456789abcdef[0-9]".to_owned(),
        "0123456789abcdefG[0-9]".to_owned(),
        "0123456789abcdef01234567[0-9]".to_owned(),
        "foo$".to_owned(),
        "foo(bar)?".to_owned(),
        "aaab".to_owned(),
        "aba".to_owned(),
        "foo\\b".to_owned(),
    ];
    let mut hay: Bytes = Vec::<u8>::new();
    (hay).extend_from_slice(
        ("xxab12 xxabc xxabcd9 xxabcdefg xxabcdefghzz 2026-12-10T00:59:59Z ").as_bytes(),
    );
    (hay).extend_from_slice(
        ("0123456789abcdef3 0123456789abcdefG7 0123456789abcdef012345679 ").as_bytes(),
    );
    (hay).extend_from_slice(("aaaab ababa foo foobar foo").as_bytes());
    let mut hd: &[u8] = (hay).as_slice();
    for p in (pats).iter().cloned() {
        let mut m: Matcher = (Matcher_compile_with_unicode(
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
        (got).clear();
        Matcher_find_all_bytes_into(&(m), hd, &mut (got));
        l2_oracle_find_all(&(m), hd, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut m11: Matcher = (Matcher_compile_with_unicode(
        "2026-12-10T[0-9]",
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
    let mut base11: &[u8] = b"2026-12-10T5";
    for k in 0..11 {
        let mut buf11: Bytes = Vec::<u8>::new();
        (buf11).extend_from_slice(base11);
        (buf11)[k] = ((base11)[k] ^ 1u8);
        (got).clear();
        Matcher_find_all_bytes_into(&(m11), &((buf11).as_slice()), &mut (got));
        assert!(((got).len() == 0usize));
    }
    let mut m_ts: Matcher = (Matcher_compile_with_unicode(
        "2026-12-10T[0-9]{2}",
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
    let mut lit13: &[u8] = b"2026-12-10T42";
    for len in 0..=270 {
        let mut b: Bytes = Vec::<u8>::with_capacity(len);
        for _i in 0..len {
            (b).push(b'.');
        }
        if (len >= 13) {
            let mut p0: usize = (len - 13);
            for j in 0..13 {
                (b)[(p0 + j)] = (lit13)[j];
            }
        };
        (got).clear();
        Matcher_find_all_bytes_into(&(m_ts), &((b).as_slice()), &mut (got));
        l2_oracle_find_all(&(m_ts), &((b).as_slice()), &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut adv_t: Bytes = Vec::<u8>::new();
    for _i in 0..120 {
        (adv_t).push(b'T');
    }
    (adv_t).extend_from_slice(("2026-12-10T11").as_bytes());
    for _i in 0..120 {
        (adv_t).push(b'T');
    }
    (adv_t).extend_from_slice(("2026-12-10T22").as_bytes());
    (got).clear();
    Matcher_find_all_bytes_into(&(m_ts), &((adv_t).as_slice()), &mut (got));
    l2_oracle_find_all(&(m_ts), &((adv_t).as_slice()), &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 2usize)));
    let mut m_long: Matcher = (Matcher_compile_with_unicode(
        "foo[a-z]*bar",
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
    let mut lb: Bytes = Vec::<u8>::new();
    (lb).extend_from_slice(("fooxbar foo").as_bytes());
    for _i in 0..300 {
        (lb).push(b'z');
    }
    (lb).extend_from_slice((" fooybar foo").as_bytes());
    for _i in 0..300 {
        (lb).push(b'q');
    }
    (lb).extend_from_slice(("bar").as_bytes());
    (got).clear();
    Matcher_find_all_bytes_into(&(m_long), &((lb).as_slice()), &mut (got));
    l2_oracle_find_all(&(m_long), &((lb).as_slice()), &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 3usize)));
    let mut m_f1a: Matcher = (Matcher_compile_with_unicode(
        "ab([ab]*Z)?",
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
    let mut m_f1b: Matcher = (Matcher_compile_with_unicode(
        "ab[a-z]*$",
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
    let mut rep_ab: Bytes = Vec::<u8>::with_capacity(4000);
    for _i in 0..1000 {
        (rep_ab).extend_from_slice(("ab").as_bytes());
    }
    (rep_ab).push(b'!');
    let mut rd: &[u8] = (rep_ab).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_f1a), rd, &mut (got));
    l2_oracle_find_all(&(m_f1a), rd, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 1000usize)));
    (got).clear();
    Matcher_find_all_bytes_into(&(m_f1b), rd, &mut (got));
    l2_oracle_find_all(&(m_f1b), rd, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 0usize)));
    (got).clear();
    Matcher_find_all_bytes_into(&(m_ts), b"2026-12-10T1", &mut (got));
    assert!(((got).len() == 0usize));
    let mut m_uni: Matcher = (Matcher_compile(
        "foo.",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut ub: Bytes = Vec::<u8>::new();
    (ub).push(0xffu8);
    (ub).extend_from_slice(("fooé").as_bytes());
    (got).clear();
    Matcher_find_all_bytes_into(&(m_uni), &((ub).as_slice()), &mut (got));
    l2_oracle_find_all(&(m_uni), &((ub).as_slice()), &mut (want));
    assert!(l2_spans_eq(&(got), &(want)));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:333
/// l2: dead-tail checkpoint cache and 128B SIMD exact scanner match search_at across edges
#[test]
fn test_l2_regex_fast_tests_333() -> Result<(), TestError> {
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut m_ab: Matcher = (Matcher_compile_with_unicode(
        "ab([ab]*Z)?",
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
    let mut m_eof: Matcher = (Matcher_compile_with_unicode(
        "ab([ab]*$)?",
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
    let mut buf_no: Bytes = Vec::<u8>::with_capacity(4096);
    for _i in 0..1600 {
        (buf_no).extend_from_slice(("ab").as_bytes());
    }
    (buf_no).push(b'!');
    let mut dn: &[u8] = (buf_no).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_ab), dn, &mut (got));
    l2_oracle_find_all(&(m_ab), dn, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 1600usize)));
    (got).clear();
    Matcher_find_all_bytes_into(&(m_eof), dn, &mut (got));
    l2_oracle_find_all(&(m_eof), dn, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 1600usize)));
    let mut buf_mid: Bytes = Vec::<u8>::with_capacity(4096);
    for _i in 0..800 {
        (buf_mid).extend_from_slice(("ab").as_bytes());
    }
    (buf_mid).push(b'Z');
    for _i in 0..800 {
        (buf_mid).extend_from_slice(("ab").as_bytes());
    }
    (buf_mid).push(b'!');
    let mut dm: &[u8] = (buf_mid).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_ab), dm, &mut (got));
    l2_oracle_find_all(&(m_ab), dm, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 801usize)));
    let mut m_aa: Matcher = (Matcher_compile_with_unicode(
        "aa",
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
    let mut m_aba: Matcher = (Matcher_compile_with_unicode(
        "aba",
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
    let mut m_the: Matcher = (Matcher_compile_with_unicode(
        "the",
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
    let mut long_s: Bytes = Vec::<u8>::with_capacity(140);
    for i in 0..135 {
        (long_s).push(((97usize + (i % 23usize)) as u8));
    }
    let mut long_lit: String = (std_bytes_to_str(&((long_s).as_slice())))?;
    let mut m_long_lit: Matcher = (Matcher_compile_with_unicode(
        &(long_lit),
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
    for len in 60..=270 {
        let mut b: Bytes = Vec::<u8>::with_capacity(len);
        for i in 0..len {
            (b).push(if ((i % 5usize) == 0usize) {
                b'a'
            } else if ((i % 7usize) == 0usize) {
                b'h'
            } else {
                b'x'
            });
        }
        if (len >= 132) {
            (b)[126] = b't';
            (b)[127] = b'h';
            (b)[128] = b'e';
            (b)[62] = b'a';
            (b)[63] = b'b';
            (b)[64] = b'a';
            (b)[65] = b'b';
            (b)[66] = b'a';
            (b)[60] = b'a';
            (b)[61] = b'a';
        };
        let mut d: &[u8] = (b).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_aa), d, &mut (got));
        l2_oracle_find_all(&(m_aa), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        (got).clear();
        Matcher_find_all_bytes_into(&(m_aba), d, &mut (got));
        l2_oracle_find_all(&(m_aba), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        (got).clear();
        Matcher_find_all_bytes_into(&(m_the), d, &mut (got));
        l2_oracle_find_all(&(m_the), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        assert!((Matcher_is_match_bytes_at(&(m_the), d, 0) == ((want).len() > 0usize)));
        assert!(
            (Matcher_is_match_bytes_at(&(m_the), d, 10)
                == (matches!(search_at(&(m_the), d, 10, false), Some(_))))
        );
    }
    let mut ll_hay: Bytes = Vec::<u8>::with_capacity(600);
    for _i in 0..40 {
        (ll_hay).push(b'.');
    }
    (ll_hay).extend_from_slice(&((long_s).as_slice()));
    for _i in 0..150 {
        (ll_hay).push(b'.');
    }
    (ll_hay).extend_from_slice(&((long_s).as_slice()));
    let mut lld: &[u8] = (ll_hay).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_long_lit), lld, &mut (got));
    l2_oracle_find_all(&(m_long_lit), lld, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 2usize)));
    assert!(
        (Matcher_is_match_bytes_at(&(m_long_lit), lld, 0)
            && Matcher_is_match_bytes_at(&(m_long_lit), lld, 41))
    );
    assert!(!(Matcher_is_match_bytes_at(&(m_long_lit), lld, 326)));
    let mut needles: Vec<String> = Vec::<String>::with_capacity(70);
    let mut skip_needles: Vec<String> = Vec::<String>::with_capacity(70);
    for i in 0..70 {
        let mut p0: u8 = ((97usize + (i % 10usize)) as u8);
        let mut p1: u8 = ((97usize + ((i / 10usize) % 10usize)) as u8);
        let mut sb: Bytes = Vec::<u8>::new();
        (sb).push(p0);
        (sb).push(p1);
        (sb).extend_from_slice(("tok").as_bytes());
        (needles).push((std_bytes_to_str(&((sb).as_slice())))?);
        let mut kb: Bytes = Vec::<u8>::new();
        (kb).push(if ((i % 2usize) == 0usize) { b'q' } else { b'z' });
        (kb).push(p0);
        (kb).push(p1);
        (kb).extend_from_slice(("end").as_bytes());
        (skip_needles).push((std_bytes_to_str(&((kb).as_slice())))?);
    }
    let mut ac_p: AhoCorasick = match aho_build_fold(&((needles).clone()), false) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut ac_f: AhoCorasick = match aho_build_fold(&((needles).clone()), true) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut ac_s: AhoCorasick = match aho_build_fold(&((skip_needles).clone()), false) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut ah: &[u8] = b"........................................................................AAtok..bctok..zbcend..qaaend";
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_p), ah, 0),
        Some(Span { lo: 79, hi: 84 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_f), ah, 0),
        Some(Span { lo: 72, hi: 77 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_s), ah, 0),
        Some(Span { lo: 86, hi: 92 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_p), b"no matches anywhere inside this buffer at all", 0),
        None
    ));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:423
/// l2: direct 256-entry ASCII DFA table matches fallback across ASCII, UTF-8, and ill-formed bytes
#[test]
fn test_l2_regex_fast_tests_423() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut m_whole: Matcher = (Matcher_compile_with_unicode(
        r#"[a-z0-9]+(_[a-z0-9]+)*"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_anch: Matcher = (Matcher_compile_with_unicode(
        r#"^[a-zA-Z_]+[0-9]{2,4}$"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_plain1: Matcher = (Matcher_compile_with_unicode(
        r#"[a-zA-Z_]{3}[0-9]{2,3}"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_plain2: Matcher = (Matcher_compile_with_unicode(
        r#"\b\w{4,6}\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_plain2_u: Matcher = (Matcher_compile(
        r#"\b\w{4,6}\b"#,
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_range: Matcher = (Matcher_compile_with_unicode(
        r#"[a-z]{3}[0-9]{2}"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_email: Matcher = (Matcher_compile_with_unicode(
        r#"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_empty: Matcher = (Matcher_compile_with_unicode(
        r#"a*"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_b63: Matcher = (Matcher_compile_with_unicode(
        r#"[ab]{62}"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_b65: Matcher = (Matcher_compile_with_unicode(
        r#"[ab]{65}"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((m_whole.fwd.direct).len() >= 512usize));
    assert!(((m_plain1.un.direct).len() >= 512usize));
    assert!(((m_plain2.un.direct).len() >= 512usize));
    assert!(((m_plain2_u.un.direct).len() >= 512usize));
    assert!(((m_range.un.direct).len() >= 512usize));
    assert!(((m_email.un.direct).len() >= 512usize));
    assert!(((m_empty.un.direct).len() >= 512usize));
    assert!(((m_b65.fwd.direct).len() == 0usize));
    let mut inputs: &[&[u8]] = &([
        b"",
        b"a",
        b"abc12_def34",
        b"alpha_beta_99_end",
        b"alpha_beta_99_!",
        b"abc99 xyz1234 hello world! caf\xc3\xa912 na\xc3\xafve r\xc3\xa9sum\xc3\xa9",
        b"caf\xc3\xa9 ok \xffbad \x80\x81word12 a\xe2\x80\x94word \xf0\x9f\x98\x80test",
        b"line1\ncontact user+1@ex-ample.org and bad@x or a.b@c.co.uk\n\xff@foo.bar\n",
        b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        b"ababababababababababababababababababababababababababababababababab",
    ]);
    let mut ms: &[Matcher] = &([
        m_whole.clone(),
        m_anch.clone(),
        m_plain1.clone(),
        m_plain2.clone(),
        m_plain2_u.clone(),
        m_range.clone(),
        m_email.clone(),
        m_empty.clone(),
        (m_b63).clone(),
        m_b65.clone(),
    ]);
    for m in (ms).iter().cloned() {
        let mut fb: Matcher = (m).clone();
        fb.fwd.direct = Vec::<u16>::new();
        fb.un.direct = Vec::<u16>::new();
        for d in (inputs).iter().cloned() {
            assert!((matches_bytes(&(m), d) == matches_bytes(&(fb), d)));
            assert!(
                (Matcher_is_match_bytes_at(&(m), d, 0) == Matcher_is_match_bytes_at(&(fb), d, 0))
            );
            if (d.len() > 3usize) {
                assert!(
                    (Matcher_is_match_bytes_at(&(m), d, 3)
                        == Matcher_is_match_bytes_at(&(fb), d, 3))
                );
            };
            (got).clear();
            Matcher_find_all_bytes_into(&(m), d, &mut (got));
            (want).clear();
            Matcher_find_all_bytes_into(&(fb), d, &mut (want));
            assert!(l2_spans_eq(&(got), &(want)));
        }
    }
    let mut s61: Bytes = Vec::<u8>::with_capacity(61);
    let mut s62: Bytes = Vec::<u8>::with_capacity(62);
    for _ in 0..61 {
        (s61).push(b'a');
    }
    for _ in 0..62 {
        (s62).push(b'a');
    }
    assert!(
        (!(matches_bytes(&(m_b63), &((s61).as_slice())))
            && matches_bytes(&(m_b63), &((s62).as_slice())))
    );
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:485
/// l2: word-boundary find_all_lead_exact_into and cached probes match oracle
#[test]
fn test_l2_regex_fast_tests_485() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut m_wb: Matcher = (Matcher_compile_with_unicode(
        r#"\bSherlock\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_wbu: Matcher = (Matcher_compile(
        r#"\bSherlock\b"#,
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
        "Sherlock",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_nwb: Matcher = (Matcher_compile_with_unicode(
        r#"\Bfoo\B"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_end: Matcher = (Matcher_compile_with_unicode(
        r#"ab\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_tail: Matcher = (Matcher_compile_with_unicode(
        r#"\bfoo([ab]*Z)?"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m_wb.lead, LeadSkip::Exact { full: false, .. }));
    assert!(matches!(m_wbu.lead, LeadSkip::Exact { full: false, .. }));
    assert!(matches!(m_nwb.lead, LeadSkip::Exact { full: false, .. }));
    let mut hays: &[&[u8]] = &([b"Sherlock",b"Sherlock Sherlock!",b"xSherlock Sherlockx _Sherlock Sherlock_ Sherlock",b"xfooxfoox foo foox xfoo xfooy",b"ab abab xab abx",b"\xc3\xa9Sherlock Sherlock\xc3\xa9 \xe2\x80\x94Sherlock\xe2\x80\x94 \xffSherlock abc\x80Sherlock Sherlock\x80"]);
    for m in ([
        (m_wb).clone(),
        m_wbu.clone(),
        m_cw.clone(),
        m_nwb.clone(),
        m_end.clone(),
        (m_tail).clone(),
    ])
    .iter()
    .cloned()
    {
        for d in (hays).iter().cloned() {
            (got).clear();
            Matcher_find_all_bytes_into(&(m), d, &mut (got));
            l2_oracle_find_all(&(m), d, &mut (want));
            assert!(l2_spans_eq(&(got), &(want)));
            assert!((Matcher_is_match_bytes_at(&(m), d, 0) == ((want).len() > 0usize)));
        }
    }
    for len in 60..=270 {
        let mut b: Bytes = Vec::<u8>::with_capacity(len);
        for _ in 0..len {
            (b).push(b'.');
        }
        if (len >= 16) {
            let mut p0: &[u8] = b"Sherlock";
            for k in 0..8 {
                (b)[k] = (p0)[k];
                (b)[((len - 8) + k)] = (p0)[k];
            }
        };
        if (len >= 140) {
            let mut p0: &[u8] = b"Sherlock";
            for k in 0..8 {
                (b)[(60 + k)] = (p0)[k];
                (b)[(125 + k)] = (p0)[k];
            }
            (b)[59] = b'a';
            (b)[133] = b'b';
        };
        let mut d: &[u8] = (b).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_wb), d, &mut (got));
        l2_oracle_find_all(&(m_wb), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        assert!(
            (Matcher_is_match_bytes_at(&(m_wb), d, 10)
                == (matches!(search_at(&(m_wb), d, 10, false), Some(_))))
        );
    }
    let mut tb: Bytes = Vec::<u8>::with_capacity(700);
    (tb).extend_from_slice(("...foo").as_bytes());
    for _ in 0..200 {
        (tb).extend_from_slice(("ab").as_bytes());
    }
    (tb).extend_from_slice((" fooZ end").as_bytes());
    let mut td: &[u8] = (tb).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_tail), td, &mut (got));
    l2_oracle_find_all(&(m_tail), td, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 2usize)));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:547
/// l2: fused Teddy-prefilter find_all and 128B folded/64B merged-fat scanners match oracle
#[test]
fn test_l2_regex_fast_tests_547() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut m_slim: Matcher = (Matcher_compile_with_unicode(
        r#"\b(Sherlock|Holmes|Watson|Adler|Moriarty|Lestrade)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_slim_u: Matcher = (Matcher_compile(
        r#"\b(Sherlock|Holmes|Watson|Adler|Moriarty|Lestrade)\b"#,
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_fat10: Matcher = (Matcher_compile_with_unicode(
        r#"\b(Sherlock|Holmes|Watson|Adler|Moriarty|Lestrade|Twain|Hudson|Mycroft|Gregson)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_fat10_full: Matcher = (Matcher_compile_with_unicode(
        "Sherlock|Holmes|Watson|Adler|Moriarty|Lestrade|Twain|Hudson|Mycroft|Gregson",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_fat16: Matcher = (Matcher_compile_with_unicode(
        r#"\b(Sherlock|Holmes|Watson|Adler|Moriarty|Lestrade|Twain|Hudson|Mycroft|Gregson|Baskerville|Stapleton|Milverton|Morstan|Sholto|Hopkins)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_fold_pf: Matcher = (Matcher_compile_with_unicode(
        r#"(?i)\b(sherlock|holmes|watson|adler)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_ov: Matcher = (Matcher_compile_with_unicode(
        r#"(foo|foobar)[0-9]?"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_bail: Matcher = (Matcher_compile_with_unicode(
        r#"(foo|bar)([ab]*Z)?"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_lit_fold: Matcher = (Matcher_compile_with_unicode(
        r#"(?i)sherlock"#,
        &(u),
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
        "Sherlock|Watson",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_slim)) && !(Matcher_teddy_is_full(&(m_slim)))));
    assert!((Matcher_has_teddy(&(m_fat10)) && !(Matcher_teddy_is_full(&(m_fat10)))));
    assert!((Matcher_has_teddy(&(m_fat16)) && !(Matcher_teddy_is_full(&(m_fat16)))));
    let mut b: Bytes = Vec::<u8>::with_capacity(2048);
    (b).extend_from_slice(("Sherlock Holmes! xWatson Mycroft123 ").as_bytes());
    for _ in 0..80 {
        (b).extend_from_slice(("... ").as_bytes());
    }
    (b).extend_from_slice(
        ("Adler Moriarty Lestrade Twain Hudson Mycroft Gregson Baskerville Hopkins ").as_bytes(),
    );
    (b).extend_from_slice(("SHERLOCK holmes WaTsOn foobar7 foo foo3 foobar ").as_bytes());
    (b).extend_from_slice(
        b"\xc3\xa9Sherlock Watson\xc3\xa9 \xffWatson \xe2\x80\x94Holmes\xe2\x80\x94 ",
    );
    (b).extend_from_slice(("foo").as_bytes());
    for _ in 0..180 {
        (b).extend_from_slice(("ab").as_bytes());
    }
    (b).extend_from_slice((" barabZ! Sherlock").as_bytes());
    let mut d: &[u8] = (b).as_slice();
    for m in ([
        m_slim.clone(),
        m_slim_u.clone(),
        (m_fat10).clone(),
        (m_fat10_full).clone(),
        m_fat16.clone(),
        m_fold_pf.clone(),
        m_ov.clone(),
        m_bail.clone(),
        (m_lit_fold).clone(),
        m_cw.clone(),
    ])
    .iter()
    .cloned()
    {
        (got).clear();
        Matcher_find_all_bytes_into(&(m), d, &mut (got));
        l2_oracle_find_all(&(m), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    for len in 60..=270 {
        let mut s: Bytes = Vec::<u8>::with_capacity(len);
        for _ in 0..len {
            (s).push(b'.');
        }
        if (len >= 200) {
            let mut p1: &[u8] = b"ShErLoCk";
            let mut p2: &[u8] = b"Gregson";
            for k in 0..8 {
                (s)[(62 + k)] = (p1)[k];
                (s)[(126 + k)] = (p1)[k];
            }
            for k in 0..7 {
                (s)[((len - 7) + k)] = (p2)[k];
            }
        };
        let mut sd: &[u8] = (s).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_lit_fold), sd, &mut (got));
        l2_oracle_find_all(&(m_lit_fold), sd, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        (got).clear();
        Matcher_find_all_bytes_into(&(m_fat10_full), sd, &mut (got));
        l2_oracle_find_all(&(m_fat10_full), sd, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        (got).clear();
        Matcher_find_all_bytes_into(&(m_fat10), sd, &mut (got));
        l2_oracle_find_all(&(m_fat10), sd, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut m_la: Matcher = (Matcher_compile_with_unicode(
        r#"foo(?!b)[a-z]*$"#,
        &(u),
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
        ((matches_bytes(&(m_la), b"foocaz") && !(matches_bytes(&(m_la), b"foobar")))
            && !(matches_bytes(&(m_la), b"foobaz")))
    );
    let mut m_nil: Matcher = (Matcher_compile_with_unicode(
        r#"^$"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((matches_bytes(&(m_nil), b"") && !(matches_bytes(&(m_nil), b"a"))));
    let mut m_one: Matcher = (Matcher_compile_with_unicode(
        r#"abcd"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((matches_bytes(&(m_one), b"abcd") && !(matches_bytes(&(m_one), b"abce"))));
    let mut m_blow_ok: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile_with_unicode(
                r#"(a|b)*a(a|b){20}"#,
                &(u),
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
    assert!(m_blow_ok);
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:616
/// l2: lead-exact fast path matches longest-endpoint oracle across alternatives, boundaries, word edges, and 256B bail
#[test]
fn test_l2_regex_fast_tests_616() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut m_ab1: Matcher = (Matcher_compile_with_unicode(
        "ab(.|.a)",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_ab2: Matcher = (Matcher_compile_with_unicode(
        "ab(.a|.)",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m_ab1.lead, LeadSkip::Exact { full: false, .. }));
    assert!(matches!(m_ab2.lead, LeadSkip::Exact { full: false, .. }));
    assert!((!(Matcher_uses_pike(&(m_ab1))) && !(Matcher_has_teddy(&(m_ab1)))));
    assert!((!(Matcher_uses_pike(&(m_ab2))) && !(Matcher_has_teddy(&(m_ab2)))));
    let mut base: Bytes = Vec::<u8>::with_capacity(69);
    for _ in 0..63 {
        (base).push(b'.');
    }
    (base).extend_from_slice(("ab1ab2").as_bytes());
    let mut dbase: &[u8] = (base).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_ab1), dbase, &mut (got));
    l2_oracle_find_all(&(m_ab1), dbase, &mut (want));
    assert!(l2_spans_eq(&(got), &(want)));
    assert!(
        ((((got).len() == 1usize) && (((got)[0]).lo == 63usize)) && (((got)[0]).hi == 67usize))
    );
    assert!(Matcher_is_match_bytes_at(&(m_ab1), dbase, 63usize));
    assert!(!(Matcher_is_match_bytes_at(&(m_ab1), dbase, 67usize)));
    (got).clear();
    Matcher_find_all_bytes_into(&(m_ab2), dbase, &mut (got));
    l2_oracle_find_all(&(m_ab2), dbase, &mut (want));
    assert!(l2_spans_eq(&(got), &(want)));
    assert!(
        ((((got).len() == 1usize) && (((got)[0]).lo == 63usize)) && (((got)[0]).hi == 67usize))
    );
    let mut pspans1: Vec<Span> = pike_find_all_bytes(&(m_ab1), dbase);
    assert!(((pspans1).len() == 2usize));
    assert!(((((pspans1)[0]).lo == 63usize) && (((pspans1)[0]).hi == 66usize)));
    assert!(((((pspans1)[1]).lo == 66usize) && (((pspans1)[1]).hi == 69usize)));
    let mut pspans2: Vec<Span> = pike_find_all_bytes(&(m_ab2), dbase);
    assert!(
        ((((pspans2).len() == 1usize) && (((pspans2)[0]).lo == 63usize))
            && (((pspans2)[0]).hi == 67usize))
    );
    let mut ab1: &[u8] = b"ab1";
    for starts in 63usize..=65usize {
        let mut hlen: usize = (starts + 2usize);
        let mut b: Bytes = Vec::<u8>::with_capacity(hlen);
        for _ in 0..hlen {
            (b).push(b'.');
        }
        let mut d_abs: &[u8] = (b).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_ab1), d_abs, &mut (got));
        l2_oracle_find_all(&(m_ab1), d_abs, &mut (want));
        assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 0usize)));
        assert!(!(Matcher_is_match_bytes_at(&(m_ab1), d_abs, 0usize)));
        l2_write_bytes(&mut (b), (hlen - 3usize), ab1);
        let mut d_hit: &[u8] = (b).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_ab1), d_hit, &mut (got));
        l2_oracle_find_all(&(m_ab1), d_hit, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        assert!(
            ((((got).len() == 1usize) && (((got)[0]).lo == (hlen - 3usize)))
                && (((got)[0]).hi == hlen))
        );
        assert!(Matcher_is_match_bytes_at(&(m_ab1), d_hit, 0usize));
        assert!(Matcher_is_match_bytes_at(&(m_ab1), d_hit, (hlen - 3usize)));
    }
    let mut m_cross: Matcher = (Matcher_compile_with_unicode(
        "0123456789abcdef[0-9]",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m_cross.lead, LeadSkip::Exact { full: false, .. }));
    let mut cross_lit: &[u8] = b"0123456789abcdef7";
    let mut cb: Bytes = Vec::<u8>::with_capacity(128);
    for _ in 0..128 {
        (cb).push(b'.');
    }
    l2_write_bytes(&mut (cb), 60usize, cross_lit);
    let mut dc: &[u8] = (cb).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_cross), dc, &mut (got));
    l2_oracle_find_all(&(m_cross), dc, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 1usize)));
    assert!(((((got)[0]).lo == 60usize) && (((got)[0]).hi == 77usize)));
    let mut wb1: Matcher = (Matcher_compile_with_unicode(
        r#"\bab(.|.a)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut wb2: Matcher = (Matcher_compile_with_unicode(
        r#"\bab(.a|.)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(wb1.lead, LeadSkip::Exact { full: false, .. }));
    assert!(matches!(wb2.lead, LeadSkip::Exact { full: false, .. }));
    let mut wbb: Bytes = Vec::<u8>::with_capacity(70);
    for _ in 0..63 {
        (wbb).push(b'.');
    }
    (wbb).extend_from_slice(("ab1 ab2").as_bytes());
    let mut dwb: &[u8] = (wbb).as_slice();
    for mm in ([(wb1).clone(), (wb2).clone()]).iter().cloned() {
        (got).clear();
        Matcher_find_all_bytes_into(&(mm), dwb, &mut (got));
        l2_oracle_find_all(&(mm), dwb, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        assert!(((got).len() == 2usize));
        assert!(((((got)[0]).lo == 63usize) && (((got)[0]).hi == 66usize)));
        assert!(((((got)[1]).lo == 67usize) && (((got)[1]).hi == 70usize)));
        assert!(Matcher_is_match_bytes_at(&(mm), dwb, 0usize));
    }
    (wbb)[62usize] = b'x';
    let mut dwb2: &[u8] = (wbb).as_slice();
    for mm in ([(wb1).clone(), wb2.clone()]).iter().cloned() {
        (got).clear();
        Matcher_find_all_bytes_into(&(mm), dwb2, &mut (got));
        l2_oracle_find_all(&(mm), dwb2, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
        assert!(
            ((((got).len() == 1usize) && (((got)[0]).lo == 67usize)) && (((got)[0]).hi == 70usize))
        );
    }
    let mut m_bail: Matcher = (Matcher_compile_with_unicode(
        "ab[a-z]*bar",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m_bail.lead, LeadSkip::Exact { full: false, .. }));
    let mut bb: Bytes = Vec::<u8>::with_capacity(368);
    for _ in 0..63 {
        (bb).push(b'.');
    }
    (bb).extend_from_slice(("ab").as_bytes());
    for _ in 0..300 {
        (bb).push(b'a');
    }
    (bb).extend_from_slice(("bar").as_bytes());
    let mut db: &[u8] = (bb).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_bail), db, &mut (got));
    l2_oracle_find_all(&(m_bail), db, &mut (want));
    assert!(l2_spans_eq(&(got), &(want)));
    assert!(
        ((((got).len() == 1usize) && (((got)[0]).lo == 63usize)) && (((got)[0]).hi == 368usize))
    );
    let mut fields: (usize, u8, usize, u8) = match m_bail.lead {
        LeadSkip::Exact {
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
            ..
        } => (o1, c1, o2, c2),
        _ => {
            assert!(false);
            (0usize, 0u8, 0usize, 0u8)
        }
    };
    let (o1, c1, o2, c2) = fields;
    let mut nb: Bytes = Vec::<u8>::with_capacity(366);
    for _ in 0..63 {
        (nb).push(b'.');
    }
    (nb).extend_from_slice(("ab").as_bytes());
    for _ in 0..300 {
        (nb).push(b'a');
    }
    (nb).push(b'!');
    let mut dnb: &[u8] = (nb).as_slice();
    let mut direct: Vec<Span> = Vec::<Span>::new();
    let mut resume: usize = find_all_lead_exact_into(&(m_bail), dnb, o1, c1, o2, c2, &mut (direct));
    assert!(((resume == 63usize) && ((direct).len() == 0usize)));
    (got).clear();
    Matcher_find_all_bytes_into(&(m_bail), dnb, &mut (got));
    l2_oracle_find_all(&(m_bail), dnb, &mut (want));
    assert!((l2_spans_eq(&(got), &(want)) && ((got).len() == 0usize)));
    let mut m_bail2: Matcher = (Matcher_compile_with_unicode(
        "ab([a-z]*Z)?",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m_bail2.lead, LeadSkip::Exact { full: false, .. }));
    let mut bb2: Bytes = Vec::<u8>::with_capacity(366);
    for _ in 0..63 {
        (bb2).push(b'.');
    }
    (bb2).extend_from_slice(("ab").as_bytes());
    for _ in 0..300 {
        (bb2).push(b'a');
    }
    (bb2).push(b'!');
    let mut db2: &[u8] = (bb2).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_bail2), db2, &mut (got));
    l2_oracle_find_all(&(m_bail2), db2, &mut (want));
    assert!(l2_spans_eq(&(got), &(want)));
    assert!(
        ((((got).len() == 1usize) && (((got)[0]).lo == 63usize)) && (((got)[0]).hi == 65usize))
    );
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:758
pub fn l2_teddy_shape(mut m: &Matcher) -> (bool, bool, usize, bool) {
    match (*m).teddy.clone() {
        Some(td) => (td.fat, td.tbl.has_c2, td.count, td.fold),
        None => (false, false, 0usize, false),
    }
}

// pkg/regex/l2_regex_fast_tests.blood:765
pub fn l2_teddy_inline_c2(mut m: &Matcher) -> bool {
    match (*m).teddy.clone() {
        Some(td) => td.tbl.inline_c2,
        None => false,
    }
}

// pkg/regex/l2_regex_fast_tests.blood:772
/// l2: inline-c2 FatTeddy SIMD full scan and prefilter match oracle across chunk boundaries
#[test]
fn test_l2_regex_fast_tests_772() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut pat: String =
        "ERROR|WARN|NEEDLE_A|svc-07|svc-19|alpha|omega|theta|lambda|delta".to_owned();
    let mut m: Matcher = (Matcher_compile_with_unicode(
        &(pat),
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_wb: Matcher = (Matcher_compile_with_unicode(
        r#"\b(ERROR|WARN|NEEDLE_A|svc-07|svc-19|alpha|omega|theta|lambda|delta)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m)) && Matcher_teddy_is_full(&(m))));
    assert!((Matcher_has_teddy(&(m_wb)) && !(Matcher_teddy_is_full(&(m_wb)))));
    let (fat10, c2_10, n10, fold10) = l2_teddy_shape(&(m));
    assert!((((fat10 && c2_10) && !(fold10)) && (n10 == 10usize)));
    let (fat10w, c2_10w, n10w, fold10w) = l2_teddy_shape(&(m_wb));
    assert!((((fat10w && c2_10w) && !(fold10w)) && (n10w == 10usize)));
    let mut b: Bytes = Vec::<u8>::with_capacity(1500);
    (b).extend_from_slice(
        ("xERROR WARNx NEEDLE_A svc-07 svc-19 alpha omega theta lambda delta ").as_bytes(),
    );
    for _ in 0..30 {
        (b).extend_from_slice(("....").as_bytes());
    }
    (b).extend_from_slice(
        ("ERRORWARN NEEDLE_A! svc-19 alpha-beta omega_theta lambda delta").as_bytes(),
    );
    for _ in 0..20 {
        (b).extend_from_slice(("z").as_bytes());
    }
    (b).extend_from_slice(b"\xc3\xa9alpha\xc3\xa9 \xffomega \xe2\x80\x94theta\xe2\x80\x94 ");
    (b).extend_from_slice(("deltaWARN").as_bytes());
    let mut d: &[u8] = (b).as_slice();
    for mm in ([(m).clone(), (m_wb).clone()]).iter().cloned() {
        (got).clear();
        Matcher_find_all_bytes_into(&(mm), d, &mut (got));
        l2_oracle_find_all(&(mm), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut p24: String = "aa0|aa1|aa2|aa3|ab0|ab1|ab2|ab3|ac0|ac1|ac2|ac3|ad0|ad1|ad2|ad3|ae0|ae1|ae2|ae3|af0|af1|ag0|ag1".to_owned();
    let mut m24: Matcher = (Matcher_compile_with_unicode(
        &(p24),
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m24_wb: Matcher = (Matcher_compile_with_unicode(
        r#"\b(aa0|aa1|aa2|aa3|ab0|ab1|ab2|ab3|ac0|ac1|ac2|ac3|ad0|ad1|ad2|ad3|ae0|ae1|ae2|ae3|af0|af1|ag0|ag1)\b"#,
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m24)) && Matcher_teddy_is_full(&(m24))));
    assert!((Matcher_has_teddy(&(m24_wb)) && !(Matcher_teddy_is_full(&(m24_wb)))));
    let (fat24, c2_24, n24, fold24) = l2_teddy_shape(&(m24));
    assert!(((((fat24 && c2_24) && !(fold24)) && (n24 == 24usize)) && l2_teddy_inline_c2(&(m24))));
    let (fat24w, c2_24w, n24w, fold24w) = l2_teddy_shape(&(m24_wb));
    assert!(
        ((((fat24w && c2_24w) && !(fold24w)) && (n24w == 24usize))
            && l2_teddy_inline_c2(&(m24_wb)))
    );
    let mut b24: Bytes = Vec::<u8>::with_capacity(400);
    (b24).extend_from_slice(("xx aa0 aa1 ab2 ac3 ad0 ae1 af1 ag1 aa9 xaa0 ab3 ac9 ").as_bytes());
    for _ in 0..50 {
        (b24).extend_from_slice(("....").as_bytes());
    }
    (b24).extend_from_slice(("ae3 af0 ag0 aa0").as_bytes());
    let mut d24: &[u8] = (b24).as_slice();
    for mm in ([(m24).clone(), (m24_wb).clone()]).iter().cloned() {
        (got).clear();
        Matcher_find_all_bytes_into(&(mm), d24, &mut (got));
        l2_oracle_find_all(&(mm), d24, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut err: &[u8] = b"ERROR";
    for mm in ([(m).clone(), (m_wb).clone()]).iter().cloned() {
        for len in 0..=260usize {
            let mut s: Bytes = Vec::<u8>::with_capacity(len);
            for i in 0..len {
                let mut ch: u8 = if ((i % 11usize) == 0usize) {
                    b'E'
                } else if ((i % 17usize) == 0usize) {
                    b'a'
                } else {
                    b'.'
                };
                (s).push(ch);
            }
            if (len >= 5usize) {
                for k in 0..5usize {
                    (s)[((len - 5usize) + k)] = (err)[k];
                }
            };
            let mut sd: &[u8] = (s).as_slice();
            (got).clear();
            Matcher_find_all_bytes_into(&(mm), sd, &mut (got));
            l2_oracle_find_all(&(mm), sd, &mut (want));
            assert!(l2_spans_eq(&(got), &(want)));
        }
    }
    let mut suf: &[u8] = b"ag1";
    for mm in ([(m24).clone(), (m24_wb).clone()]).iter().cloned() {
        for len in 0..=260usize {
            let mut s: Bytes = Vec::<u8>::with_capacity(len);
            for i in 0..len {
                let mut ch: u8 = if ((i % 13usize) == 0usize) {
                    b'a'
                } else if ((i % 19usize) == 0usize) {
                    b'c'
                } else {
                    b'.'
                };
                (s).push(ch);
            }
            if (len >= 3usize) {
                for k in 0..3usize {
                    (s)[((len - 3usize) + k)] = (suf)[k];
                }
            };
            let mut sd: &[u8] = (s).as_slice();
            (got).clear();
            Matcher_find_all_bytes_into(&(mm), sd, &mut (got));
            l2_oracle_find_all(&(mm), sd, &mut (want));
            assert!(l2_spans_eq(&(got), &(want)));
        }
    }
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:854
/// l2: fat non-inline Teddy prefilter SIMD scan matches oracle across 32/64/128 boundaries
#[test]
fn test_l2_regex_fast_tests_854() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut pat: String = r#"\b(aa|ab|ac|ad|ae|af|ag|ah|ai|aj|ak|al|am|an|ao|ap)\b"#.to_owned();
    let mut m: Matcher = (Matcher_compile_with_unicode(
        &(pat),
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m)) && !(Matcher_teddy_is_full(&(m)))));
    let (fat, c2, n, fold) = l2_teddy_shape(&(m));
    assert!(((((fat && !(c2)) && !(fold)) && (n == 16usize)) && !(l2_teddy_inline_c2(&(m)))));
    for len in 0..=160usize {
        let mut s: Bytes = Vec::<u8>::with_capacity(len);
        for _ in 0..len {
            (s).push(b'.');
        }
        if (len >= 2usize) {
            (s)[(len - 2usize)] = b'a';
            (s)[(len - 1usize)] = b'k';
        };
        let mut sd: &[u8] = (s).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m), sd, &mut (got));
        l2_oracle_find_all(&(m), sd, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut units: &[String] = &([
        "ak".to_owned(),
        "ap".to_owned(),
        "xak".to_owned(),
        "akx".to_owned(),
        "akak".to_owned(),
        "aa".to_owned(),
        "ac".to_owned(),
    ]);
    let mut b: Bytes = Vec::<u8>::with_capacity(360);
    for _ in 0..120 {
        (b).push(b'.');
    }
    for ui in 0..units.len() {
        (b).extend_from_slice(((units)[ui]).as_bytes());
        (b).push(b'.');
    }
    for _ in 0..40 {
        (b).push(b'.');
    }
    for _ in 0..30 {
        (b).extend_from_slice(("ab.").as_bytes());
    }
    let mut d: &[u8] = (b).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m), d, &mut (got));
    l2_oracle_find_all(&(m), d, &mut (want));
    assert!(l2_spans_eq(&(got), &(want)));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:891
pub fn l2_zero_alloc_find_all(mut m: &Matcher, mut hay: &[u8], mut out: &mut Vec<Span>) -> usize {
    (*out).clear();
    Matcher_find_all_bytes_into(&(*m), hay, &mut (*out));
    (*out).len()
}

// pkg/regex/l2_regex_fast_tests.blood:897
pub fn l2_write_bytes(mut dst: &mut Bytes, mut off: usize, mut src: &[u8]) -> () {
    if ((off + src.len()) > (*dst).len()) {
        return ();
    };
    for k in 0..src.len() {
        (*dst)[(off + k)] = (src)[k];
    }
}

// pkg/regex/l2_regex_fast_tests.blood:902
/// l2: exact SIMD tail resume guards at >= starts across 32/64/128/256 boundaries
#[test]
fn test_l2_regex_fast_tests_902() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut lit20: String = "abcdefghijklmnopqrst".to_owned();
    let mut lit20_b: &[u8] = b"abcdefghijklmnopqrst";
    let mut m20: Matcher = (Matcher_compile_with_unicode(
        &(lit20),
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m20_fold: Matcher = (Matcher_compile_with_unicode(
        "(?i)abcdefghijklmnopqrst",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m20_lead: Matcher = (Matcher_compile_with_unicode(
        "abcdefghijklmnopqrst[a-z]*",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    for pos in ([
        108usize, 110usize, 120usize, 125usize, 127usize, 128usize, 129usize,
    ])
    .iter()
    .cloned()
    {
        let mut b: Bytes = Vec::<u8>::with_capacity(149);
        for _ in 0..149 {
            (b).push(b'.');
        }
        l2_write_bytes(&mut (b), pos, lit20_b);
        let mut d: &[u8] = (b).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m20), d, &mut (got));
        assert!(
            ((((got).len() == 1usize) && (((got)[0]).lo == pos))
                && (((got)[0]).hi == (pos + 20usize)))
        );
        assert!(Matcher_is_match_bytes_at(&(m20), d, 0));
        assert!(Matcher_is_match_bytes_at(&(m20), d, pos));
        assert!(!(Matcher_is_match_bytes_at(&(m20), d, (pos + 1usize))));
        assert!(Matcher_is_match_bytes_at(&(m20_fold), d, 0));
        assert!(!(Matcher_is_match_bytes_at(&(m20_fold), d, (pos + 1usize))));
        (got).clear();
        Matcher_find_all_bytes_into(&(m20_lead), d, &mut (got));
        l2_oracle_find_all(&(m20_lead), d, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    let mut lits: [String; 7] = [
        "aa".to_owned(),
        "aba".to_owned(),
        "xyz1234".to_owned(),
        "0123456789abcdef".to_owned(),
        "abcdefghijklmnopqrst".to_owned(),
        "0123456789abcdefghijklmnopqrstuv".to_owned(),
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKL".to_owned(),
    ];
    let mut start_grid: [usize; 16] = [
        31usize, 32usize, 33usize, 63usize, 64usize, 65usize, 127usize, 128usize, 129usize,
        130usize, 191usize, 192usize, 193usize, 255usize, 256usize, 257usize,
    ];
    for li in 0..7usize {
        let mut lit: String = (lits)[li].clone();
        let mut lb: &[u8] = (lit).as_bytes();
        let mut n: usize = lb.len();
        let mut m: Matcher = (Matcher_compile_with_unicode(
            &(lit),
            &(u),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut mut_fold_b: Bytes = Vec::<u8>::with_capacity((n + 4usize));
        (mut_fold_b).extend_from_slice(("(?i)").as_bytes());
        (mut_fold_b).extend_from_slice((lit).as_bytes());
        let mut mf: Matcher = (Matcher_compile_with_unicode(
            &((std_bytes_to_str(&((mut_fold_b).as_slice())))?),
            &(u),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for si in 0..16usize {
            let mut starts: usize = (start_grid)[si];
            let mut hlen: usize = ((starts + n) - 1usize);
            let mut b: Bytes = Vec::<u8>::with_capacity(hlen);
            for _ in 0..hlen {
                (b).push(b'_');
            }
            let mut d0: &[u8] = (b).as_slice();
            (got).clear();
            Matcher_find_all_bytes_into(&(m), d0, &mut (got));
            assert!(((got).len() == 0usize));
            assert!(!(Matcher_is_match_bytes_at(&(m), d0, 0)));
            assert!(!(Matcher_is_match_bytes_at(&(mf), d0, 0)));
            if (starts > 128usize) {
                l2_write_bytes(&mut (b), 127usize, lb);
                let mut ds: &[u8] = (b).as_slice();
                (got).clear();
                Matcher_find_all_bytes_into(&(m), ds, &mut (got));
                l2_oracle_find_all(&(m), ds, &mut (want));
                assert!(l2_spans_eq(&(got), &(want)));
                assert!(Matcher_is_match_bytes_at(&(m), ds, 0));
            };
            l2_write_bytes(&mut (b), (starts - 1usize), lb);
            if (starts >= 64usize) {
                l2_write_bytes(&mut (b), 63usize, lb);
            };
            let mut d1: &[u8] = (b).as_slice();
            (got).clear();
            Matcher_find_all_bytes_into(&(m), d1, &mut (got));
            l2_oracle_find_all(&(m), d1, &mut (want));
            assert!(l2_spans_eq(&(got), &(want)));
            assert!(Matcher_is_match_bytes_at(&(m), d1, 0));
            assert!(Matcher_is_match_bytes_at(&(mf), d1, 0));
        }
    }
    let mut m_aa: Matcher = (Matcher_compile_with_unicode(
        "aa",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_aba: Matcher = (Matcher_compile_with_unicode(
        "aba",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    for hlen in 128usize..=136usize {
        let mut ba: Bytes = Vec::<u8>::with_capacity(hlen);
        let mut bb: Bytes = Vec::<u8>::with_capacity(hlen);
        for i in 0..hlen {
            (ba).push(b'a');
            (bb).push(if ((i & 1usize) == 0usize) { b'a' } else { b'b' });
        }
        let mut da: &[u8] = (ba).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_aa), da, &mut (got));
        assert!(((got).len() == (hlen / 2usize)));
        let mut db: &[u8] = (bb).as_slice();
        (got).clear();
        Matcher_find_all_bytes_into(&(m_aba), db, &mut (got));
        l2_oracle_find_all(&(m_aba), db, &mut (want));
        assert!(l2_spans_eq(&(got), &(want)));
    }
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1006
/// l2: match_dfa intern grows before each insertion on single-row fan-out and bounds probing
#[test]
fn test_l2_regex_fast_tests_1006() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut arms: String = "a9|b9|c9|d9|e9|f9|g9|h9|i9|j9|k9|l9|m9|n9|o9|p9|q9|r9|s9|t9|u9|v9|w9|x9|y9|z9|A9|B9|C9|D9|E9|F9|G9|H9|I9|J9|K9|L9|M9|N9|O9|P9|Q9|R9|S9|T9|U9|V9|W9|X9".to_owned();
    for pref in 25usize..=35usize {
        let mut pb: Bytes = Vec::<u8>::with_capacity(200);
        for _ in 0..pref {
            (pb).push(b'0');
        }
        (pb).push(b'(');
        (pb).extend_from_slice((arms).as_bytes());
        (pb).push(b')');
        let mut pat: String = (std_bytes_to_str(&((pb).as_slice())))?;
        let mut m: Matcher = (Matcher_compile_with_unicode(
            &(pat),
            &(u),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        assert!(((m.accepts).len() > 64usize));
        let mut ok1: Bytes = Vec::<u8>::with_capacity((pref + 2usize));
        for _ in 0..pref {
            (ok1).push(b'0');
        }
        (ok1).extend_from_slice(("a9").as_bytes());
        let mut ok2: Bytes = Vec::<u8>::with_capacity((pref + 2usize));
        for _ in 0..pref {
            (ok2).push(b'0');
        }
        (ok2).extend_from_slice(("X9").as_bytes());
        let mut bad: Bytes = Vec::<u8>::with_capacity((pref + 2usize));
        for _ in 0..pref {
            (bad).push(b'0');
        }
        (bad).extend_from_slice(("Y9").as_bytes());
        assert!(matches_bytes(&(m), &((ok1).as_slice())));
        assert!(matches_bytes(&(m), &((ok2).as_slice())));
        assert!(!(matches_bytes(&(m), &((bad).as_slice()))));
    }
    let mut states: Vec<Vec<usize>> = Vec::<Vec<usize>>::new();
    let mut index: Vec<usize> = vec![0; 64];
    for i in 0..120usize {
        let mut item: Vec<usize> = vec![i];
        let mut id: usize = if ((i & 1usize) == 0usize) {
            intern_cloned(&mut (states), &mut (index), &(item))
        } else {
            intern(&mut (states), &mut (index), item.clone())
        };
        assert!((id == i));
    }
    assert!(((index).len() >= 256usize));
    for i in 0..120usize {
        let mut item: Vec<usize> = vec![i];
        assert!((intern_cloned(&mut (states), &mut (index), &(item)) == i));
    }
    let mut st_empty: Vec<Vec<usize>> = Vec::<Vec<usize>>::new();
    let mut idx_empty: Vec<usize> = Vec::<usize>::new();
    assert!((intern_cloned(&mut (st_empty), &mut (idx_empty), &(vec![7])) == 0usize));
    let mut idx_full: Vec<usize> = vec![1; 8];
    assert!((intern_cloned(&mut (st_empty), &mut (idx_full), &(vec![9])) == 1usize));
    assert!(((st_empty).len() == 2usize));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1060
/// l2: find_all_bytes_into dead-tail cache allocates zero and keeps adv_ab exact and fast
#[test]
fn test_l2_regex_fast_tests_1060() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut m_a: Matcher = (Matcher_compile_with_unicode(
        "a(b*Z)?",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_ab: Matcher = (Matcher_compile_with_unicode(
        "ab([ab]*Z)?",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut out: Vec<Span> = Vec::<Span>::new();
    (out).reserve(20000usize);
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut ab512: Bytes = Vec::<u8>::with_capacity(513);
    (ab512).push(b'a');
    for _ in 0..512 {
        (ab512).push(b'b');
    }
    let mut d512: &[u8] = (ab512).as_slice();
    let mut a0: usize = std_perf_heap_allocs();
    assert!((l2_zero_alloc_find_all(&(m_a), d512, &mut (out)) == 1usize));
    assert!((std_perf_heap_allocs() == a0));
    assert!(((((out)[0]).lo == 0usize) && (((out)[0]).hi == 1usize)));
    let mut sc: Scratch = Matcher_scratch(&(m_a));
    let mut a1: usize = std_perf_heap_allocs();
    (out).clear();
    Matcher_find_all_bytes_into_scratch(&(m_a), d512, &mut (sc), &mut (out));
    assert!(((std_perf_heap_allocs() == a1) && ((out).len() == 1usize)));
    let mut ab512z: Bytes = Vec::<u8>::with_capacity(514);
    (ab512z).extend_from_slice(d512);
    (ab512z).push(b'Z');
    let mut d512z: &[u8] = (ab512z).as_slice();
    assert!((l2_zero_alloc_find_all(&(m_a), d512z, &mut (out)) == 1usize));
    assert!(((((out)[0]).lo == 0usize) && (((out)[0]).hi == 514usize)));
    let mut h8k: Bytes = Vec::<u8>::with_capacity(8192);
    for _ in 0..4096 {
        (h8k).extend_from_slice(("ab").as_bytes());
    }
    let mut d8k: &[u8] = (h8k).as_slice();
    let mut a2: usize = std_perf_heap_allocs();
    assert!((l2_zero_alloc_find_all(&(m_ab), d8k, &mut (out)) == 4096usize));
    assert!((std_perf_heap_allocs() == a2));
    assert!(((((out)[0]).lo == 0usize) && (((out)[0]).hi == 2usize)));
    assert!(((((out)[4095]).lo == 8190usize) && (((out)[4095]).hi == 8192usize)));
    l2_oracle_find_all(&(m_ab), d8k, &mut (want));
    assert!(l2_spans_eq(&(out), &(want)));
    let mut h32k: Bytes = Vec::<u8>::with_capacity(32768);
    for _ in 0..16384 {
        (h32k).extend_from_slice(("ab").as_bytes());
    }
    let mut d32k: &[u8] = (h32k).as_slice();
    let mut a3: usize = std_perf_heap_allocs();
    assert!((l2_zero_alloc_find_all(&(m_ab), d32k, &mut (out)) == 16384usize));
    assert!((std_perf_heap_allocs() == a3));
    assert!(((((out)[0]).lo == 0usize) && (((out)[0]).hi == 2usize)));
    assert!(((((out)[16383]).lo == 32766usize) && (((out)[16383]).hi == 32768usize)));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1114
pub fn l2_zero_alloc_un_window(mut m: &Matcher, mut d: &[u8], mut from: usize) -> FwdStep {
    str_un_window(&(*m), d, from)
}

// pkg/regex/l2_regex_fast_tests.blood:1118
/// l2: match_un_* and FwdStep distinguish NoMatch, Match(0), empty/zero-width, std.u64.MAX, and Overflow
#[test]
fn test_l2_regex_fast_tests_1118() -> Result<(), TestError> {
    let mut u: Unicode = ascii();
    let mut empty: &[u8] = b"";
    let mut m_plain: Matcher = (Matcher_compile_with_unicode(
        "a*b?",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_plain_fb: Matcher = (m_plain).clone();
    m_plain_fb.un.direct = Vec::<u16>::new();
    let mut m_need: Matcher = (Matcher_compile_with_unicode(
        "ab[0-9]+",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_range: Matcher = (Matcher_compile_with_unicode(
        "[a-z]{3}[0-9]{2}",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_range_fb: Matcher = (m_range).clone();
    m_range_fb.un.direct = Vec::<u16>::new();
    let mut m_skip: Matcher = (Matcher_compile_with_unicode(
        "q[0-9]{2}",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_inner: Matcher = (Matcher_compile_with_unicode(
        "[a-z0-9._%+-]+@[a-z0-9.-]+\\.[a-z]{2,}",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_teddy: Matcher = (Matcher_compile_with_unicode(
        "(alpha|beta)[0-9]+",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_wb: Matcher = (Matcher_compile_with_unicode(
        "\\b\\w{3,5}\\b",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_wb_fb: Matcher = (m_wb).clone();
    m_wb_fb.un.direct = Vec::<u16>::new();
    assert!((str_un_window(&(m_plain), empty, 0) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_plain_fb), empty, 0) == FwdStep::Match { value: 0usize }));
    assert!((match_un_plain(&(m_plain), empty, 0, true) == FwdStep::Match { value: 0usize }));
    assert!((match_un_plain(&(m_plain_fb), empty, 0, true) == FwdStep::Match { value: 0usize }));
    assert!(
        (str_fwd_longest(&(m_plain), empty, 0, usize::MAX) == FwdStep::Match { value: 0usize })
    );
    assert!((str_un_window(&(m_need), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_range), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_range_fb), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_skip), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_inner), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_teddy), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_wb), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_wb_fb), empty, 0) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_plain), b"xyz", usize::MAX) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_need), b"ab12", usize::MAX) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_need), b"ab12", 5usize) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_plain), b"xyz", 3usize) == FwdStep::Match { value: 3usize }));
    assert!((str_un_window(&(m_plain), b"xyz", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_need), b"ab99", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_range), b"abc12", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_range_fb), b"abc12", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_skip), b"q42", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_inner), b"a@b.co", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_teddy), b"alpha1", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_wb), b"cat!", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_wb_fb), b"cat!", 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_wb), b"abcdef", 0usize) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_wb_fb), b"abcdef", 0usize) == FwdStep::NoMatch));
    assert!((str_un_window(&(m_need), b"zzzzzz", 0usize) == FwdStep::NoMatch));
    assert!(
        (str_un_window(&(m_range), b"123456789012345678901234567890", 0usize) == FwdStep::NoMatch)
    );
    assert!(
        (str_un_window(&(m_range_fb), b"123456789012345678901234567890", 0usize)
            == FwdStep::NoMatch)
    );
    assert!((str_un_window(&(m_skip), b"pppppp", 0usize) == FwdStep::NoMatch));
    assert!(
        (str_un_window(
            &(m_inner),
            b"no-at-sign-here-at-all-0123456789abcdef",
            0usize
        ) == FwdStep::NoMatch)
    );
    assert!((str_un_window(&(m_teddy), b"gamma1 delta2", 0usize) == FwdStep::NoMatch));
    let mut m_bad_compact: Matcher = (m_skip).clone();
    m_bad_compact.un.direct = Vec::<u16>::new();
    m_bad_compact.un.trans = Vec::<u32>::new();
    assert!((match_un_plain(&(m_bad_compact), b"q42", 0usize, false) == FwdStep::Overflow));
    assert!((match_un_plain(&(m_bad_compact), b"q42", 0usize, true) == FwdStep::NoMatch));
    assert!((match_un_skip(&(m_bad_compact), b"q42", 0usize, false) == FwdStep::Overflow));
    assert!((match_un_skip(&(m_bad_compact), b"q42", 0usize, true) == FwdStep::NoMatch));
    let mut m_bad_direct: Matcher = (m_range).clone();
    m_bad_direct.un.direct = vec![0u16; 513usize];
    assert!((match_un_plain(&(m_bad_direct), b"abc12", 0usize, false) == FwdStep::Overflow));
    assert!((match_un_plain(&(m_bad_direct), b"abc12", 0usize, true) == FwdStep::NoMatch));
    assert!(
        (match_un_range(&(m_bad_direct), b"abc12", 0usize, b'a', 25u8, false) == FwdStep::Overflow)
    );
    assert!(
        (match_un_range(&(m_bad_direct), b"abc12", 0usize, b'a', 25u8, true) == FwdStep::NoMatch)
    );
    assert!((match_un_lead(&(m_bad_compact), b"ab99", 0usize, false) == FwdStep::Overflow));
    assert!((match_un_lead(&(m_bad_compact), b"ab99", 0usize, true) == FwdStep::NoMatch));
    assert!(
        (match_un_inner_seeded(&(m_bad_compact), b"a@b.co", 0usize, 1usize, false)
            == FwdStep::Overflow)
    );
    assert!(
        (match_un_inner_seeded(&(m_bad_compact), b"a@b.co", 0usize, 1usize, true)
            == FwdStep::NoMatch)
    );
    assert!(
        (match_un_inner_seeded(&(m_bad_direct), b"a@b.co", 0usize, 1usize, false)
            == FwdStep::Overflow)
    );
    assert!(
        (match_un_inner_seeded(&(m_bad_direct), b"a@b.co", 0usize, 1usize, true)
            == FwdStep::NoMatch)
    );
    if let Some(td) = (m_teddy.teddy.clone()) {
        assert!(
            (match_un_teddy(&(m_bad_compact), &(td), b"alpha1", 0usize, false)
                == FwdStep::Overflow)
        );
        assert!(
            (match_un_teddy(&(m_bad_compact), &(td), b"alpha1", 0usize, true) == FwdStep::NoMatch)
        );
    } else {
        assert!(false);
    };
    let mut m_inner_fb: Matcher = (m_inner).clone();
    m_inner_fb.un.direct = Vec::<u16>::new();
    let mut inner_hit: &[u8] = b"a@b.co                                  ";
    assert!((str_un_window(&(m_inner), inner_hit, 0usize) == FwdStep::Match { value: 0usize }));
    assert!((str_un_window(&(m_inner_fb), inner_hit, 0usize) == FwdStep::Match { value: 0usize }));
    let mut inner_mid: &[u8] = b"                                  a@b.co";
    assert!(matches!(
        str_un_window(&(m_inner), inner_mid, 0usize),
        FwdStep::Match { value: _ }
    ));
    assert!(matches!(
        str_un_window(&(m_inner_fb), inner_mid, 0usize),
        FwdStep::Match { value: _ }
    ));
    let mut m_bad_win2: Matcher = (m_wb).clone();
    m_bad_win2.un.accepts = vec![0usize; 2usize];
    assert!((match_un_plain_direct_win2(&(m_bad_win2), b"cat", 0usize) == FwdStep::Overflow));
    let mut m_long: Matcher = (Matcher_compile_with_unicode(
        "a+Z",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut as80: Bytes = Vec::<u8>::with_capacity(81);
    for _ in 0..80 {
        (as80).push(b'a');
    }
    let mut d80: &[u8] = (as80).as_slice();
    assert!((str_fwd_longest(&(m_long), d80, 0usize, 16usize) == FwdStep::Overflow));
    assert!((str_fwd_longest(&(m_long), d80, 0usize, usize::MAX) == FwdStep::NoMatch));
    (as80).push(b'Z');
    assert!(
        (str_fwd_longest(&(m_long), &((as80).as_slice()), 0usize, usize::MAX)
            == FwdStep::Match { value: 81usize })
    );
    let mut m_tlong: Matcher = (Matcher_compile_with_unicode(
        "(alpha|beta)[a-z]+Z",
        &(u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut t_buf: Bytes = Vec::<u8>::with_capacity(270);
    (t_buf).extend_from_slice(("alpha").as_bytes());
    for _ in 0..10 {
        (t_buf).push(b'a');
    }
    assert!((teddy_pf_verify_fwd(&(m_tlong), &((t_buf).as_slice()), 0usize) == FwdStep::NoMatch));
    for _ in 0..255 {
        (t_buf).push(b'a');
    }
    assert!((teddy_pf_verify_fwd(&(m_tlong), &((t_buf).as_slice()), 0usize) == FwdStep::Overflow));
    assert!(
        (teddy_pf_verify_fwd(&(m_tlong), b"alphaaaaaaZ", 0usize)
            == FwdStep::Match { value: 11usize })
    );
    let mut empty_ck: &[usize] = &([]);
    let mut saw_dead: bool = false;
    let mut m_bad_fwd: Matcher = (m_long).clone();
    m_bad_fwd.fwd.trans = Vec::<u32>::new();
    assert!(
        (str_fwd_longest_cached(
            &(m_bad_fwd),
            b"aZ",
            0usize,
            &(empty_ck),
            DEAD_CK_MIN_SHIFT,
            &mut (saw_dead)
        ) == FwdStep::Overflow)
    );
    assert!(
        (str_fwd_longest_cached(
            &(m_long),
            b"aaa",
            0usize,
            &(empty_ck),
            DEAD_CK_MIN_SHIFT,
            &mut (saw_dead)
        ) == FwdStep::NoMatch)
    );
    assert!(
        (str_fwd_longest_cached(
            &(m_long),
            b"aaaZ",
            0usize,
            &(empty_ck),
            DEAD_CK_MIN_SHIFT,
            &mut (saw_dead)
        ) == FwdStep::Match { value: 4usize })
    );
    let mut a0: usize = std_perf_heap_allocs();
    assert!(
        (l2_zero_alloc_un_window(&(m_range), b"11111abc12", 0usize)
            == FwdStep::Match { value: 5usize })
    );
    assert!((l2_zero_alloc_un_window(&(m_range), b"1111199999", 0usize) == FwdStep::NoMatch));
    assert!((l2_zero_alloc_un_window(&(m_bad_compact), b"q42", 0usize) == FwdStep::Overflow));
    assert!((std_perf_heap_allocs() == a0));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1258
pub fn l2_scalar_run_eq(
    mut d: &[u8],
    mut lo_a: [u8; 32],
    mut lo_b: [u8; 32],
    mut same_ab: bool,
    mut min_run: usize,
    mut got: &Vec<Span>,
) -> bool {
    let mut want: Vec<Span> = Vec::<Span>::new();
    let mut open: usize = usize::MAX;
    for i in 0..d.len() {
        let mut in_a: bool = ascii_nib_hit(lo_a, (d)[i]);
        let mut in_b: bool = if same_ab {
            in_a
        } else {
            ascii_nib_hit(lo_b, (d)[i])
        };
        if (open != usize::MAX) {
            if !(in_b) {
                if ((i - open) >= min_run) {
                    (want).push(Span { lo: open, hi: i });
                };
                open = if in_a { i } else { usize::MAX };
            };
        } else if in_a {
            open = i;
        };
    }
    if (open != usize::MAX) && ((d.len() - open) >= min_run) {
        (want).push(Span {
            lo: open,
            hi: d.len(),
        });
    };
    l2_spans_eq(&(*got), &(want))
}

// pkg/regex/l2_regex_fast_tests.blood:1275
/// w1: ascii nibble run, pike sole-line lazy accel, aho nibble skip, and scanner walk parity
#[test]
fn test_l2_regex_fast_tests_1275() -> Result<(), TestError> {
    let mut lo_d: [u8; 32] = [0u8; 32];
    let mut lo_u: [u8; 32] = [0u8; 32];
    let mut lo_l: [u8; 32] = [0u8; 32];
    for b in 48..58 {
        ascii_nib_add(&mut (lo_d), (b as u8));
    }
    for b in 65..91 {
        ascii_nib_add(&mut (lo_u), (b as u8));
    }
    for b in 97..123 {
        ascii_nib_add(&mut (lo_l), (b as u8));
    }
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut b: Bytes = Vec::<u8>::with_capacity(140);
    for n in 32..=128 {
        (b).clear();
        for i in 0..n {
            let mut m: usize = (((i * 7usize) + n) % 19usize);
            if (m < 4usize) {
                (b).push(((48usize + (i % 10usize)) as u8));
            } else if (m < 6usize) {
                (b).push(((65usize + (i % 26usize)) as u8));
            } else if (m < 10usize) {
                (b).push(((97usize + (i % 26usize)) as u8));
            } else if (m == 10usize) {
                (b).push(0xc3u8);
            } else if (m == 11usize) {
                (b).push(0xa9u8);
            } else if (m == 12usize) {
                (b).push(0xffu8);
            } else {
                (b).push(46u8);
            };
        }
        let mut d: &[u8] = (b).as_slice();
        (got).clear();
        find_all_ascii_run_masks_into(d, lo_d, lo_d, true, 1usize, &mut (got));
        assert!(l2_scalar_run_eq(d, lo_d, lo_d, true, 1usize, &(got)));
        (got).clear();
        find_all_ascii_run_masks_into(d, lo_d, lo_d, true, 3usize, &mut (got));
        assert!(l2_scalar_run_eq(d, lo_d, lo_d, true, 3usize, &(got)));
        (got).clear();
        find_all_ascii_run_masks_into(d, lo_u, lo_l, false, 2usize, &mut (got));
        assert!(l2_scalar_run_eq(d, lo_u, lo_l, false, 2usize, &(got)));
        let mut sk: usize = skip_idle_nib_wide(d, 0usize, lo_d);
        let mut exp: usize = d.len();
        for i in 0..d.len() {
            if (((d)[i] >= 128u8) || ascii_nib_hit(lo_d, (d)[i])) {
                exp = i;
                break;
            };
        }
        assert!((sk == exp));
    }
    let mut p_lazy: Pike = (pike_unicode("a.*?bc[0-9]+"))?;
    let mut p_alt: Pike = (pike_unicode("a.*?bc[0-9]+|a"))?;
    let mut p_dotall: Pike = (pike_unicode("(?s)a.*?bc[0-9]+"))?;
    assert!(((p_lazy.prog.accel_kind == 6u8) && p_lazy.prog.accel_sole_line));
    assert!(((p_alt.prog.accel_kind == 6u8) && !(p_alt.prog.accel_sole_line)));
    assert!(((p_dotall.prog.accel_kind == 7u8) && !(p_dotall.prog.accel_sole_line)));
    let mut wl: PikeWork = Pike_work(&(p_lazy));
    let mut wa: PikeWork = Pike_work(&(p_alt));
    let mut wd: PikeWork = Pike_work(&(p_dotall));
    let mut s1: String = "xx a 1234567890123456789012345678901234567890\nbc9 a bc7".to_owned();
    assert!(matches!(
        find_first_bytes(&(p_lazy), &mut (wl), (s1).as_bytes(), 0),
        Some(Span { lo: 50, hi: 55 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_alt), &mut (wa), (s1).as_bytes(), 0),
        Some(Span { lo: 3, hi: 4 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_dotall), &mut (wd), (s1).as_bytes(), 0),
        Some(Span { lo: 3, hi: 49 })
    ));
    let mut bad: Bytes = Vec::<u8>::new();
    (bad).extend_from_slice(("a").as_bytes());
    (bad).push(0xffu8);
    (bad).extend_from_slice(("bc1 abc2").as_bytes());
    assert!(matches!(
        find_first_bytes(&(p_lazy), &mut (wl), &((bad).as_slice()), 0),
        Some(Span { lo: 6, hi: 10 })
    ));
    let mut ns: Vec<String> = Vec::<String>::new();
    for k in 0..70 {
        (ns).push(format!("q{}x", k));
    }
    (ns).push("m_hit".to_owned());
    (ns).push("n_hit".to_owned());
    (ns).push("p_hit".to_owned());
    (ns).push("r_hit".to_owned());
    let mut ac_p: AhoCorasick = match aho_build(&(ns)) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut ac_f: AhoCorasick = match aho_build_fold(&(ns), true) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!((ac_p.first_nib_ok && ac_f.first_nib_ok));
    let mut pad: String = "........................................".to_owned();
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_p), (format!("{}m_hit..", pad)).as_bytes(), 0),
        Some(Span { lo: 40, hi: 45 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_p), (format!("{}M_HIT..", pad)).as_bytes(), 0),
        None
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_f), (format!("{}M_HIT..", pad)).as_bytes(), 0),
        Some(Span { lo: 40, hi: 45 })
    ));
    let mut u_ns: Vec<String> = vec![
        "a1".to_owned(),
        "b1".to_owned(),
        "c1".to_owned(),
        "d1".to_owned(),
        "é1".to_owned(),
    ];
    let mut ac_u: AhoCorasick = match aho_build(&(u_ns)) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(!(ac_u.first_nib_ok));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_u), (format!("{}é1", pad)).as_bytes(), 0),
        Some(Span { lo: 40, hi: 43 })
    ));
    let mut sc: Compiled = (pattern_unicode("\\p{L}+|[\\s\\S]"))?;
    assert!((pieces(&(sc), "abc_é東😀!") == "abc|_|é東|😀|!"));
    let mut tr: Bytes = Vec::<u8>::new();
    (tr).extend_from_slice(("hi").as_bytes());
    (tr).push(0xc3u8);
    assert!((end(&(scanner(&(sc))), &((tr).as_slice()), 0) == 2usize));
    assert!(matches!(
        end_open(&(scanner(&(sc))), &((tr).as_slice()), 2),
        Cut::Pending
    ));
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1348
/// w2: aho flat fold mirror, nib_freq gate, and 4x unroll boundaries
#[test]
fn test_l2_regex_fast_tests_1348() -> Result<(), TestError> {
    let mut alpha: [String; 26] = [
        "a_0".to_owned(),
        "b_1".to_owned(),
        "c_2".to_owned(),
        "d_3".to_owned(),
        "e_4".to_owned(),
        "f_5".to_owned(),
        "g_6".to_owned(),
        "h_7".to_owned(),
        "i_8".to_owned(),
        "j_9".to_owned(),
        "k_0".to_owned(),
        "l_1".to_owned(),
        "m_2".to_owned(),
        "n_3".to_owned(),
        "o_4".to_owned(),
        "p_5".to_owned(),
        "q_6".to_owned(),
        "r_7".to_owned(),
        "s_8".to_owned(),
        "t_9".to_owned(),
        "u_0".to_owned(),
        "v_1".to_owned(),
        "w_2".to_owned(),
        "x_3".to_owned(),
        "y_4".to_owned(),
        "z_5".to_owned(),
    ];
    let mut ns: Vec<String> = Vec::<String>::with_capacity(26);
    for i in 0..26 {
        (ns).push(((alpha)[i]).to_owned());
    }
    let mut ac_p: AhoCorasick = match aho_build_fold(&(ns), false) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut ac_f: AhoCorasick = match aho_build_fold(&(ns), true) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!((!(ac_p.first_nib_ok) && !(ac_f.first_nib_ok)));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_f), ("").as_bytes(), 0),
        None
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_f), ("A_").as_bytes(), 0),
        None
    ));
    let mut b: Bytes = Vec::<u8>::new();
    for off in 0..12 {
        (b).clear();
        for _k in 0..off {
            (b).push(46u8);
        }
        (b).extend_from_slice(("M_2..").as_bytes());
        assert!(matches!(
            AhoCorasick_find_bytes_at(&(ac_p), &((b).as_slice()), 0),
            None
        ));
        match AhoCorasick_find_bytes_at(&(ac_f), &((b).as_slice()), 0) {
            Some(sp) => {
                assert!(((sp.lo == off) && (sp.hi == (off + 3usize))))
            }
            None => {
                assert!(false)
            }
        };
    }
    let mut ps: Vec<String> = vec!["alpha".to_owned(), "anchor".to_owned()];
    let mut ac_pf: AhoCorasick = match aho_build_fold(&(ps), true) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(((ac_pf.fold && (ac_pf.first_n == 0u8)) && ac_pf.first_nib_ok));
    assert!(matches!(
        AhoCorasick_find_bytes_at(
            &(ac_pf),
            ("........................................AnChOr!").as_bytes(),
            0
        ),
        Some(Span { lo: 40, hi: 46 })
    ));
    let mut ov: Vec<String> = Vec::<String>::with_capacity(28);
    for i in 0..26 {
        (ov).push(((alpha)[i]).to_owned());
    }
    (ov).push("ab".to_owned());
    (ov).push("abc".to_owned());
    let mut ac_ov: AhoCorasick = match aho_build_fold(&(ov), true) {
        Some(v) => v.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac_ov), ("....ABC").as_bytes(), 0),
        Some(Span { lo: 4, hi: 6 })
    ));
    let mut lo_w: [u8; 32] = [0u8; 32];
    for c in 97..123 {
        ascii_nib_add(&mut (lo_w), (c as u8));
    }
    let mut out: Vec<Span> = Vec::<Span>::new();
    let mut rb: Bytes = Vec::<u8>::new();
    for _i in 0..27 {
        (rb).push(32u8);
    }
    (rb).extend_from_slice(("abcde").as_bytes());
    (rb).push(0xc3u8);
    (rb).push(0xa9u8);
    assert!(
        ((find_all_ascii_run_range_into(
            &((rb).as_slice()),
            0usize,
            lo_w,
            lo_w,
            true,
            5usize,
            5usize,
            true,
            &mut (out)
        ) == 27usize)
            && ((out).len() == 0usize))
    );
    let mut r2: String = "................................ ab abcd abcdef".to_owned();
    (out).clear();
    assert!(
        (find_all_ascii_run_range_into(
            (r2).as_bytes(),
            4usize,
            lo_w,
            lo_w,
            true,
            2usize,
            4usize,
            true,
            &mut (out)
        ) == (r2.len() + 1usize))
    );
    assert!(
        ((((out).len() == 2usize) && (((out)[0]).lo == 33usize)) && (((out)[1]).hi == 40usize))
    );
    let mut ft: [u16; 768] = [DDEAD_ENTRY; 768];
    for c in 97..123 {
        (ft)[(512usize + c)] = 0xc200u16;
    }
    assert!(ascii_run_chain_ok(
        &(&(ft)[0..768]),
        lo_w,
        2usize,
        3usize,
        2usize,
        0xc000u16,
        0xc200u16
    ));
    (ft)[(512usize + 97usize)] = 0x8200u16;
    assert!(
        !(ascii_run_chain_ok(
            &(&(ft)[0..768]),
            lo_w,
            2usize,
            3usize,
            2usize,
            0xc000u16,
            0xc200u16
        ))
    );
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1400
/// w2: ascii/unicode run simd, word bounds, utf8 bail, and guard discrimination
#[test]
fn test_l2_regex_fast_tests_1400() -> Result<(), TestError> {
    let mut opts_u = CompileOptions {
        budget: BudgetMode::Runtime,
        unicode: true,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut opts_a = CompileOptions {
        unicode: false,
        budget: BudgetMode::Runtime,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut m_d = (Matcher_compile("\\d+", opts_u))?;
    let mut m_w5 = (Matcher_compile("\\b\\w{5}\\b", opts_u))?;
    let mut m_w24 = (Matcher_compile("\\b\\w{2,4}\\b", opts_u))?;
    let mut m_a5 = (Matcher_compile("[a-z]{5,}", opts_u))?;
    let mut m_l5 = (Matcher_compile("\\p{L}{5,}", opts_u))?;
    let mut m_ti = (Matcher_compile("\\p{Lu}\\p{Ll}+", opts_u))?;
    let mut m_eol = (Matcher_compile("(?m)[a-z]{5,}$", opts_u))?;
    let mut m_sub = (Matcher_compile("\\b[a-z]{5}\\b", opts_a))?;
    let mut out: Vec<Span> = Vec::<Span>::new();
    let mut b: Bytes = Vec::<u8>::new();
    for _i in 0..27 {
        (b).push(32u8);
    }
    (b).extend_from_slice(("abcde").as_bytes());
    (b).push(0xc3u8);
    (b).push(0xa9u8);
    (b).extend_from_slice((" 12345 héllo 123456 xy").as_bytes());
    let mut d1: &[u8] = (b).as_slice();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_w5), d1, &mut (out));
    assert!(
        ((((out).len() == 2usize) && ((((out)[0]).lo == 35usize) && (((out)[0]).hi == 40usize)))
            && ((((out)[1]).lo == 41usize) && (((out)[1]).hi == 47usize)))
    );
    let mut b2: Bytes = Vec::<u8>::new();
    for _i in 0..30 {
        (b2).push(46u8);
    }
    (b2).extend_from_slice(("12").as_bytes());
    (b2).push(0xffu8);
    (b2).extend_from_slice(("34 ").as_bytes());
    (b2).push(0xd9u8);
    (b2).push(0xa1u8);
    for _i in 0..160 {
        (b2).push(46u8);
    }
    (b2).extend_from_slice(("99").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_d), &((b2).as_slice()), &mut (out));
    assert!(
        ((((out).len() == 4usize) && ((((out)[0]).lo == 30usize) && (((out)[0]).hi == 32usize)))
            && ((((out)[1]).lo == 33usize) && (((out)[1]).hi == 35usize)))
    );
    assert!(
        (((((out)[2]).lo == 36usize) && (((out)[2]).hi == 38usize))
            && ((((out)[3]).lo == 198usize) && (((out)[3]).hi == 200usize)))
    );
    let mut s3: String = "................................ abcd abcdé abcde abcdef".to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_a5), (s3).as_bytes(), &mut (out));
    assert!(
        ((((out).len() == 2usize) && ((((out)[0]).lo == 45usize) && (((out)[0]).hi == 50usize)))
            && ((((out)[1]).lo == 51usize) && (((out)[1]).hi == 57usize)))
    );
    (out).clear();
    Matcher_find_all_bytes_into(&(m_l5), (s3).as_bytes(), &mut (out));
    assert!(
        (((out).len() == 3usize) && ((((out)[0]).lo == 38usize) && (((out)[0]).hi == 44usize)))
    );
    let mut s4: String =
        "ééé Aé ééé Éa ééé Hello ................................ World".to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_ti), (s4).as_bytes(), &mut (out));
    assert!(
        ((((out).len() == 4usize) && ((((out)[0]).lo == 7usize) && (((out)[0]).hi == 10usize)))
            && ((((out)[3]).lo == 68usize) && (((out)[3]).hi == 73usize)))
    );
    let mut s5: String = "................................ a ab abc abcd abcde 99".to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_w24), (s5).as_bytes(), &mut (out));
    assert!(
        ((((out).len() == 4usize) && ((((out)[0]).lo == 35usize) && (((out)[0]).hi == 37usize)))
            && ((((out)[3]).lo == 53usize) && (((out)[3]).hi == 55usize)))
    );
    let mut s6: String = "................................ hello world\n1abcde abcde".to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_eol), (s6).as_bytes(), &mut (out));
    assert!(
        ((((out).len() == 2usize) && ((((out)[0]).lo == 39usize) && (((out)[0]).hi == 44usize)))
            && ((((out)[1]).lo == 52usize) && (((out)[1]).hi == 57usize)))
    );
    (out).clear();
    Matcher_find_all_bytes_into(&(m_sub), (s6).as_bytes(), &mut (out));
    assert!(
        (((out).len() == 3usize) && ((((out)[2]).lo == 52usize) && (((out)[2]).hi == 57usize)))
    );
    let mut bw: Bytes = Vec::<u8>::new();
    for _i in 0..10 {
        (bw).push(32u8);
    }
    (bw).push(0xc3u8);
    (bw).push(0xa9u8);
    (bw).extend_from_slice((" hello ").as_bytes());
    for _i in 0..120 {
        (bw).push(32u8);
    }
    (bw).extend_from_slice(("world  delta ").as_bytes());
    for _i in 0..25 {
        (bw).push(32u8);
    }
    (bw).push(0xc3u8);
    (bw).push(0xa9u8);
    (bw).extend_from_slice(("abcde ").as_bytes());
    (bw).push(0xc3u8);
    (bw).push(0xa9u8);
    (bw).extend_from_slice(("1234 apple ").as_bytes());
    for _i in 0..200 {
        (bw).push(32u8);
    }
    (bw).extend_from_slice(("zebra").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_w5), &((bw).as_slice()), &mut (out));
    assert!(
        ((((((out).len() == 6usize) && (((out)[0]).lo == 13usize)) && (((out)[0]).hi == 18usize))
            && (((out)[1]).lo == 139usize))
            && (((out)[1]).hi == 144usize))
    );
    assert!(
        ((((((out)[2]).lo == 146usize) && (((out)[2]).hi == 151usize))
            && (((out)[3]).lo == 185usize))
            && (((out)[3]).hi == 191usize))
    );
    assert!(
        ((((((out)[4]).lo == 192usize) && (((out)[4]).hi == 197usize))
            && (((out)[5]).lo == 398usize))
            && (((out)[5]).hi == 403usize))
    );
    let mut bt: Bytes = Vec::<u8>::new();
    for _i in 0..10 {
        (bt).push(32u8);
    }
    (bt).push(0xc3u8);
    (bt).push(0xa9u8);
    (bt).extend_from_slice((" First ").as_bytes());
    for _i in 0..120 {
        (bt).push(32u8);
    }
    (bt).extend_from_slice(("Second  Third ").as_bytes());
    for _i in 0..25 {
        (bt).push(32u8);
    }
    (bt).push(0xc3u8);
    (bt).push(0xa9u8);
    (bt).extend_from_slice(("Hello ").as_bytes());
    (bt).push(0xc3u8);
    (bt).push(0x89u8);
    (bt).extend_from_slice(("abcde ").as_bytes());
    (bt).push(0xc3u8);
    (bt).push(0xa9u8);
    (bt).extend_from_slice(("abcde ").as_bytes());
    for _i in 0..200 {
        (bt).push(32u8);
    }
    (bt).extend_from_slice(("World").as_bytes());
    assert!((((m_w5.un.direct).len() >= 512usize) && ((m_ti.un.direct).len() >= 512usize)));
    (out).clear();
    Matcher_find_all_bytes_into(&(m_ti), &((bt).as_slice()), &mut (out));
    assert!(
        ((((((out).len() == 6usize) && (((out)[0]).lo == 13usize)) && (((out)[0]).hi == 18usize))
            && (((out)[1]).lo == 139usize))
            && (((out)[1]).hi == 145usize))
    );
    assert!(
        ((((((out)[2]).lo == 147usize) && (((out)[2]).hi == 152usize))
            && (((out)[3]).lo == 180usize))
            && (((out)[3]).hi == 185usize))
    );
    assert!(
        ((((((out)[4]).lo == 186usize) && (((out)[4]).hi == 193usize))
            && (((out)[5]).lo == 402usize))
            && (((out)[5]).hi == 407usize))
    );
    let mut bl: Bytes = Vec::<u8>::new();
    for _i in 0..32 {
        (bl).push(32u8);
    }
    (bl).push(0xc3u8);
    (bl).push(0xa9u8);
    (bl).extend_from_slice(("abcde abcde").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_w5), &((bl).as_slice()), &mut (out));
    assert!(
        ((((out).len() == 1usize) && (((out)[0]).lo == 40usize)) && (((out)[0]).hi == 45usize))
    );
    (out).clear();
    Matcher_find_all_bytes_into(&(m_l5), &((bl).as_slice()), &mut (out));
    assert!(
        ((((((out).len() == 2usize) && (((out)[0]).lo == 32usize)) && (((out)[0]).hi == 39usize))
            && (((out)[1]).lo == 40usize))
            && (((out)[1]).hi == 45usize))
    );
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1481
/// w2: lead-byte, lead-fold, dead-tail bailout, and slow 2-thread parity
#[test]
fn test_l2_regex_fast_tests_1481() -> Result<(), TestError> {
    let mut opts_u = CompileOptions {
        budget: BudgetMode::Runtime,
        unicode: true,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut opts_a = CompileOptions {
        unicode: false,
        budget: BudgetMode::Runtime,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut out: Vec<Span> = Vec::<Span>::new();
    let mut m_tag = (Matcher_compile("<[^>]{1,20}>", opts_u))?;
    assert!((!(Matcher_has_flat_dfa(&(m_tag))) && ((m_tag.fwd.direct).len() >= 512usize)));
    let mut st: String =
        "x <> <a1> <café> <<ok> <12345678901234567890> <123456789012345678901> <unclosed"
            .to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_tag), (st).as_bytes(), &mut (out));
    assert!(
        ((((out).len() == 4usize) && ((((out)[0]).lo == 5usize) && (((out)[0]).hi == 9usize)))
            && ((((out)[1]).lo == 10usize) && (((out)[1]).hi == 17usize)))
    );
    assert!(
        (((((out)[2]).lo == 18usize) && (((out)[2]).hi == 23usize))
            && ((((out)[3]).lo == 24usize) && (((out)[3]).hi == 46usize)))
    );
    let mut m_f1 = (Matcher_compile("[aA][0-9]+", opts_a))?;
    let mut m_2b = (Matcher_compile("[ab][0-9]+", opts_a))?;
    let mut m_hex = (Matcher_compile("#[0-9a-fA-F]{6}", opts_u))?;
    (out).clear();
    Matcher_find_all_bytes_into(&(m_f1), ("x a1 A2 b3 B4").as_bytes(), &mut (out));
    assert!(((out).len() == 2usize));
    (out).clear();
    Matcher_find_all_bytes_into(&(m_2b), ("x a1 A2 b3 B4").as_bytes(), &mut (out));
    assert!((((out).len() == 2usize) && ((((out)[1]).lo == 8usize) && (((out)[1]).hi == 10usize))));
    (out).clear();
    Matcher_find_all_bytes_into(
        &(m_hex),
        ("no #12345 #1a2B3c #g00000").as_bytes(),
        &mut (out),
    );
    assert!(
        (((out).len() == 1usize) && ((((out)[0]).lo == 10usize) && (((out)[0]).hi == 17usize)))
    );
    let mut m_bail = (Matcher_compile("a(?:x|y)*c", opts_a))?;
    assert!(
        (if let LeadSkip::None = (m_bail.lead)
            && ((m_bail.fwd.direct).len() >= 512usize)
            && ((m_bail.un.direct).len() >= 512usize)
        {
            true
        } else {
            false
        })
    );
    let mut bb: Bytes = Vec::<u8>::new();
    (bb).extend_from_slice(("ac a").as_bytes());
    for _j in 0..600 {
        (bb).push(120u8);
    }
    (bb).extend_from_slice(("b axc").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_bail), &((bb).as_slice()), &mut (out));
    assert!(
        ((((out).len() == 2usize) && ((((out)[0]).lo == 0usize) && (((out)[0]).hi == 2usize)))
            && ((((out)[1]).lo == 606usize) && (((out)[1]).hi == 609usize)))
    );
    let mut bb0: Bytes = Vec::<u8>::new();
    (bb0).extend_from_slice(("a").as_bytes());
    for _j in 0..600 {
        (bb0).push(120u8);
    }
    (bb0).extend_from_slice(("b axc").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_bail), &((bb0).as_slice()), &mut (out));
    assert!(
        ((((out).len() == 1usize) && (((out)[0]).lo == 603usize)) && (((out)[0]).hi == 606usize))
    );
    let mut m_best = (Matcher_compile("a(?:x+c)?", opts_a))?;
    assert!(
        (if let LeadSkip::None = (m_best.lead)
            && ((m_best.fwd.direct).len() >= 512usize)
        {
            true
        } else {
            false
        })
    );
    let mut bp: Bytes = Vec::<u8>::new();
    (bp).extend_from_slice(("z a").as_bytes());
    for _j in 0..600 {
        (bp).push(120u8);
    }
    (bp).extend_from_slice(("b axc").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_best), &((bp).as_slice()), &mut (out));
    assert!(
        ((((((out).len() == 2usize) && (((out)[0]).lo == 2usize)) && (((out)[0]).hi == 3usize))
            && (((out)[1]).lo == 605usize))
            && (((out)[1]).hi == 608usize))
    );
    let mut m_the = (Matcher_compile("[Tt]he\\b", opts_u))?;
    (out).clear();
    Matcher_find_all_bytes_into(
        &(m_the),
        ("The the THE them theé the").as_bytes(),
        &mut (out),
    );
    assert!(
        (((((out).len() == 3usize) && ((((out)[0]).lo == 0usize) && (((out)[0]).hi == 3usize)))
            && ((((out)[1]).lo == 4usize) && (((out)[1]).hi == 7usize)))
            && ((((out)[2]).lo == 23usize) && (((out)[2]).hi == 26usize)))
    );
    let mut m_foo = (Matcher_compile("(?-u)(?i)foo[0-9]+", opts_u))?;
    assert!(
        (if let LeadSkip::Fold { full: false, .. } = (m_foo.lead)
            && ((m_foo.fwd.direct).len() >= 512usize)
        {
            true
        } else {
            false
        })
    );
    (out).clear();
    Matcher_find_all_bytes_into(
        &(m_foo),
        (".. foo1 FOO23 fOo bar Foo9").as_bytes(),
        &mut (out),
    );
    assert!(
        ((((((((out).len() == 3usize) && (((out)[0]).lo == 3usize))
            && (((out)[0]).hi == 7usize))
            && (((out)[1]).lo == 8usize))
            && (((out)[1]).hi == 13usize))
            && (((out)[2]).lo == 22usize))
            && (((out)[2]).hi == 26usize))
    );
    let mut m_fb = (Matcher_compile("(?-u)(?i)foo(?:x|y)*c", opts_u))?;
    assert!(
        (if let LeadSkip::Fold { full: false, .. } = (m_fb.lead)
            && ((m_fb.fwd.direct).len() >= 512usize)
        {
            true
        } else {
            false
        })
    );
    let mut bf: Bytes = Vec::<u8>::new();
    (bf).extend_from_slice(("fooc Foo").as_bytes());
    for _j in 0..600 {
        (bf).push(120u8);
    }
    (bf).extend_from_slice(("b fOoxc").as_bytes());
    (out).clear();
    Matcher_find_all_bytes_into(&(m_fb), &((bf).as_slice()), &mut (out));
    assert!(
        ((((((out).len() == 2usize) && (((out)[0]).lo == 0usize)) && (((out)[0]).hi == 4usize))
            && (((out)[1]).lo == 610usize))
            && (((out)[1]).hi == 615usize))
    );
    let mut pat: String = "(?i)abcd|bcd|cd|ab".to_owned();
    for k in 0..68 {
        (pat).push_str(&(format!("|zz{}q", k)));
    }
    let mut m_slow = (Matcher_compile(&(pat), opts_a))?;
    let mut ss: String =
        "................................................................ xx AB abcd BCD cD xx"
            .to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_slow), (ss).as_bytes(), &mut (out));
    assert!(
        ((((out).len() == 4usize) && ((((out)[0]).lo == 68usize) && (((out)[0]).hi == 70usize)))
            && ((((out)[1]).lo == 71usize) && (((out)[1]).hi == 75usize)))
    );
    assert!(
        (((((out)[2]).lo == 76usize) && (((out)[2]).hi == 79usize))
            && ((((out)[3]).lo == 80usize) && (((out)[3]).hi == 82usize)))
    );
    let mut pat2: String = "(?i)pqrx|qr|abcdz|bcdy|cd".to_owned();
    for k in 0..68 {
        (pat2).push_str(&(format!("|zz{}q", k)));
    }
    let mut m_ov = (Matcher_compile(&(pat2), opts_a))?;
    assert!(
        (if ((m_ov.accepts).len() > 64usize)
            && ((m_ov.un.trans).len() == 0usize)
            && ((m_ov.fwd.trans).len() > 0usize)
            && let LeadSkip::None = (m_ov.lead)
            && let InnerSkip::None = (m_ov.inner)
            && let None = (m_ov.teddy.clone())
        {
            true
        } else {
            false
        })
    );
    let mut s_ov: String = "................................................................ PQRz PQRX ABCD ABCDZ ABCDY xxxx".to_owned();
    (out).clear();
    Matcher_find_all_bytes_into(&(m_ov), (s_ov).as_bytes(), &mut (out));
    assert!(
        ((((((out).len() == 5usize) && (((out)[0]).lo == 66usize)) && (((out)[0]).hi == 68usize))
            && (((out)[1]).lo == 70usize))
            && (((out)[1]).hi == 74usize))
    );
    assert!(
        ((((((((out)[2]).lo == 77usize) && (((out)[2]).hi == 79usize))
            && (((out)[3]).lo == 80usize))
            && (((out)[3]).hi == 85usize))
            && (((out)[4]).lo == 87usize))
            && (((out)[4]).hi == 91usize))
    );
    assert!(l2_span_eq(
        find(&(m_ov), &(s_ov)),
        Some(Span {
            lo: 66usize,
            hi: 68usize
        })
    ));
    assert!(l2_span_eq(
        find_at(&(m_ov), &(s_ov), 68usize),
        Some(Span {
            lo: 70usize,
            hi: 74usize
        })
    ));
    assert!(l2_span_eq(
        find_at(&(m_ov), &(s_ov), 74usize),
        Some(Span {
            lo: 77usize,
            hi: 79usize
        })
    ));
    assert!(l2_span_eq(find_at(&(m_ov), &(s_ov), 92usize), None));
    assert!(l2_span_eq(
        find(&(m_ov), "....PQRz.."),
        Some(Span {
            lo: 5usize,
            hi: 7usize
        })
    ));
    (out).clear();
    Matcher_find_all_bytes_into(
        &(m_ov),
        (".. PQRz PQRX ABCD ABCDY ..").as_bytes(),
        &mut (out),
    );
    assert!(
        ((((((out).len() == 4usize) && (((out)[0]).lo == 4usize)) && (((out)[0]).hi == 6usize))
            && (((out)[1]).lo == 8usize))
            && (((out)[1]).hi == 12usize))
    );
    assert!(
        ((((((out)[2]).lo == 15usize) && (((out)[2]).hi == 17usize))
            && (((out)[3]).lo == 19usize))
            && (((out)[3]).hi == 23usize))
    );
    Ok(())
}

// pkg/regex/l2_regex_fast_tests.blood:1563
/// find_all reuses prog.lead when unanchored DFA overflows and matches find_all_slow_into
#[test]
fn test_l2_regex_fast_tests_1563() -> Result<(), TestError> {
    let mut opts_rt = CompileOptions {
        budget: BudgetMode::Runtime,
        unicode: true,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut out_fast: Vec<Span> = Vec::<Span>::new();
    let mut out_slow: Vec<Span> = Vec::<Span>::new();
    let mut m_bd: Matcher = (Matcher_compile("Sherlock.{0,20}Holmes", opts_rt))?;
    assert!(
        ((!(Matcher_has_flat_dfa(&(m_bd))) && ((m_bd.un.trans).len() == 0usize))
            && ((m_bd.fwd.trans).len() > 0usize))
    );
    assert!(
        (if let LeadSkip::None = (m_bd.lead)
            && let LeadSkip::Exact { full: false, .. } = (m_bd.prog.lead)
        {
            true
        } else {
            false
        })
    );
    let mut hb: Bytes = Vec::<u8>::with_capacity(400);
    for _ in 0..40 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("S k SS kk S.").as_bytes());
    for _ in 0..68 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("Sherlock Holmes").as_bytes());
    for _ in 0..20 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("Sherlock").as_bytes());
    for _ in 0..25 {
        (hb).push(b'x');
    }
    (hb).extend_from_slice(("Holmes").as_bytes());
    for _ in 0..10 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("Sherlock").as_bytes());
    for _ in 0..15 {
        (hb).push(b'a');
    }
    (hb).extend_from_slice(("Sherlock Holmes").as_bytes());
    for _ in 0..22 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("Sherlock ").as_bytes());
    (hb).push(0xc3u8);
    (hb).push(0xa9u8);
    (hb).extend_from_slice((" Holmes").as_bytes());
    for _ in 0..16 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("Sherlock ").as_bytes());
    (hb).push(0xffu8);
    (hb).extend_from_slice((" Holmes").as_bytes());
    for _ in 0..55 {
        (hb).push(b'.');
    }
    (hb).extend_from_slice(("Sherlock Holmes").as_bytes());
    for _ in 0..5 {
        (hb).push(b'.');
    }
    let mut hay: &[u8] = (hb).as_slice();
    assert!((hay.len() == 390usize));
    Matcher_find_all_bytes_into(&(m_bd), hay, &mut (out_fast));
    find_all_slow_into(&(m_bd), hay, false, &mut (out_slow));
    assert!((((out_fast).len() == 4usize) && ((out_slow).len() == 4usize)));
    for i in 0..(out_fast).len() {
        let mut sf: Span = (out_fast)[i];
        let mut ss: Span = (out_slow)[i];
        assert!(((sf.lo == ss.lo) && (sf.hi == ss.hi)));
    }
    assert!(((((out_fast)[0]).lo == 120usize) && (((out_fast)[0]).hi == 135usize)));
    assert!(((((out_fast)[1]).lo == 227usize) && (((out_fast)[1]).hi == 242usize)));
    assert!(((((out_fast)[2]).lo == 264usize) && (((out_fast)[2]).hi == 282usize)));
    assert!(((((out_fast)[3]).lo == 370usize) && (((out_fast)[3]).hi == 385usize)));
    let mut fields: (usize, u8, usize, u8) = match m_bd.prog.lead {
        LeadSkip::Exact {
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
            ..
        } => (o1, c1, o2, c2),
        _ => {
            assert!(false);
            (0usize, 0u8, 0usize, 0u8)
        }
    };
    let (o1, c1, o2, c2) = fields;
    let mut direct: Vec<Span> = Vec::<Span>::new();
    let mut resume: usize = find_all_lead_exact_into(&(m_bd), hay, o1, c1, o2, c2, &mut (direct));
    assert!((resume > hay.len()));
    assert!(((direct).len() == (out_fast).len()));
    for i in 0..(direct).len() {
        assert!(
            ((((direct)[i]).lo == ((out_fast)[i]).lo) && (((direct)[i]).hi == ((out_fast)[i]).hi))
        );
    }
    let mut m_wb: Matcher = (Matcher_compile("\\bSherlock.{0,20}Holmes\\b", opts_rt))?;
    assert!(
        (((!(Matcher_has_flat_dfa(&(m_wb))) && ((m_wb.un.trans).len() == 0usize))
            && ((m_wb.fwd.trans).len() > 0usize))
            && (m_wb.word_start == 2usize))
    );
    assert!(
        (if let LeadSkip::None = (m_wb.lead)
            && let LeadSkip::Exact { full: false, .. } = (m_wb.prog.lead)
        {
            true
        } else {
            false
        })
    );
    let mut wb: Bytes = Vec::<u8>::with_capacity(240);
    for _ in 0..40 {
        (wb).push(b'.');
    }
    let mut r1: usize = (wb).len();
    (wb).extend_from_slice(("xSherlock Holmes .. ").as_bytes());
    let mut r2: usize = (wb).len();
    (wb).extend_from_slice(("Sherlock Holmesx .. ").as_bytes());
    let mut pos_good: usize = (wb).len();
    (wb).extend_from_slice(("Sherlock Holmes .. ").as_bytes());
    let mut pos_hyph: usize = (wb).len();
    (wb).extend_from_slice(("Sherlock-and-Holmes! .. ").as_bytes());
    (wb).push(0xffu8);
    (wb).extend_from_slice(("Sherlock Holmes").as_bytes());
    (wb).push(0xffu8);
    for _ in 0..24 {
        (wb).push(b'.');
    }
    let mut whay: &[u8] = (wb).as_slice();
    assert!((whay.len() == 164usize));
    (out_fast).clear();
    (out_slow).clear();
    Matcher_find_all_bytes_into(&(m_wb), whay, &mut (out_fast));
    find_all_slow_into(&(m_wb), whay, false, &mut (out_slow));
    assert!(((out_fast).len() == (out_slow).len()));
    let mut hit_good: bool = false;
    let mut hit_hyph: bool = false;
    for i in 0..(out_fast).len() {
        let mut sf: Span = (out_fast)[i];
        let mut ss: Span = (out_slow)[i];
        assert!(((sf.lo == ss.lo) && (sf.hi == ss.hi)));
        assert!(((sf.lo != (r1 + 1usize)) && (sf.lo != r2)));
        if (sf.lo == pos_good) && (sf.hi == (pos_good + 15usize)) {
            hit_good = true;
        };
        if (sf.lo == pos_hyph) && (sf.hi == (pos_hyph + 19usize)) {
            hit_hyph = true;
        };
    }
    assert!((hit_good && hit_hyph));
    assert!(((out_fast).len() == 3usize));
    let mut m_bail: Matcher = (Matcher_compile("Sherlock.{0,20}Holmes[a-z]*!", opts_rt))?;
    assert!(matches!(m_bail.lead, LeadSkip::None));
    assert!(
        ((!(Matcher_has_flat_dfa(&(m_bail))) && ((m_bail.un.trans).len() == 0usize))
            && ((m_bail.fwd.trans).len() > 0usize))
    );
    assert!(matches!(
        m_bail.prog.lead,
        LeadSkip::Exact { full: false, .. }
    ));
    let mut bfields: (usize, u8, usize, u8) = match m_bail.prog.lead {
        LeadSkip::Exact {
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
            ..
        } => (o1, c1, o2, c2),
        _ => {
            assert!(false);
            (0usize, 0u8, 0usize, 0u8)
        }
    };
    let (bo1, bc1, bo2, bc2) = bfields;
    let mut b0: Bytes = Vec::<u8>::with_capacity(320);
    (b0).extend_from_slice(("Sherlock Holmes").as_bytes());
    for _ in 0..280 {
        (b0).push(b'a');
    }
    (b0).push(b'!');
    let mut h0: &[u8] = (b0).as_slice();
    (out_fast).clear();
    (out_slow).clear();
    Matcher_find_all_bytes_into(&(m_bail), h0, &mut (out_fast));
    find_all_slow_into(&(m_bail), h0, false, &mut (out_slow));
    assert!((((out_fast).len() == 1usize) && ((out_slow).len() == 1usize)));
    assert!(
        ((((out_fast)[0]).lo == ((out_slow)[0]).lo) && (((out_fast)[0]).hi == ((out_slow)[0]).hi))
    );
    assert!(((((out_fast)[0]).lo == 0usize) && (((out_fast)[0]).hi == 296usize)));
    (direct).clear();
    assert!((find_all_lead_exact_into(&(m_bail), h0, bo1, bc1, bo2, bc2, &mut (direct)) == 0usize));
    let mut b140: Bytes = Vec::<u8>::with_capacity(460);
    for _ in 0..140 {
        (b140).push(b'.');
    }
    (b140).extend_from_slice(("Sherlock Holmes").as_bytes());
    for _ in 0..280 {
        (b140).push(b'a');
    }
    (b140).push(b'!');
    let mut h140: &[u8] = (b140).as_slice();
    (out_fast).clear();
    (out_slow).clear();
    Matcher_find_all_bytes_into(&(m_bail), h140, &mut (out_fast));
    find_all_slow_into(&(m_bail), h140, false, &mut (out_slow));
    assert!((((out_fast).len() == 1usize) && ((out_slow).len() == 1usize)));
    assert!(
        ((((out_fast)[0]).lo == ((out_slow)[0]).lo) && (((out_fast)[0]).hi == ((out_slow)[0]).hi))
    );
    assert!(((((out_fast)[0]).lo == 140usize) && (((out_fast)[0]).hi == 436usize)));
    (direct).clear();
    assert!(
        (find_all_lead_exact_into(&(m_bail), h140, bo1, bc1, bo2, bc2, &mut (direct)) == 140usize)
    );
    let mut m_fold: Matcher = (Matcher_compile("(?i)ab.{0,20}f", opts_rt))?;
    assert!(
        (if !(Matcher_has_flat_dfa(&(m_fold)))
            && ((m_fold.un.trans).len() == 0usize)
            && ((m_fold.fwd.direct).len() >= 512usize)
            && ((m_fold.accepts).len() <= 64usize)
            && let LeadSkip::None = (m_fold.lead)
            && let LeadSkip::Fold { full: false, .. } = (m_fold.prog.lead)
        {
            true
        } else {
            false
        })
    );
    let mut fb: Bytes = Vec::<u8>::with_capacity(200);
    for _ in 0..60 {
        (fb).push(b'.');
    }
    (fb).extend_from_slice(("AB f").as_bytes());
    for _ in 0..60 {
        (fb).push(b'.');
    }
    (fb).extend_from_slice(("Ab ").as_bytes());
    (fb).push(0xc3u8);
    (fb).push(0xa9u8);
    (fb).extend_from_slice((" F").as_bytes());
    for _ in 0..40 {
        (fb).push(b'.');
    }
    (fb).extend_from_slice(("ab 123456789012345678901 f").as_bytes());
    let mut fhay: &[u8] = (fb).as_slice();
    assert!((fhay.len() == 197usize));
    (out_fast).clear();
    (out_slow).clear();
    Matcher_find_all_bytes_into(&(m_fold), fhay, &mut (out_fast));
    find_all_slow_into(&(m_fold), fhay, false, &mut (out_slow));
    assert!(((out_fast).len() == (out_slow).len()));
    for i in 0..(out_fast).len() {
        let mut sf: Span = (out_fast)[i];
        let mut ss: Span = (out_slow)[i];
        assert!(((sf.lo == ss.lo) && (sf.hi == ss.hi)));
    }
    assert!(((out_fast).len() == 2usize));
    assert!(((((out_fast)[0]).lo == 60usize) && (((out_fast)[0]).hi == 64usize)));
    assert!(((((out_fast)[1]).lo == 124usize) && (((out_fast)[1]).hi == 131usize)));
    let mut ffields: (usize, u8, u8, usize, u8, u8, usize) = match m_fold.prog.lead {
        LeadSkip::Fold {
            o1: o1,
            c1: c1,
            m1: m1,
            o2: o2,
            c2: c2,
            m2: m2,
            fmask: fmask,
            ..
        } => (o1, c1, m1, o2, c2, m2, fmask),
        _ => {
            assert!(false);
            (0usize, 0u8, 0u8, 0usize, 0u8, 0u8, 0usize)
        }
    };
    let (fo1, fc1, fm1, fo2, fc2, fm2, ffmask) = ffields;
    (direct).clear();
    let mut fresume: usize = find_all_lead_fold_into(
        &(m_fold),
        fhay,
        fo1,
        fc1,
        fm1,
        fo2,
        fc2,
        fm2,
        ffmask,
        &mut (direct),
    );
    assert!((fresume > fhay.len()));
    assert!(((direct).len() == (out_fast).len()));
    for i in 0..(direct).len() {
        assert!(
            ((((direct)[i]).lo == ((out_fast)[i]).lo) && (((direct)[i]).hi == ((out_fast)[i]).hi))
        );
    }
    let mut m_fbail: Matcher = (Matcher_compile("(?i)ab.{0,16}f[0-9]*!", opts_rt))?;
    assert!(
        (if !(Matcher_has_flat_dfa(&(m_fbail)))
            && ((m_fbail.un.trans).len() == 0usize)
            && ((m_fbail.fwd.direct).len() >= 512usize)
            && ((m_fbail.accepts).len() <= 64usize)
            && let LeadSkip::None = (m_fbail.lead)
            && let LeadSkip::Fold { full: false, .. } = (m_fbail.prog.lead)
        {
            true
        } else {
            false
        })
    );
    let mut fbfields: (usize, u8, u8, usize, u8, u8, usize) = match m_fbail.prog.lead {
        LeadSkip::Fold {
            o1: o1,
            c1: c1,
            m1: m1,
            o2: o2,
            c2: c2,
            m2: m2,
            fmask: fmask,
            ..
        } => (o1, c1, m1, o2, c2, m2, fmask),
        _ => {
            assert!(false);
            (0usize, 0u8, 0u8, 0usize, 0u8, 0u8, 0usize)
        }
    };
    let (fbo1, fbc1, fbm1, fbo2, fbc2, fbm2, fbfmask) = fbfields;
    let mut fa: Bytes = Vec::<u8>::with_capacity(540);
    (fa).extend_from_slice(("AB f").as_bytes());
    for _ in 0..520 {
        (fa).push(b'7');
    }
    (fa).push(b'!');
    let mut fha: &[u8] = (fa).as_slice();
    assert!((fha.len() == 525usize));
    (direct).clear();
    assert!(
        (find_all_lead_fold_into(
            &(m_fbail),
            fha,
            fbo1,
            fbc1,
            fbm1,
            fbo2,
            fbc2,
            fbm2,
            fbfmask,
            &mut (direct)
        ) == 0usize)
    );
    (out_fast).clear();
    (out_slow).clear();
    Matcher_find_all_bytes_into(&(m_fbail), fha, &mut (out_fast));
    find_all_slow_into(&(m_fbail), fha, false, &mut (out_slow));
    assert!((((out_fast).len() == 1usize) && ((out_slow).len() == 1usize)));
    assert!(
        ((((out_fast)[0]).lo == ((out_slow)[0]).lo) && (((out_fast)[0]).hi == ((out_slow)[0]).hi))
    );
    assert!(((((out_fast)[0]).lo == 0usize) && (((out_fast)[0]).hi == 525usize)));
    let mut fc: Bytes = Vec::<u8>::with_capacity(560);
    (fc).extend_from_slice((".ABf!\n").as_bytes());
    (fc).extend_from_slice(("Ab f").as_bytes());
    for _ in 0..520 {
        (fc).push(b'7');
    }
    (fc).push(b'!');
    let mut fhc: &[u8] = (fc).as_slice();
    assert!((fhc.len() == 531usize));
    (direct).clear();
    assert!(
        (find_all_lead_fold_into(
            &(m_fbail),
            fhc,
            fbo1,
            fbc1,
            fbm1,
            fbo2,
            fbc2,
            fbm2,
            fbfmask,
            &mut (direct)
        ) == 6usize)
    );
    assert!(
        ((((direct).len() == 1usize) && (((direct)[0]).lo == 1usize))
            && (((direct)[0]).hi == 5usize))
    );
    (out_fast).clear();
    (out_slow).clear();
    Matcher_find_all_bytes_into(&(m_fbail), fhc, &mut (out_fast));
    find_all_slow_into(&(m_fbail), fhc, false, &mut (out_slow));
    assert!((((out_fast).len() == 2usize) && ((out_slow).len() == 2usize)));
    assert!(
        ((((out_fast)[0]).lo == ((out_slow)[0]).lo) && (((out_fast)[0]).hi == ((out_slow)[0]).hi))
    );
    assert!(
        ((((out_fast)[1]).lo == ((out_slow)[1]).lo) && (((out_fast)[1]).hi == ((out_slow)[1]).hi))
    );
    assert!(((((out_fast)[0]).lo == 1usize) && (((out_fast)[0]).hi == 5usize)));
    assert!(((((out_fast)[1]).lo == 6usize) && (((out_fast)[1]).hi == 531usize)));
    Ok(())
}
