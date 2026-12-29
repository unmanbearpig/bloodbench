// Input/output assertions from anomalyco/blood v0.0.19, Copyright 2026
// Anomaly, MIT. Each row retains the upstream file and line number.
use blood_walk::Glob;
use shared::compare;
#[path = "../../../tests/common/mod.rs"]
mod shared;
#[test]
fn globs() {
    compare(include_str!("../../../tests/data/glob.jsonl"), |row| {
        let (_, pat, s, ci, flat, want): (String, String, String, bool, bool, bool) =
            serde_json::from_str(row).unwrap();
        Ok((
            Glob::new(&pat, ci, flat)?.matches(s.as_bytes()).to_string(),
            want.to_string(),
        ))
    });
}
