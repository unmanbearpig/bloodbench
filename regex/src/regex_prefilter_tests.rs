// Ported from pkg/regex/regex_prefilter_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_prefilter_tests.blood:6
pub fn pf_oracle_inner(mut inner: InnerSkip, mut d: &[u8], mut from: usize) -> usize {
    match inner {
        InnerSkip::None => from,
        InnerSkip::Byte {
            b: b,
            fold: fold,
            min_before: min_before,
            max_before: _,
            min_after: min_after,
            prev: prev,
            next: next,
            line_bound: _,
            ..
        } => {
            let mut avail: usize = (d.len() - from);
            if ((min_before >= avail) || ((avail - min_before) <= min_after)) {
                return d.len();
            };
            let mut end_p: usize = (d.len() - min_after);
            let mut m: u8 = if fold { 32u8 } else { 0u8 };
            let mut p: usize = (from + min_before);
            while (p < end_p) {
                if (((d)[p] | m) == b)
                    && ((min_before == 0) || ByteMask_allows(prev, (d)[(p - 1)]))
                    && ((min_after == 0) || ByteMask_allows(next, (d)[(p + 1)]))
                {
                    return p;
                };
                p += 1usize;
            }
            d.len()
        }
        InnerSkip::Pair {
            b1: b1,
            fold1: fold1,
            b2: b2,
            fold2: fold2,
            gap: gap,
            pick2: _,
            min_before: min_before,
            max_before: _,
            min_after2: min_after2,
            prev: prev,
            next: next,
            prev2: prev2,
            next2: next2,
            line_bound: _,
            ..
        } => {
            let mut avail: usize = (d.len() - from);
            if ((((gap == 0usize) || (min_before >= avail)) || ((avail - min_before) <= gap))
                || (((avail - min_before) - gap) <= min_after2))
            {
                return d.len();
            };
            let mut end_p: usize = ((d.len() - gap) - min_after2);
            let mut m1: u8 = if fold1 { 32u8 } else { 0u8 };
            let mut m2: u8 = if fold2 { 32u8 } else { 0u8 };
            let mut p: usize = (from + min_before);
            while (p < end_p) {
                if (((d)[p] | m1) == b1)
                    && (((d)[(p + gap)] | m2) == b2)
                    && ((min_before == 0) || ByteMask_allows(prev, (d)[(p - 1)]))
                    && ByteMask_allows(next, (d)[(p + 1)])
                    && ByteMask_allows(prev2, (d)[((p + gap) - 1)])
                    && ((min_after2 == 0) || ByteMask_allows(next2, (d)[((p + gap) + 1)]))
                {
                    return p;
                };
                p += 1usize;
            }
            d.len()
        }
    }
}

// pkg/regex/regex_prefilter_tests.blood:52
pub fn pf_opt_span_eq(mut a: Option<Span>, mut b: Option<Span>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(sa), Some(sb)) => ((sa.lo == sb.lo) && (sa.hi == sb.hi)),
        _ => false,
    }
}

// pkg/regex/regex_prefilter_tests.blood:60
pub fn pf_spans_eq(mut a: &Vec<Span>, mut b: &Vec<Span>) -> bool {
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

// pkg/regex/regex_prefilter_tests.blood:68
pub fn pf_check_matcher_all(mut m: &Matcher, mut d: &[u8], mut want_count: Option<usize>) -> () {
    let mut slow: Vec<Span> = Vec::<Span>::new();
    let mut at: usize = 0usize;
    while (at <= d.len()) {
        match bytes_search_slow(&(*m), d, at) {
            None => break,
            Some(sp) => {
                (slow).push(sp);
                at = if (sp.hi > sp.lo) {
                    sp.hi
                } else {
                    (sp.lo + 1usize)
                };
            }
        };
    }
    let mut fast: Vec<Span> = find_all_bytes(&(*m), d);
    assert!(pf_spans_eq(&(fast), &(slow)));
    if let Some(n) = (want_count) {
        assert!(((fast).len() == n));
    };
    assert!((is_match_bytes(&(*m), d) == ((slow).len() > 0usize)));
    let mut first_slow: Option<Span> = if ((slow).len() > 0usize) {
        Some((slow)[0])
    } else {
        None
    };
    assert!(pf_opt_span_eq(find_bytes(&(*m), d), first_slow));
}

// pkg/regex/regex_prefilter_tests.blood:88
/// inner_pair simd: unicode (?i)sherlock matches long-s, kelvin, offsets, and near-misses
#[test]
fn test_regex_prefilter_tests_88() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile(
        "(?i)sherlock",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m.inner, InnerSkip::Pair { .. }));
    let mut shorts: [String; 8] = [
        "".to_owned(),
        "s".to_owned(),
        "sh".to_owned(),
        "sherloc".to_owned(),
        "ſherloc".to_owned(),
        "herlock".to_owned(),
        "ſherlo".to_owned(),
        "K".to_owned(),
    ];
    for s in (shorts).iter().cloned() {
        pf_check_matcher_all(&(m), (s).as_bytes(), Some(0usize));
        assert!(
            (inner_find_hit(m.inner, (s).as_bytes(), 0usize)
                == pf_oracle_inner(m.inner, (s).as_bytes(), 0usize))
        );
    }
    assert!(pf_opt_span_eq(
        find(&(m), "sherlock"),
        Some(Span { lo: 0, hi: 8 })
    ));
    assert!(pf_opt_span_eq(
        find(&(m), "SHERLOCK"),
        Some(Span { lo: 0, hi: 8 })
    ));
    assert!(pf_opt_span_eq(
        find(&(m), "ſherlock"),
        Some(Span { lo: 0, hi: 9 })
    ));
    assert!(pf_opt_span_eq(
        find(&(m), "sherlocK"),
        Some(Span { lo: 0, hi: 10 })
    ));
    assert!(pf_opt_span_eq(
        find(&(m), "ſherlocK"),
        Some(Span { lo: 0, hi: 11 })
    ));
    assert!(pf_opt_span_eq(
        find(&(m), "ſHERLOCK"),
        Some(Span { lo: 0, hi: 11 })
    ));
    let mut b: Bytes = Vec::<u8>::with_capacity(1024);
    (b).extend_from_slice(
        ("the chamber watched xherlock shxrlock sherxxck sherlocx shaxxxck ").as_bytes(),
    );
    (b).extend_from_slice(
        ("herloc HxxxxC hxxxxc ſherxock sherlxck which church clock ").as_bytes(),
    );
    (b).extend_from_slice(b"\xc5herlock \xbfherlock sherloc\xe2\x84 \xffherlock sherloc\x80 ");
    (b).extend_from_slice(("ſherlock ").as_bytes());
    for _ in 0..140 {
        (b).push(b'.');
    }
    (b).extend_from_slice(("xherlock ").as_bytes());
    (b).extend_from_slice(("sherlocK ").as_bytes());
    for _ in 0..70 {
        (b).push(b'h');
    }
    (b).extend_from_slice(("ShErLoCk").as_bytes());
    for _ in 0..35 {
        (b).push(b'c');
    }
    (b).extend_from_slice(("ſHERLOCK").as_bytes());
    let mut d: &[u8] = (b).as_slice();
    pf_check_matcher_all(&(m), d, Some(4usize));
    let mut from: usize = 0usize;
    while (from <= d.len()) {
        assert!((inner_find_hit(m.inner, d, from) == pf_oracle_inner(m.inner, d, from)));
        let mut slow: Option<Span> = bytes_search_slow(&(m), d, from);
        assert!(pf_opt_span_eq(Matcher_find_bytes_at(&(m), d, from), slow));
        assert!((Matcher_is_match_bytes_at(&(m), d, from) == (matches!(slow, Some(_)))));
        from += 1usize;
    }
    Ok(())
}

// pkg/regex/regex_prefilter_tests.blood:135
/// inner_pair simd: boundary sweep across 31/32/63/64/127/128/129 B and end-of-input
#[test]
fn test_regex_prefilter_tests_135() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile(
        "(?i)sherlock",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m.inner, InnerSkip::Pair { .. }));
    let mut variants: [String; 4] = [
        "Sherlock".to_owned(),
        "ſherlock".to_owned(),
        "sherlocK".to_owned(),
        "ſherlocK".to_owned(),
    ];
    let mut lens: [usize; 18] = [
        0, 7, 8, 9, 10, 11, 15, 31, 32, 33, 63, 64, 65, 95, 96, 127, 128, 129,
    ];
    for vi in 0..4 {
        let mut tok: String = (variants)[vi].clone();
        let mut tlen: usize = tok.len();
        for li in 0..18 {
            let mut n: usize = (lens)[li];
            let mut no_hit: Bytes = Vec::<u8>::with_capacity(n);
            for _ in 0..n {
                (no_hit).push(b'h');
            }
            let mut dn: &[u8] = (no_hit).as_slice();
            assert!((inner_find_hit(m.inner, dn, 0usize) == pf_oracle_inner(m.inner, dn, 0usize)));
            pf_check_matcher_all(&(m), dn, Some(0usize));
            if (n >= tlen) {
                let mut bs: Bytes = Vec::<u8>::with_capacity(n);
                (bs).extend_from_slice((tok).as_bytes());
                for _ in tlen..n {
                    (bs).push(b'.');
                }
                pf_check_matcher_all(&(m), &((bs).as_slice()), Some(1usize));
                let mut be: Bytes = Vec::<u8>::with_capacity(n);
                for _ in 0..(n - tlen) {
                    (be).push(b'.');
                }
                (be).extend_from_slice((tok).as_bytes());
                let mut de: &[u8] = (be).as_slice();
                pf_check_matcher_all(&(m), de, Some(1usize));
                assert!(pf_opt_span_eq(
                    find_bytes(&(m), de),
                    Some(Span {
                        lo: (n - tlen),
                        hi: n
                    })
                ));
            };
        }
        let mut total_len: usize = 260usize;
        let mut positions: [usize; 17] = [
            0, 1, 29, 30, 31, 32, 33, 61, 62, 63, 64, 65, 94, 95, 125, 126, 127,
        ];
        for pi in 0..17 {
            let mut pos: usize = (positions)[pi];
            let mut b: Bytes = Vec::<u8>::with_capacity(total_len);
            for _ in 0..pos {
                (b).push(b'.');
            }
            (b).extend_from_slice((tok).as_bytes());
            for _ in (pos + tlen)..total_len {
                (b).push(b'.');
            }
            let mut d: &[u8] = (b).as_slice();
            assert!(pf_opt_span_eq(
                find_bytes(&(m), d),
                Some(Span {
                    lo: pos,
                    hi: (pos + tlen)
                })
            ));
            assert!((inner_find_hit(m.inner, d, 0usize) == pf_oracle_inner(m.inner, d, 0usize)));
            assert!((inner_find_hit(m.inner, d, pos) == pf_oracle_inner(m.inner, d, pos)));
            assert!(
                (inner_find_hit(m.inner, d, (pos + 1usize))
                    == pf_oracle_inner(m.inner, d, (pos + 1usize)))
            );
        }
        let mut tail_pos: [usize; 6] = [128, 129, 130, 191, 192, (total_len - tlen)];
        for pi in 0..6 {
            let mut pos: usize = (tail_pos)[pi];
            let mut b: Bytes = Vec::<u8>::with_capacity(total_len);
            for _ in 0..pos {
                (b).push(b'.');
            }
            (b).extend_from_slice((tok).as_bytes());
            for _ in (pos + tlen)..total_len {
                (b).push(b'.');
            }
            let mut d: &[u8] = (b).as_slice();
            assert!(pf_opt_span_eq(
                find_bytes(&(m), d),
                Some(Span {
                    lo: pos,
                    hi: (pos + tlen)
                })
            ));
            assert!((inner_find_hit(m.inner, d, 0usize) == pf_oracle_inner(m.inner, d, 0usize)));
        }
    }
    let mut starts_vals: [usize; 12] = [31, 32, 33, 63, 64, 65, 95, 96, 97, 127, 128, 129];
    for si in 0..12 {
        let mut n: usize = ((starts_vals)[si] + 7usize);
        let mut b: Bytes = Vec::<u8>::with_capacity(n);
        for _ in 0..(n - 8usize) {
            (b).push(b'.');
        }
        (b).extend_from_slice(("SHERLOCK").as_bytes());
        let mut d: &[u8] = (b).as_slice();
        assert!(pf_opt_span_eq(
            find_bytes(&(m), d),
            Some(Span {
                lo: (n - 8usize),
                hi: n
            })
        ));
        assert!((inner_find_hit(m.inner, d, 0usize) == (n - 7usize)));
    }
    Ok(())
}

// pkg/regex/regex_prefilter_tests.blood:214
/// inner_pair simd: direct oracle across fold, pick2, gap, multi-hit chunks, and overflow guards
#[test]
fn test_regex_prefilter_tests_214() -> Result<(), TestError> {
    let mut any_mask: ByteMask = MASK_ANY;
    let mut only_x: ByteMask = mask_from_byte(b'x');
    let mut only_y: ByteMask = mask_from_byte(b'y');
    let mut only_z: ByteMask = mask_from_byte(b'z');
    let mut only_w: ByteMask = mask_from_byte(b'w');
    let mut b: Bytes = Vec::<u8>::with_capacity(280);
    for _ in 0..280 {
        (b).push(b'.');
    }
    let mut bad_offs: [usize; 7] = [3, 35, 67, 99, 131, 195, 227];
    for bi in 0..7 {
        let mut p: usize = (bad_offs)[bi];
        (b)[(p - 1usize)] = b'x';
        (b)[p] = b'h';
        (b)[(p + 1usize)] = b'!';
        (b)[(p + 4usize)] = b'z';
        (b)[(p + 5usize)] = b'c';
        (b)[(p + 6usize)] = b'w';
    }
    let mut good_offs: [usize; 7] = [10, 42, 74, 106, 140, 200, 235];
    for gi in 0..7 {
        let mut gp: usize = (good_offs)[gi];
        let mut cur: Bytes = Vec::<u8>::with_capacity(280);
        (cur).extend_from_slice(&((b).as_slice()));
        (cur)[(gp - 1usize)] = b'x';
        (cur)[gp] = if ((gi % 2usize) == 0usize) {
            b'h'
        } else {
            b'H'
        };
        (cur)[(gp + 1usize)] = b'y';
        (cur)[(gp + 4usize)] = b'z';
        (cur)[(gp + 5usize)] = if ((gi % 3usize) == 0usize) {
            b'c'
        } else {
            b'C'
        };
        (cur)[(gp + 6usize)] = b'w';
        let mut d: &[u8] = (cur).as_slice();
        for f1i in 0..2 {
            for f2i in 0..2 {
                for p2i in 0..2 {
                    let mut inner: InnerSkip = InnerSkip::Pair {
                        b1: b'h',
                        fold1: (f1i == 1usize),
                        b2: b'c',
                        fold2: (f2i == 1usize),
                        gap: 5usize,
                        pick2: (p2i == 1usize),
                        min_before: 1usize,
                        max_before: 2usize,
                        min_after2: 1usize,
                        prev: only_x,
                        next: only_y,
                        prev2: only_z,
                        next2: only_w,
                        line_bound: false,
                        before: only_x,
                        use_before: false,
                    };
                    assert!(
                        (inner_find_hit(inner, d, 0usize) == pf_oracle_inner(inner, d, 0usize))
                    );
                    assert!(
                        (inner_find_hit(inner, d, (gp - 1usize))
                            == pf_oracle_inner(inner, d, (gp - 1usize)))
                    );
                    assert!((inner_find_hit(inner, d, gp) == pf_oracle_inner(inner, d, gp)));
                }
            }
        }
    }
    let mut g1: Bytes = Vec::<u8>::with_capacity(200);
    for _ in 0..198 {
        (g1).push(b'a');
    }
    (g1).extend_from_slice(("AB").as_bytes());
    let mut dg1: &[u8] = (g1).as_slice();
    let mut in_g1: InnerSkip = InnerSkip::Pair {
        b1: b'a',
        fold1: true,
        b2: b'b',
        fold2: true,
        gap: 1usize,
        pick2: true,
        min_before: 0usize,
        max_before: 0usize,
        min_after2: 0usize,
        prev: any_mask,
        next: any_mask,
        prev2: any_mask,
        next2: any_mask,
        line_bound: false,
        before: only_x,
        use_before: false,
    };
    assert!((inner_find_hit(in_g1, dg1, 0usize) == 198usize));
    assert!((inner_find_hit(in_g1, dg1, 198usize) == 198usize));
    assert!((inner_find_hit(in_g1, dg1, 199usize) == 200usize));
    assert!((inner_find_hit(in_g1, dg1, 200usize) == 200usize));
    let mut huge_mb: InnerSkip = InnerSkip::Pair {
        b1: b'a',
        fold1: false,
        b2: b'b',
        fold2: false,
        gap: 1usize,
        pick2: false,
        min_before: usize::MAX,
        max_before: usize::MAX,
        min_after2: 0usize,
        prev: any_mask,
        next: any_mask,
        prev2: any_mask,
        next2: any_mask,
        line_bound: false,
        before: only_x,
        use_before: false,
    };
    let mut huge_ma: InnerSkip = InnerSkip::Pair {
        b1: b'a',
        fold1: false,
        b2: b'b',
        fold2: false,
        gap: 1usize,
        pick2: false,
        min_before: 0usize,
        max_before: 0usize,
        min_after2: usize::MAX,
        prev: any_mask,
        next: any_mask,
        prev2: any_mask,
        next2: any_mask,
        line_bound: false,
        before: only_x,
        use_before: false,
    };
    let mut huge_gap: InnerSkip = InnerSkip::Pair {
        b1: b'a',
        fold1: false,
        b2: b'b',
        fold2: false,
        gap: usize::MAX,
        pick2: false,
        min_before: 0usize,
        max_before: 0usize,
        min_after2: 0usize,
        prev: any_mask,
        next: any_mask,
        prev2: any_mask,
        next2: any_mask,
        line_bound: false,
        before: only_x,
        use_before: false,
    };
    let mut zero_gap: InnerSkip = InnerSkip::Pair {
        b1: b'a',
        fold1: false,
        b2: b'a',
        fold2: false,
        gap: 0usize,
        pick2: false,
        min_before: 0usize,
        max_before: 0usize,
        min_after2: 0usize,
        prev: any_mask,
        next: any_mask,
        prev2: any_mask,
        next2: any_mask,
        line_bound: false,
        before: only_x,
        use_before: false,
    };
    assert!((inner_find_hit(huge_mb, dg1, 0usize) == dg1.len()));
    assert!((inner_find_hit(huge_ma, dg1, 0usize) == dg1.len()));
    assert!((inner_find_hit(huge_gap, dg1, 0usize) == dg1.len()));
    assert!((inner_find_hit(zero_gap, dg1, 0usize) == dg1.len()));
    let mut m_svc: Matcher = (Matcher_compile(
        "(?i)service",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_kel: Matcher = (Matcher_compile(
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
    let mut m_dt: Matcher = (Matcher_compile(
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
    let mut pad: String = "".to_owned();
    for _ in 0..10 {
        (pad).push_str("zzzz 0123456789 _=- ");
    }
    let mut mixed: String = (pad).to_owned();
    (mixed).push_str("ſervice ");
    (mixed).push_str(&(pad));
    (mixed).push_str("KELVIN 2026-12-20");
    pf_check_matcher_all(&(m_svc), (mixed).as_bytes(), Some(1usize));
    pf_check_matcher_all(&(m_kel), (mixed).as_bytes(), Some(1usize));
    pf_check_matcher_all(&(m_dt), (mixed).as_bytes(), Some(1usize));
    Ok(())
}
