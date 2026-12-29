// Cross-check the compact table against complete regex matching for all
// strings up to length 5 over a small alphabet, plus raw bytes and Unicode.
use blood_regex::{Matcher, Options};
#[test]
fn table_parity() {
    for pat in [
        "ab|ac",
        "ab+c?",
        "ab{1,3}c",
        "a[^c]*b",
        "(ab|ba)*c",
        "a(?:b|c)*a+",
        "a.*b",
        "(a?)*b",
        "a{2,4}b[01]",
        "a(?:b+)?c",
        "[a-c]+[0-1]?",
        "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}",
    ] {
        let matcher = Matcher::new(&[pat.to_owned()], Options::default()).unwrap();
        let reference = regex::bytes::Regex::new(pat).unwrap();
        assert!(matcher.has_compact_dfa(), "{pat}");
        for n in 0..=5 {
            for mut bits in 0..5usize.pow(n) {
                let bytes: Vec<_> = (0..n)
                    .map(|_| {
                        let b = b"abc01"[bits % 5];
                        bits /= 5;
                        b
                    })
                    .collect();
                assert_eq!(
                    matcher.is_match(&bytes).unwrap(),
                    reference.is_match(&bytes),
                    "{pat} {bytes:?}"
                );
            }
        }
        for bytes in [
            b"a\xffb".as_slice(),
            "aébc".as_bytes(),
            b"a\nb",
            b"svc-12 ms=900",
            b"svc-16 ms=899",
        ] {
            assert_eq!(
                matcher.is_match(bytes).unwrap(),
                reference.is_match(bytes),
                "{pat} {bytes:?}"
            );
        }
    }
}
#[test]
fn prefer_required_literal_when_leading_hints_are_dense() {
    let opts = Options::default();
    let re = Matcher::new(&["user-(0[0-9]|1[0-5]).*rc=[45][0-9]{2}".to_owned()], opts).unwrap();
    let mut log = "user-01 rc=200\n".repeat(2000);
    log.push_str("user-00 rc=500\n");
    let (hits, stats) = re.line_ranges(log.as_bytes()).unwrap();
    assert_eq!(hits.len(), 1);
    assert!(stats.tried_required);
    assert!(stats.candidates < 100);
}
