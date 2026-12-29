// Ported from pkg/regex/fast_lit_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/fast_lit_tests.blood:3
pub fn fl_filled(mut n: usize, mut b: u8) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(n);
    (out).resize(n, b);
    out.clone()
}

// pkg/regex/fast_lit_tests.blood:9
pub fn fl_put(mut buf: &mut Bytes, mut at: usize, mut data: &[u8]) -> () {
    let mut s: &mut [u8] = {
        let end = (*buf).len();
        &mut (*buf)[0usize..end]
    };
    for i in 0..data.len() {
        (s)[(at + i)] = (data)[i];
    }
}

// pkg/regex/fast_lit_tests.blood:14
pub fn fl_oracle_find(
    mut src: &[u8],
    mut from: usize,
    mut starts: usize,
    mut needle: &[u8],
) -> usize {
    let mut m: usize = needle.len();
    if ((((from >= starts) || (m == 0usize)) || (starts > src.len()))
        || ((m - 1usize) > (src.len() - starts)))
    {
        return starts;
    };
    for i in from..starts {
        if std_bytes_eq(&(&(src)[i..(i + m)]), needle) {
            return i;
        };
    }
    starts
}

// pkg/regex/fast_lit_tests.blood:23
/// fast_lit structs stay within 64-byte Copy budget
#[test]
fn test_fast_lit_tests_23() -> Result<(), TestError> {
    assert!((std::mem::size_of::<FastLitPair>() <= 64usize));
    assert!((std::mem::size_of::<FastLitRepl>() <= 64usize));
    assert!((std::mem::size_of::<FastIcasePair>() <= 64usize));
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:29
/// fast_lit_find_from covers lengths 0..40, starts caps, and 256B skip loop
#[test]
fn test_fast_lit_tests_29() -> Result<(), TestError> {
    let mut needles: [String; 12] = [
        "".to_owned(),
        "q".to_owned(),
        "ab".to_owned(),
        "zqz".to_owned(),
        "abcd".to_owned(),
        "abcde".to_owned(),
        "abcdefgh".to_owned(),
        "123456789".to_owned(),
        "0123456789ab".to_owned(),
        "0123456789abcdef".to_owned(),
        "0123456789abcdefG".to_owned(),
        "0123456789abcdefGHIJKLMNOPQRSTUV".to_owned(),
    ];
    let mut lens: [usize; 11] = [
        0usize, 1usize, 3usize, 32usize, 33usize, 128usize, 129usize, 256usize, 300usize, 420usize,
        640usize,
    ];
    for needle in (needles).iter().cloned() {
        let mut lp: FastLitPair = fast_lit_pair_new((needle).as_bytes());
        let mut m: usize = needle.len();
        for n in (lens).iter().cloned() {
            let mut empty_hay: Bytes = fl_filled(n, b'.');
            let mut starts: usize = if (m > 0usize) && (n >= m) {
                ((n - m) + 1usize)
            } else {
                0usize
            };
            assert!(
                (fast_lit_find_from(
                    &((empty_hay).as_slice()),
                    0usize,
                    starts,
                    (needle).as_bytes(),
                    lp
                ) == starts)
            );
            if (m > 0usize) && (n >= m) {
                let mut positions: [usize; 3] = [0usize, ((n - m) / 2usize), (n - m)];
                for pos in (positions).iter().cloned() {
                    let mut hay: Bytes = fl_filled(n, b'.');
                    fl_put(&mut (hay), pos, (needle).as_bytes());
                    assert!(
                        (fast_lit_find_from(
                            &((hay).as_slice()),
                            0usize,
                            starts,
                            (needle).as_bytes(),
                            lp
                        ) == pos)
                    );
                    assert!(
                        (fast_lit_find_from(
                            &((hay).as_slice()),
                            pos,
                            starts,
                            (needle).as_bytes(),
                            lp
                        ) == pos)
                    );
                    assert!(
                        (fast_lit_find_from(
                            &((hay).as_slice()),
                            (pos + 1usize),
                            starts,
                            (needle).as_bytes(),
                            lp
                        ) == starts)
                    );
                    assert!(
                        (fast_lit_find_from(
                            &((hay).as_slice()),
                            0usize,
                            pos,
                            (needle).as_bytes(),
                            lp
                        ) == pos)
                    );
                    assert!(
                        (fast_lit_find_from(
                            &((hay).as_slice()),
                            0usize,
                            (pos + 1usize),
                            (needle).as_bytes(),
                            lp
                        ) == pos)
                    );
                }
            };
        }
    }
    let mut n3: String = "zqz".to_owned();
    let mut lp3: FastLitPair = fast_lit_pair_new((n3).as_bytes());
    let mut hit_offsets: [usize; 7] = [
        140usize, 260usize, 300usize, 383usize, 384usize, 520usize, 637usize,
    ];
    for ho in (hit_offsets).iter().cloned() {
        let mut hay: Bytes = fl_filled(640usize, b'.');
        if (ho > 50usize) {
            fl_put(&mut (hay), 10usize, ("z.z").as_bytes());
            fl_put(&mut (hay), 20usize, (".qz").as_bytes());
            fl_put(&mut (hay), 30usize, ("z..").as_bytes());
        };
        fl_put(&mut (hay), ho, (n3).as_bytes());
        let mut starts: usize = ((640usize - 3usize) + 1usize);
        assert!(
            (fast_lit_find_from(&((hay).as_slice()), 0usize, starts, (n3).as_bytes(), lp3)
                == fl_oracle_find(&((hay).as_slice()), 0usize, starts, (n3).as_bytes()))
        );
    }
    let mut hay: Bytes = fl_filled(16usize, b'a');
    let mut bad_lp: FastLitPair = fast_lit_pair_from(("aa").as_bytes(), 0usize, 0usize, b'a', b'a');
    assert!(
        (fast_lit_find_from(
            &((hay).as_slice()),
            0usize,
            15usize,
            ("aa").as_bytes(),
            bad_lp
        ) == 15usize)
    );
    let mut good_lp: FastLitPair = fast_lit_pair_new(("aa").as_bytes());
    assert!(
        (fast_lit_find_from(
            &((hay).as_slice()),
            0usize,
            usize::MAX,
            ("aa").as_bytes(),
            good_lp
        ) == usize::MAX)
    );
    assert!(
        (fast_lit_find_from(
            &((hay).as_slice()),
            0usize,
            16usize,
            ("aa").as_bytes(),
            good_lp
        ) == 16usize)
    );
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:85
/// fast_lit_replace_inplace covers u16/u32/u64/8B-slow stores, overlaps, and guards
#[test]
fn test_fast_lit_tests_85() -> Result<(), TestError> {
    let mut pairs: [(String, String); 8] = [
        ("ab".to_owned(), "XY".to_owned()),
        ("aba".to_owned(), "aab".to_owned()),
        ("ABCD".to_owned(), "1234".to_owned()),
        ("abcdefgh".to_owned(), "87654321".to_owned()),
        ("123456789".to_owned(), "abcdefghi".to_owned()),
        ("0123456789abcdef".to_owned(), "FEDCBA9876543210".to_owned()),
        (
            "0123456789abcdefG".to_owned(),
            "FEDCBA9876543210x".to_owned(),
        ),
        (
            "0123456789abcdef0123456789abcde".to_owned(),
            "zyxwvutsrqponmlkzyxwvutsrqponml".to_owned(),
        ),
    ];
    for (needle, repl) in (pairs).iter().cloned() {
        let mut m: usize = needle.len();
        let mut lp: FastLitPair = fast_lit_pair_new((needle).as_bytes());
        let mut n: usize = 360usize;
        let mut hay: Bytes = fl_filled(n, b'.');
        fl_put(&mut (hay), 0usize, (needle).as_bytes());
        fl_put(&mut (hay), 63usize, (needle).as_bytes());
        fl_put(&mut (hay), 128usize, (needle).as_bytes());
        fl_put(&mut (hay), 200usize, (needle).as_bytes());
        let mut tail_pos: usize = (n - m);
        fl_put(&mut (hay), tail_pos, (needle).as_bytes());
        let mut starts: usize = tail_pos;
        let mut dst: &mut [u8] = {
            let end = n;
            &mut (hay)[0usize..end]
        };
        let (cnt, last_end) = fast_lit_replace_inplace(
            dst,
            starts,
            0usize,
            (needle).as_bytes(),
            (repl).as_bytes(),
            lp,
        );
        assert!((cnt == 4usize));
        assert!((last_end == (200usize + m)));
        assert!(std_bytes_eq(&(&(hay)[0usize..m]), (repl).as_bytes()));
        assert!(std_bytes_eq(
            &(&(hay)[63usize..(63usize + m)]),
            (repl).as_bytes()
        ));
        assert!(std_bytes_eq(
            &(&(hay)[128usize..(128usize + m)]),
            (repl).as_bytes()
        ));
        assert!(std_bytes_eq(
            &(&(hay)[200usize..(200usize + m)]),
            (repl).as_bytes()
        ));
        assert!(std_bytes_eq(
            &(&(hay)[tail_pos..(tail_pos + m)]),
            (needle).as_bytes()
        ));
    }
    let mut aaa: Bytes = fl_filled(7usize, b'a');
    let mut lp_a: FastLitPair = fast_lit_pair_new(("aaa").as_bytes());
    let mut dst_a: &mut [u8] = {
        let end = 7usize;
        &mut (aaa)[0usize..end]
    };
    let (cnt_a, end_a) = fast_lit_replace_inplace(
        dst_a,
        5usize,
        0usize,
        ("aaa").as_bytes(),
        ("aba").as_bytes(),
        lp_a,
    );
    assert!(((cnt_a == 2usize) && (end_a == 6usize)));
    assert!(std_bytes_eq(&((aaa).as_slice()), b"abaabaa"));
    let mut guard_buf: Bytes = fl_filled(8usize, b'x');
    let mut bad3: FastLitPair = fast_lit_pair_from(("xxx").as_bytes(), 1usize, 1usize, b'x', b'x');
    let mut lp_x: FastLitPair = fast_lit_pair_new(("xxx").as_bytes());
    let mut gdst: &mut [u8] = {
        let end = 8usize;
        &mut (guard_buf)[0usize..end]
    };
    assert!(
        (fast_lit_replace_inplace(
            gdst,
            6usize,
            0usize,
            ("xxx").as_bytes(),
            ("yyy").as_bytes(),
            bad3
        ) == (0usize, 0usize))
    );
    assert!(
        (fast_lit_replace_inplace(
            gdst,
            6usize,
            0usize,
            ("xxx").as_bytes(),
            ("yy").as_bytes(),
            lp_x
        ) == (0usize, 0usize))
    );
    assert!(
        (fast_lit_replace_inplace(
            gdst,
            6usize,
            6usize,
            ("xxx").as_bytes(),
            ("yyy").as_bytes(),
            lp_x
        ) == (0usize, 0usize))
    );
    assert!(std_bytes_eq(&((guard_buf).as_slice()), b"xxxxxxxx"));
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:139
/// fast_pair_mask128_m reports exact and masked 128-byte hits
#[test]
fn test_fast_lit_tests_139() -> Result<(), TestError> {
    let mut a: Bytes = fl_filled(128usize, b'.');
    let mut b: Bytes = fl_filled(128usize, b'.');
    let mut v1: Lane<32> = Lane::<32>::splat(b'a');
    let mut v2: Lane<32> = Lane::<32>::splat(b'!');
    let mut vm1: Lane<32> = Lane::<32>::splat(32u8);
    let mut z: Lane<32> = Lane::<32>::splat(0u8);
    assert!(
        (fast_pair_mask128(&((a).as_slice()), &((b).as_slice()), 0usize, v1, v2)
            == (false, 0usize, 0usize))
    );
    fl_put(&mut (a), 5usize, b"A");
    assert!(
        (fast_pair_mask128_m(&((a).as_slice()), &((b).as_slice()), 0usize, v1, vm1, v2, z)
            == (false, 0usize, 0usize))
    );
    fl_put(&mut (b), 5usize, b"!");
    fl_put(&mut (a), 127usize, b"a");
    fl_put(&mut (b), 127usize, b"!");
    let (ok, lo, hi) =
        fast_pair_mask128_m(&((a).as_slice()), &((b).as_slice()), 0usize, v1, vm1, v2, z);
    assert!(((ok && (lo == (1usize << 5usize))) && (hi == (1usize << 63usize))));
    let (ok_ex, lo_ex, hi_ex) =
        fast_pair_mask128(&((a).as_slice()), &((b).as_slice()), 0usize, v1, v2);
    assert!(((ok_ex && (lo_ex == 0usize)) && (hi_ex == (1usize << 63usize))));
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:159
/// fast_lit_repl_from accepts exact and longer repl across all store widths
#[test]
fn test_fast_lit_tests_159() -> Result<(), TestError> {
    let mut z0: FastLitRepl = fast_lit_repl_from(b"", 0usize);
    assert!(
        (((((z0.rq0 == 0usize) && (z0.rq1 == 0usize)) && (z0.tail == 0usize)) && (z0.r01 == 0u16))
            && (z0.r2 == 0u8))
    );
    let mut z1: FastLitRepl = fast_lit_repl_from(b"X", 1usize);
    assert!(
        (((((z1.rq0 == 0usize) && (z1.rq1 == 0usize)) && (z1.tail == 0usize)) && (z1.r01 == 0u16))
            && (z1.r2 == 0u8))
    );
    let mut full: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012345";
    let mut widths: [usize; 8] = [
        2usize, 3usize, 4usize, 8usize, 9usize, 16usize, 17usize, 25usize,
    ];
    for m in (widths).iter().cloned() {
        let mut exact: &[u8] = (&(full)[0..m]);
        let mut buf: Bytes = fl_filled((m + 2usize), b'.');
        let mut dst: &mut [u8] = {
            let end = (m + 2usize);
            &mut (buf)[0usize..end]
        };
        let mut lr: FastLitRepl = fast_lit_repl_from(exact, m);
        fast_lit_store_repl(dst, 1usize, exact, m, lr);
        assert!((((buf).as_slice())[0usize] == b'.'));
        assert!(std_bytes_eq(&(&(buf)[1usize..(1usize + m)]), exact));
        assert!((((buf).as_slice())[(1usize + m)] == b'.'));
        let mut buf2: Bytes = fl_filled((m + 2usize), b'#');
        let mut dst2: &mut [u8] = {
            let end = (m + 2usize);
            &mut (buf2)[0usize..end]
        };
        let mut lr2: FastLitRepl = fast_lit_repl_from(full, m);
        fast_lit_store_repl(dst2, 1usize, full, m, lr2);
        assert!((((buf2).as_slice())[0usize] == b'#'));
        assert!(std_bytes_eq(&(&(buf2)[1usize..(1usize + m)]), exact));
        assert!((((buf2).as_slice())[(1usize + m)] == b'#'));
    }
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:189
/// fast_lit_spare_cap_lim scales 8x + 64 KiB and clamps at FAST_SPARE_LIMIT
#[test]
fn test_fast_lit_tests_189() -> Result<(), TestError> {
    let mut knee: usize = ((FAST_SPARE_LIMIT - 65_536usize) / 8usize);
    assert!((knee == 516_096usize));
    assert!((fast_lit_spare_cap_lim(0usize) == 65_536usize));
    assert!((fast_lit_spare_cap_lim(1usize) == 65_544usize));
    assert!((fast_lit_spare_cap_lim((knee - 1usize)) == (FAST_SPARE_LIMIT - 8usize)));
    assert!((fast_lit_spare_cap_lim(knee) == FAST_SPARE_LIMIT));
    assert!((fast_lit_spare_cap_lim((knee + 1usize)) == FAST_SPARE_LIMIT));
    assert!((fast_lit_spare_cap_lim(((FAST_SPARE_LIMIT / 8usize) - 1usize)) == FAST_SPARE_LIMIT));
    assert!((fast_lit_spare_cap_lim((FAST_SPARE_LIMIT / 8usize)) == FAST_SPARE_LIMIT));
    assert!((fast_lit_spare_cap_lim(FAST_SPARE_LIMIT) == FAST_SPARE_LIMIT));
    assert!((fast_lit_spare_cap_lim((FAST_SPARE_LIMIT + 1usize)) == FAST_SPARE_LIMIT));
    assert!((fast_lit_spare_cap_lim(usize::MAX) == FAST_SPARE_LIMIT));
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:204
/// fast_lit_spare_max bounds expansion and never overflows
#[test]
fn test_fast_lit_tests_204() -> Result<(), TestError> {
    assert!((fast_lit_spare_max(0usize, 0usize, 0usize, 3usize, 10usize) == Some(0usize)));
    assert!((fast_lit_spare_max(100usize, 98usize, 0usize, 3usize, 2usize) == Some(100usize)));
    assert!(
        (fast_lit_spare_max(FAST_SPARE_LIMIT, 1usize, 0usize, 1usize, 1usize)
            == Some(FAST_SPARE_LIMIT))
    );
    assert!(matches!(
        fast_lit_spare_max((FAST_SPARE_LIMIT + 1usize), 1usize, 0usize, 1usize, 1usize),
        None
    ));
    assert!((fast_lit_spare_max(10usize, 9usize, 0usize, 2usize, 4usize) == Some(20usize)));
    assert!(matches!(
        fast_lit_spare_max(10usize, 9usize, 9usize, 2usize, 4usize),
        None
    ));
    assert!(matches!(
        fast_lit_spare_max(10usize, 11usize, 0usize, 2usize, 4usize),
        None
    ));
    assert!(matches!(
        fast_lit_spare_max(10usize, 9usize, 0usize, 0usize, 4usize),
        None
    ));
    assert!(matches!(
        fast_lit_spare_max(usize::MAX, usize::MAX, 0usize, 1usize, 2usize),
        None
    ));
    assert!(matches!(
        fast_lit_spare_max(16usize, 16usize, 0usize, 1usize, usize::MAX),
        None
    ));
    assert!(
        (fast_lit_spare_max(10usize, 10usize, 0usize, 1usize, 6_561usize) == Some(65_610usize))
    );
    assert!(matches!(
        fast_lit_spare_max(10usize, 10usize, 0usize, 1usize, 6_562usize),
        None
    ));
    assert!(
        (fast_lit_spare_max(516_095usize, 1usize, 0usize, 1usize, 3_678_202usize)
            == Some((FAST_SPARE_LIMIT - 8usize)))
    );
    assert!(matches!(
        fast_lit_spare_max(516_095usize, 1usize, 0usize, 1usize, 3_678_203usize),
        None
    ));
    assert!(
        (fast_lit_spare_max((FAST_SPARE_LIMIT - 1usize), 1usize, 0usize, 1usize, 2usize)
            == Some(FAST_SPARE_LIMIT))
    );
    assert!(matches!(
        fast_lit_spare_max((FAST_SPARE_LIMIT - 1usize), 1usize, 0usize, 1usize, 3usize),
        None
    ));
    assert!(matches!(
        fast_lit_spare_max(FAST_SPARE_LIMIT, 1usize, 0usize, 1usize, 2usize),
        None
    ));
    Ok(())
}

// pkg/regex/fast_lit_tests.blood:224
/// fast_icase handles lengths 1..70, mixed case, and never folds non-letters
#[test]
fn test_fast_lit_tests_224() -> Result<(), TestError> {
    let mut needle_long: String =
        "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_AbCdEfGhIjKlMnOpQrStUvWxYz012345".to_owned();
    let mut cases: [String; 8] = [
        "a".to_owned(),
        "Ab".to_owned(),
        "FoO".to_owned(),
        "AbCd".to_owned(),
        "AbCdEfGh".to_owned(),
        "AbCdEfGhI".to_owned(),
        "AbCdEfGhIjKlMnOp".to_owned(),
        needle_long.to_owned(),
    ];
    for needle in (cases).iter().cloned() {
        let mut m: usize = needle.len();
        let mut ip: FastIcasePair = fast_icase_pair_new((needle).as_bytes());
        let mut hay: Bytes = fl_filled(240usize, b'.');
        let mut toggled: Bytes = fl_filled(m, b'.');
        let mut ts: &mut [u8] = {
            let end = m;
            &mut (toggled)[0usize..end]
        };
        let mut nb: &[u8] = (needle).as_bytes();
        for i in 0..m {
            let mut b: u8 = (nb)[i];
            (ts)[i] = if (b >= b'A') && (b <= b'Z') {
                (b + 32u8)
            } else if (b >= b'a') && (b <= b'z') {
                (b - 32u8)
            } else {
                b
            };
        }
        fl_put(&mut (hay), 135usize, &((toggled).as_slice()));
        let mut starts: usize = ((240usize - m) + 1usize);
        assert!(
            (fast_icase_find_from(&((hay).as_slice()), 0usize, starts, (needle).as_bytes(), ip)
                == 135usize)
        );
        assert!(
            (fast_icase_find_from(
                &((hay).as_slice()),
                136usize,
                starts,
                (needle).as_bytes(),
                ip
            ) == starts)
        );
        assert!(
            (fast_icase_find_from(
                &((hay).as_slice()),
                0usize,
                135usize,
                (needle).as_bytes(),
                ip
            ) == 135usize)
        );
    }
    let mut ip_sym: FastIcasePair = fast_icase_pair_new(("_[A@").as_bytes());
    assert!(
        (fast_icase_find_from(
            b"_{A@ _{a@ \x7f[A@ _[a` _[a@",
            0usize,
            21usize,
            ("_[A@").as_bytes(),
            ip_sym
        ) == 20usize)
    );
    let mut ip_hi: FastIcasePair = fast_icase_pair_new(b"a\xe0z");
    assert!((fast_icase_find_from(b"A\xc0Z a\xe0Z", 0usize, 5usize, b"a\xe0z", ip_hi) == 4usize));
    let mut ip_hi20: FastIcasePair = fast_icase_pair_new(b"0123456789abcdef\xe0xyz");
    assert!(
        (fast_icase_find_from(
            b"0123456789ABCDEF\xc0XYZ",
            0usize,
            1usize,
            b"0123456789abcdef\xe0xyz",
            ip_hi20
        ) == 1usize)
    );
    assert!(
        (fast_icase_find_from(
            b"0123456789ABCDEF\xe0XYZ",
            0usize,
            1usize,
            b"0123456789abcdef\xe0xyz",
            ip_hi20
        ) == 0usize)
    );
    let mut ip_hi1: FastIcasePair = fast_icase_pair_new(b"\xe0");
    assert!((fast_icase_find_from(b"\xc0\xe0", 0usize, 2usize, b"\xe0", ip_hi1) == 1usize));
    let (k1, k2) = std_bytes_find_pair_offsets(("abcdefghij").as_bytes());
    let mut cp: FastIcasePair = fast_icase_pair_from(
        ("abcdefghij").as_bytes(),
        k1,
        k2,
        ("abcdefghij").as_bytes()[k1],
        32u8,
        ("abcdefghij").as_bytes()[k2],
        32u8,
    );
    assert!(
        (fast_icase_find_from(
            b"...AbCdEfGhIj...",
            0usize,
            7usize,
            ("abcdefghij").as_bytes(),
            cp
        ) == 3usize)
    );
    Ok(())
}
