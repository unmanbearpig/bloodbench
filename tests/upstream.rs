// Input/output assertions from anomalyco/blood v0.0.19, Copyright 2026
// Anomaly, MIT. Each row retains the upstream file and line number.
use bloodbench::Search;
mod common;
use common::compare;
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
