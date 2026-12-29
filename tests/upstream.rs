// Input/output assertions from anomalyco/blood v0.0.19, Copyright 2026
// Anomaly, MIT. Each row retains the upstream file and line number.
use blood_regex::{Matcher, Options};
use blood_walk::Glob;
use bloodbench::Search;

fn compare(data: &str, run: impl Fn(&str) -> Result<(String, String), String>) {
    let mut errors = vec![];
    for line in data.lines() {
        match run(line) {
            Ok((got, want)) if got == want => (),
            Ok((got, _)) => errors.push(format!("{line} => {got:?}")),
            Err(e) => errors.push(format!("{line} ERROR {e}")),
        }
    }
    assert!(
        errors.is_empty(),
        "{} mismatches\n{}",
        errors.len(),
        errors.join("\n")
    );
}

#[test]
fn cli() {
    compare(include_str!("data/cli.jsonl"), |row| {
        let (_, op, args, s, want): (String, String, Vec<String>, String, String) =
            serde_json::from_str(row).unwrap();
        let options = bloodbench::Options::parse(args);
        let got = match op.as_str() {
            "output" => String::from_utf8(
                Search::new(options?)?
                    .search(b"a.txt", s.as_bytes(), true, true)?
                    .bytes,
            )
            .unwrap(),
            "type" => options?.walk.accepts(s.as_ref(), false)?.to_string(),
            "parse" => options.is_ok().to_string(),
            _ => unreachable!(),
        };
        Ok((got, want))
    });
}
#[test]
fn globs() {
    compare(include_str!("data/glob.jsonl"), |row| {
        let (_, pat, s, ci, flat, want): (String, String, String, bool, bool, bool) =
            serde_json::from_str(row).unwrap();
        Ok((
            Glob::new(&pat, ci, flat)?.matches(s.as_bytes()).to_string(),
            want.to_string(),
        ))
    });
}
#[test]
fn regex() {
    compare(include_str!("data/regex.jsonl"), |row| {
        let (_, op, pat, s, want): (String, String, String, String, String) =
            serde_json::from_str(row).unwrap();
        let opts = Options {
            pcre: op == "pcre",
            whole: op.contains("whole"),
            ..Options::default()
        };
        let matcher = Matcher::new(&[pat], opts)?;
        let spans = matcher.spans(s.as_bytes())?;
        let got = match op.as_str() {
            "pcre" | "v015_first" | "found" => spans
                .first()
                .map(|m| format!("{}-{}", m.start, m.end))
                .unwrap_or_else(|| "none".into()),
            "found_all" => spans
                .iter()
                .map(|m| format!("{}-{}", m.start, m.end))
                .collect::<Vec<_>>()
                .join(","),
            _ => (!spans.is_empty()).to_string(),
        };
        Ok((got, want))
    });
}
