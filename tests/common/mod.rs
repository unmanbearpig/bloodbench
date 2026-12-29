pub fn compare(data: &str, run: impl Fn(&str) -> Result<(String, String), String>) {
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
