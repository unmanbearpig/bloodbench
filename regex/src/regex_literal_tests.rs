// Ported from pkg/regex/regex_literal_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_literal_tests.blood:3
/// exact regex literals preserve scalar boundaries and byte widths
#[test]
fn test_regex_literal_tests_3() -> Result<(), TestError> {
    let mut bytes: Vec<u8> = Vec::<u8>::new();
    let mut mask: usize = 0;
    let mut scalars: [usize; 9] = [
        0x7F, 0x80, 0x7FF, 0x800, 0xD7FF, 0xE000, 0xFFFF, 0x10000, 0x10FFFF,
    ];
    for c in (scalars).iter().cloned() {
        let mut fs = fixed_scalar(&(pat_one(c)));
        let mut before = (bytes).len();
        literal_push(&mut (bytes), &mut (mask), fs);
        assert!(((bytes).len() == (before + fs.width)));
    }
    assert!((mask == 0));
    assert!(std_bytes_eq(&(bytes),b"\x7F\xC2\x80\xDF\xBF\xE0\xA0\x80\xED\x9F\xBF\xEE\x80\x80\xEF\xBF\xBF\xF0\x90\x80\x80\xF4\x8F\xBF\xBF"));
    Ok(())
}

// pkg/regex/regex_literal_tests.blood:17
/// surrogates and virtual or oversized code points never supply regex literal bytes
#[test]
fn test_regex_literal_tests_17() -> Result<(), TestError> {
    let mut bytes: Vec<u8> = vec![65];
    let mut invalid: [usize; 5] = [0xD800, 0xDFFF, 0x110000, 0xFFFF_FFFF, 0x1_0000_0041];
    for c in (invalid).iter().cloned() {
        assert!(((fixed_scalar(&(pat_one(c)))).width == 0));
        literal_push_scalar(c, &mut (bytes));
        assert!(std_bytes_eq(&(bytes), b"A"));
    }
    Ok(())
}
