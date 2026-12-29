use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tempfile::TempDir;

fn write(root: &Path, path: &str, data: &[u8]) {
    let p = root.join(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}
fn cli(root: &Path, args: &[&str], input: &[u8], code: i32) -> Vec<u8> {
    let mut proc = Command::new(env!("CARGO_BIN_EXE_bgrep"))
        .current_dir(root)
        .env_remove("BGREP_CONFIG_PATH")
        .env_remove("RIPGREP_CONFIG_PATH")
        .env("HOME", root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(e) = proc.stdin.take().unwrap().write_all(input) {
        // A usage error can close stdin before the parent writes. Check the exit status below.
        assert!(
            code == 2 && e.kind() == std::io::ErrorKind::BrokenPipe,
            "{e}"
        );
    }
    let out = proc.wait_with_output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{args:?} {:?} {:?}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}
#[test]
fn nested_negation() {
    // walk_tests.blood:360
    let d = TempDir::new().unwrap();
    let r = d.path();
    for (p, t) in [
        (".gitignore", "*.log\n!keep.log\nbuild/\n"),
        (".ignore", "secret.txt\n"),
        (".git/info/exclude", "scratch.txt\n"),
        ("src/.gitignore", "*.rs\n!main.rs\n"),
    ] {
        write(r, p, t.as_bytes());
    }
    for p in [
        "keep.log",
        "a.log",
        "README.md",
        "scratch.txt",
        "secret.txt",
        "build/x.rs",
        ".hid/h.txt",
        "src/main.rs",
        "src/nested/deep.rs",
        "src/nested/a.log",
        "src/nested/keep.log",
    ] {
        write(r, p, b"x");
    }
    let expected = "README.md\nkeep.log\nsrc/main.rs\nsrc/nested/keep.log\n";
    assert_eq!(
        cli(r, &["--files", "--sort", "path"], b"", 0),
        expected.as_bytes()
    );
    assert_eq!(cli(r, &["--files", "-trust"], b"", 0), b"src/main.rs\n");
    assert_eq!(
        cli(r, &["--files", "-g", "*.log", "--sort", "path"], b"", 0),
        b"a.log\nkeep.log\nsrc/nested/a.log\nsrc/nested/keep.log\n"
    );
    assert_eq!(cli(r, &["-n", "x", "a.log"], b"", 0), b"1:x\n");
}
#[test]
fn ignore_precedence() {
    // walk_tests.blood:398
    let d = TempDir::new().unwrap();
    let r = d.path();
    for (p, t) in [
        (".git/info/exclude", "*.c\n!x.d\n"),
        (".gitignore", "!x.c\n*.d\n*.p\n*.q\n"),
        (".ignore", "!*.p\n!*.q\n*.a\n"),
        (".rgignore", "*.p\n*.b\n"),
        ("sub/.gitignore", "!x.a\n"),
        ("sub/.ignore", "!x.b\n"),
    ] {
        write(r, p, t.as_bytes());
    }
    for p in ["x.a", "x.b", "x.c", "x.d", "x.p", "x.q"] {
        write(r, &format!("sub/{p}"), b"x");
    }
    assert_eq!(
        cli(r, &["--files", "--sort=path"], b"", 0),
        b"sub/x.c\nsub/x.q\n"
    );
}
#[test]
fn parallel_serial_and_depth() {
    let d = TempDir::new().unwrap();
    let r = d.path();
    for i in 0..80 {
        write(r, &format!("src/d{i}/file.rs"), b"one\nHIT\nHIT\n");
    }
    write(r, "src/a.rs", b"HIT");
    let sorted = cli(r, &["-c", "--sort", "path", "HIT", "src"], b"", 0);
    for j in ["-j1", "-j4"] {
        let out = cli(r, &[j, "-c", "HIT", "src"], b"", 0);
        let mut lines = out.split_inclusive(|x| *x == 10).collect::<Vec<_>>();
        lines.sort();
        assert_eq!(lines.len(), 81);
        assert_eq!(lines.concat(), sorted);
    }
    assert_eq!(
        cli(r, &["-d1", "-c", "HIT", "src"], b"", 0),
        b"src/a.rs:1\n"
    );
}
#[test]
fn stdin_status_and_json() {
    // output_tests.blood:23
    let d = TempDir::new().unwrap();
    let r = d.path();
    let data = b"x\nfoo foo\n";
    assert_eq!(cli(r, &["-n", "foo"], data, 0), b"2:foo foo\n");
    assert_eq!(cli(r, &["-in", "FOO", "-"], data, 0), b"2:foo foo\n");
    assert!(cli(r, &["zzz"], data, 1).is_empty());
    assert!(cli(r, &["("], data, 2).is_empty());
    assert!(cli(r, &["--unknown"], data, 2).is_empty());
    let json = cli(r, &["--json", "foo"], data, 0);
    let rows: Vec<serde_json::Value> = String::from_utf8(json)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        rows.iter()
            .map(|x| x["type"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["begin", "match", "end", "summary"]
    );
    let x = &rows[1]["data"];
    assert_eq!(x["line_number"], 2);
    assert_eq!(x["lines"]["text"], "foo foo\n");
    assert_eq!(x["absolute_offset"], 2);
    assert_eq!(x["submatches"][0]["end"], 3);
    assert_eq!(x["submatches"][1]["start"], 4);
}
#[test]
fn binary_utf16_null_and_compression() {
    let d = TempDir::new().unwrap();
    let r = d.path();
    write(r, "bin", b"one\0two\n");
    assert_eq!(cli(r, &["-a", "two", "bin"], b"", 0), b"one\0two\n");
    assert!(cli(r, &["two", "."], b"", 1).is_empty());
    assert_eq!(cli(r, &["--null-data", "two", "bin"], b"", 0), b"two\n\0");
    write(r, "u", b"\xff\xfeH\x00i\x00\n\x00");
    assert_eq!(cli(r, &["Hi", "u"], b"", 0), b"Hi\n");
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(b"x\nneedle\n").unwrap();
    write(r, "a.gz", &gz.finish().unwrap());
    assert_eq!(cli(r, &["-zn", "needle", "a.gz"], b"", 0), b"2:needle\n");
}
#[test]
fn context_and_replacements() {
    let d = TempDir::new().unwrap();
    let r = d.path();
    assert_eq!(
        cli(r, &["-n", "-C1", "hit"], b"a\nhit\nb\nc\nd\nhit\n", 0),
        b"1-a\n2:hit\n3-b\n--\n5-d\n6:hit\n"
    );
    assert_eq!(
        cli(r, &["-n", "-m1", "-A2", "a"], b"1\na A\na B\n4\n5\n", 0),
        b"2:a A\n3:a B\n4-4\n"
    );
    assert_eq!(
        cli(
            r,
            &["-o", "-r", "${key}=$2", r"(?P<key>\w+):(\d+)"],
            b"x:1 y:2\n",
            0
        ),
        b"x=1\ny=2\n"
    );
}
#[cfg(unix)]
#[test]
fn raw_path_is_preserved() {
    use std::os::unix::ffi::OsStrExt;
    let d = TempDir::new().unwrap();
    fs::write(
        d.path().join(std::ffi::OsStr::from_bytes(b"x\xff")),
        b"hit\n",
    )
    .unwrap();
    assert_eq!(cli(d.path(), &["--files", "-0"], b"", 0), b"x\xff\0");
}

#[test]
fn types_and_configuration() {
    let d = TempDir::new().unwrap();
    let r = d.path();
    let text = String::from_utf8(cli(r, &["--type-list"], b"", 0)).unwrap();
    assert_eq!(text.lines().count(), 249);
    assert!(text.lines().any(|l| l == "blood: *.blood"));
    write(r, "config", b"\xef\xbb\xbf# case\n-i\n-n\n");
    write(r, "f", b"Hello\nhello\n");
    for (opts, want) in [
        (vec!["hello", "f"], "1:Hello\n2:hello\n"),
        (vec!["-s", "hello", "f"], "2:hello\n"),
        (vec!["--no-config", "hello", "f"], "hello\n"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_bgrep"))
            .current_dir(r)
            .env("BGREP_CONFIG_PATH", "config")
            .args(opts)
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, want.as_bytes());
    }
}
#[test]
fn count_large_file_and_early_match() {
    let d = TempDir::new().unwrap();
    let r = d.path();
    let mut bytes = vec![b'x'; 262_142];
    bytes.extend_from_slice(b"marker\nnext\nmarker\n");
    write(r, "f", &bytes);
    assert_eq!(
        cli(r, &["-m1", "-A1", "-o", "marker", "f"], b"", 0),
        b"marker\nnext\n"
    );
    assert_eq!(cli(r, &["-c", "marker", "f"], b"", 0), b"2\n");
    assert!(cli(r, &["-q", "marker", "absent", "f"], b"", 0).is_empty());
}
#[test]
fn invalid_flag_type_and_encoding() {
    let d = TempDir::new().unwrap();
    for args in [
        vec!["-t", "notatype", "a"],
        vec!["-j", "99999999999999999999", "a"],
        vec!["--colors=", "a"],
        vec!["--encoding", "shift_jis", "x"],
        vec!["--max-filesize", "bad", "x"],
    ] {
        cli(d.path(), &args, b"", 2);
    }
}
#[cfg(unix)]
#[test]
fn non_utf8_pattern_and_ignore_paths() {
    use std::os::unix::ffi::OsStrExt;
    let d = TempDir::new().unwrap();
    let r = d.path();
    for (p, t) in [
        (b"pat-\xff", b"hello\n".as_slice()),
        (b"ign-\xfe", b"skip\n".as_slice()),
    ] {
        fs::write(r.join(std::ffi::OsStr::from_bytes(p)), t).unwrap()
    }
    write(r, "src/f", b"hello\n");
    write(r, "src/skip", b"hello\n");
    let res = Command::new(env!("CARGO_BIN_EXE_bgrep"))
        .current_dir(r)
        .arg(std::ffi::OsStr::from_bytes(b"-fpat-\xff"))
        .arg(std::ffi::OsStr::from_bytes(b"--ignore-file=ign-\xfe"))
        .arg("src")
        .arg("--no-config")
        .output()
        .unwrap();
    assert_eq!(res.stdout, b"src/f:hello\n");
}

#[test]
fn late_binary_stops_before_nul_and_never_emits_it() {
    let d = TempDir::new().unwrap();
    let mut data = b"early_hit\n".to_vec();
    data.extend(vec![b' '; 70000]);
    data.extend_from_slice(b"X\nlate_hit\0tail\n");
    write(d.path(), "bin", &data);
    let out = cli(d.path(), &["hit", "bin"], b"", 0);
    assert!(out.starts_with(b"early_hit\nbinary file matches"));
    assert!(!out.contains(&0));
}

#[test]
fn cache_tracks_changes_and_deletions() {
    let d = TempDir::new().unwrap();
    let r = d.path();
    let query = || {
        Command::new(env!("CARGO_BIN_EXE_bgrep"))
            .current_dir(r)
            .env("BGREP_CACHE_DIR", r.join("cache"))
            .env_remove("BGREP_NO_CACHE")
            .args(["--no-config", "--cache", "-F", "needle", "src"])
            .output()
            .unwrap()
    };
    write(r, "src/a", b"nothing\n");
    write(r, "src/b", b"needle\n");
    assert_eq!(query().stdout, b"src/b:needle\n");
    assert!(r.join("cache").read_dir().unwrap().next().is_some());
    fs::remove_file(r.join("src/b")).unwrap();
    write(r, "src/a", b"needle changed\n");
    assert_eq!(query().stdout, b"src/a:needle changed\n");
}
