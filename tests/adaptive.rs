use blood_regex::{Matcher, Options, Strategy};
use bloodbench::{Options as Cli, Search};
const PAT: &str = "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}";
fn run(p: &str, flags: &[&str], s: &str) -> String {
    let a = flags
        .iter()
        .copied()
        .chain([p])
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let result = Search::new(Cli::parse(a).unwrap())
        .unwrap()
        .search(b"a.txt", s.as_bytes(), false, false)
        .unwrap();
    String::from_utf8(result.bytes).unwrap()
}
// matching_tests.blood:2668
#[test]
fn adaptive_multi_hint_switch_and_revert() {
    let mut buf = String::new();
    for i in 0..220 {
        buf.push_str(if i % 2 == 1 {
            if i % 10 == 3 {
                "svc-20 host=node-01 ms=850\n"
            } else {
                "svc-20 host=node-01 ms=100\n"
            }
        } else if matches!(i, 0 | 126 | 128 | 200) {
            "svc-01 host=node-01 ms=850\n"
        } else {
            "svc-01 host=node-01 ms=100\n"
        });
    }
    buf.push_str("svc-15 host=node-01 ms=999");
    let want = "svc-01 host=node-01 ms=850\n".repeat(4) + "svc-15 host=node-01 ms=999\n";
    assert_eq!(run(PAT, &[], &buf), want);
    assert_eq!(run(PAT, &["-o"], &buf), want);
    assert_eq!(run(PAT, &["-c"], &buf), "5\n");
    assert_eq!(run(PAT, &["-cv"], &buf), "216\n");
    assert_eq!(
        run(PAT, &["-m3"], &buf),
        "svc-01 host=node-01 ms=850\n".repeat(3)
    );
    assert_eq!(
        run(PAT, &["-n"], &buf),
        "1:svc-01 host=node-01 ms=850\n127:svc-01 host=node-01 ms=850\n129:svc-01 host=node-01 ms=850\n201:svc-01 host=node-01 ms=850\n221:svc-15 host=node-01 ms=999\n"
    );
    let b = "svc-(0[0-9]|1[0-5]).*host=node-[01]";
    assert_eq!(run(b, &["-c"], &buf), "111\n");
    let numbered = run(b, &["-n"], &buf);
    for n in [127, 129, 191, 193, 221] {
        assert!(numbered.lines().any(|s| s.starts_with(&format!("{n}:"))));
    }
    for n in [128, 192] {
        assert!(!numbered.contains(&format!("{n}:")));
    }
    assert_eq!(run("svc-(0[0-9]|1[0-5]).*ms=[89]?", &["-c"], &buf), "111\n");
}
// matching_tests.blood:2744
#[test]
fn trial_eof_and_handoff() {
    let cold = "svc-01 host=node-01 ms=100\n";
    assert_eq!(run(PAT, &[], &cold.repeat(80)), "");
    let mut buf = String::new();
    for i in 0..1500 {
        buf.push_str(match i {
            1451 => "svc-20 host=node-01 ms=850\n",
            10 | 1450 | 1452 => "svc-01 host=node-01 ms=850\n",
            _ => cold,
        });
    }
    assert_eq!(
        run(PAT, &["-n"], &buf),
        "11:svc-01 host=node-01 ms=850\n1451:svc-01 host=node-01 ms=850\n1453:svc-01 host=node-01 ms=850\n"
    );
    assert_eq!(run(PAT, &["-c"], &buf), "3\n");
    let long = "x".repeat(1024) + "aafooaaz8x\n";
    assert_eq!(
        run("aafooa{1,2}z[89]x", &[], &("aafooa\n".repeat(64) + &long)),
        long
    );
}
// l1_bgrep_fast_tests.blood:242
#[test]
fn dense_alternation() {
    let data = "k0 k1 k2 k3 ".repeat(40)
        + "\nxkmalloc kmalloc kzalloc_2 kcalloc\n"
        + &"XXXX YYYY ZZZZ ".repeat(40)
        + "kcalloc";
    let p = "kmalloc|kzalloc|kcalloc";
    assert_eq!(run(p, &["--count-matches"], &data), "5\n");
    assert_eq!(run(p, &["-w", "--count-matches"], &data), "3\n");
    assert_eq!(run(p, &["-m1", "-c"], &data), "1\n");
    assert_eq!(run(p, &["-wob"], &data).lines().next(), Some("490:kmalloc"));
}
#[test]
fn common_pair_bails_out_only_when_dense() {
    for (p, tag) in [(PAT, "svc-"), ("job-(0[a-z]|1[b-h]).*ok", "job-")] {
        let m = Matcher::new(&[p.to_owned()], Options::default()).unwrap();
        let input = format!("{tag}21\n").repeat(200);
        let (_, stats) = m.line_ranges(input.as_bytes()).unwrap();
        assert_eq!(stats.strategy, Strategy::Alternatives);
        assert!(stats.false_positives >= 32);
        let (_, stats) = m.line_ranges(format!("{tag}01\n").as_bytes()).unwrap();
        assert_eq!(stats.strategy, Strategy::Common);
    }
}
#[test]
fn prefilter_matches_exhaustive_at_boundaries() {
    for p in [
        PAT,
        "(abc|abd).*x",
        "(abc|xyz)",
        "a{0,2}bc",
        "[0-9]+",
        "abc.*x|.*no",
        "^abc",
        "foo(bar)?",
        "a?b",
        "(?:aa|bb)z",
        "foo|",
        "é|xy",
        "(foo|bar)+z",
    ] {
        let m = Matcher::new(&[p.to_owned()], Options::default()).unwrap();
        let naive = regex::bytes::Regex::new(p).unwrap();
        for n in 0..=260 {
            let s = format!(
                "{}svc-09 ms=899\nabc x\nfoo\n\nxyz\né\nfoofoofooz\n{}abd x\nsvc-16 ms=800\nsvc-11 ms=999",
                ".".repeat(n),
                "x".repeat(260 - n)
            );
            let mut pos = 0;
            let expected = s
                .split_inclusive('\n')
                .filter_map(|l| {
                    let start = pos;
                    pos += l.len();
                    naive
                        .is_match(l.trim_end_matches('\n').as_bytes())
                        .then_some(start..pos)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                m.line_ranges(s.as_bytes()).unwrap().0,
                expected,
                "{p} at {n}"
            );
        }
    }
}
