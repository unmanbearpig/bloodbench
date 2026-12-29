// Input/output assertions from anomalyco/blood v0.0.19, Copyright 2026
// Anomaly, MIT. Each row retains the upstream file and line number.
use blood_regex::{Matcher, Options};
use shared::compare;
#[path = "../../../tests/common/mod.rs"]
mod shared;
#[test]
fn regex() {
    compare(include_str!("../../../tests/data/regex.jsonl"), |row| {
        let (_, op, pat, s, want): (String, String, String, String, String) =
            serde_json::from_str(row).unwrap();
        let opts = Options {
            pcre: op == "pcre",
            ascii: op == "whole",
            longest: matches!(op.as_str(), "found" | "found_all"),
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
