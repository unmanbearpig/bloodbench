use blood_regex::{Matcher, Options};
#[test]
fn wide_literals() {
    // v015_regex_parity_tests.blood:359-409
    for n in [1000, 5000] {
        let pattern = (0..n)
            .map(|i| format!("tok{i:04}"))
            .collect::<Vec<_>>()
            .join("|");
        let m = Matcher::new(&[pattern], Options::default()).unwrap();
        assert_eq!(
            m.spans(b"xx tok0500 yy").unwrap(),
            std::iter::once(3..10).collect::<Vec<_>>()
        );
        assert_eq!(
            m.spans(b"tok0001 tok0500 tok0999").unwrap(),
            [0..7, 8..15, 16..23]
        );
        assert!(m.spans(format!("tok{n:04}").as_bytes()).unwrap().is_empty());
        let mut hay = "alpha bravo charlie delta echo foxtrot golf hotel\n".repeat(80000);
        let end = hay.len();
        hay.push_str(&format!("tail tok{:04} tail\n", n - 1));
        assert_eq!(
            m.spans(hay.as_bytes()).unwrap(),
            std::iter::once(end + 5..end + 12).collect::<Vec<_>>()
        );
    }
}
#[test]
fn dense_saturated_and_tail_lanes() {
    for (p, needle) in [
        ("abx|cdy|efz", "cdy"),
        ("val0|val1", "val1"),
        ("needle", "needle"),
    ] {
        let re = Matcher::new(&[p.to_owned()], Options::default()).unwrap();
        for len in [31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257] {
            for offset in 0..=len {
                let data = "x".repeat(offset) + needle + &"y".repeat(len - offset);
                let (ranges, _) = re.line_ranges(data.as_bytes()).unwrap();
                assert_eq!(ranges.len(), 1);
                assert_eq!(ranges[0], 0..data.len());
            }
        }
    }
}
