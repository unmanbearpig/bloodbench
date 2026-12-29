// Ported from pkg/walk/walk_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/walk_tests.blood:8
pub fn bytes(mut s: &str) -> Vec<u8> {
    (s).as_bytes().to_vec()
}

// pkg/walk/walk_tests.blood:11
pub fn fresh(mut name: &str) -> Result<String, IoError> {
    Ok({
        let mut root: String = format!("/tmp/walk-test-{}", name);
        (std_sys_Fs_remove_tree(&(root)))?;
        (std_sys_Fs_make_dir_all(&(root)))?;
        root.to_owned()
    })
}

// pkg/walk/walk_tests.blood:20
pub fn fresh_abs(mut name: &str) -> Result<String, IoError> {
    Ok({
        let mut root: String = if (std_os_target_os() == 2u8) {
            (std_sys_Fs_make_dir_all("/tmp"))?;
            let mut base: String =
                match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_resolve("/tmp"))? }) })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => "/tmp".to_owned(),
                };
            std_path_join(&(base), &(format!("walk-test-{}", name)))
        } else {
            format!("/tmp/walk-test-{}", name)
        };
        (std_sys_Fs_remove_tree(&(root)))?;
        (std_sys_Fs_make_dir_all(&(root)))?;
        root.to_owned()
    })
}

// pkg/walk/walk_tests.blood:35
pub fn fixture(mut root: &str) -> Result<(), IoError> {
    Ok({
        (std_sys_Fs_make_dir_all(&(std_path_join(root, "src/nested"))))?;
        (std_sys_Fs_make_dir_all(&(std_path_join(root, "build"))))?;
        (std_sys_Fs_make_dir_all(&(std_path_join(root, ".hid"))))?;
        (std_sys_Fs_make_dir_all(&(std_path_join(root, ".git/info"))))?;
        (std_sys_Fs_write(
            &(std_path_join(root, ".gitignore")),
            &(bytes("*.log\n!keep.log\nbuild/\n")),
        ))?;
        (std_sys_Fs_write(&(std_path_join(root, ".ignore")), &(bytes("secret.txt\n"))))?;
        (std_sys_Fs_write(
            &(std_path_join(root, ".git/info/exclude")),
            &(bytes("scratch.txt\n")),
        ))?;
        (std_sys_Fs_write(
            &(std_path_join(root, "src/.gitignore")),
            &(bytes("*.rs\n!main.rs\n")),
        ))?;
        (std_sys_Fs_write(&(std_path_join(root, "keep.log")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "a.log")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "README.md")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "scratch.txt")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "secret.txt")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "build/x.rs")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, ".hid/h.txt")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "src/main.rs")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "src/nested/deep.rs")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "src/nested/a.log")), &(bytes("x"))))?;
        (std_sys_Fs_write(&(std_path_join(root, "src/nested/keep.log")), &(bytes("x"))))?;
    })
}

// pkg/walk/walk_tests.blood:58
pub fn files(mut opts: &Options) -> Vec<String> {
    let mut w: Walk = Walk_new(&(*opts));
    let mut out: Vec<String> = Vec::<String>::new();
    {
        loop {
            match Walk_next(&mut (w)) {
                Some(e) => {
                    if let std_sys_FileKind::File = (e.kind) {
                        (out).push(e.rel.to_owned());
                    };
                }
                None => break,
            };
        }
    };
    (out).sort_by(|a, b| (a).cmp(b));
    out.clone()
}

// pkg/walk/walk_tests.blood:73
pub fn one_root(mut root: &str) -> Options {
    let mut roots: Vec<String> = vec![(root).to_owned()];
    Options_new(&(roots))
}

// pkg/walk/walk_tests.blood:78
pub fn same(mut got: &Vec<String>, mut want: &Vec<String>) -> bool {
    if ((*got).len() != (*want).len()) {
        return false;
    };
    for i in 0..(*want).len() {
        if ((*got)[i] != (*want)[i]) {
            return false;
        };
    }
    true
}

// pkg/walk/walk_tests.blood:86
/// the glob matcher is linear on many stars and understands ** and ?
#[test]
fn test_walk_tests_86() -> Result<(), TestError> {
    let mut stars: String = "*a*a*a*a*a*a*a*a*a*b".to_owned();
    let mut long: String = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned();
    assert!(!(glob_at(&(stars), 0, &(long), 0, CaseMode::Sensitive)));
    assert!(glob_at(
        &(stars),
        0,
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab",
        0,
        CaseMode::Sensitive
    ));
    assert!(glob_at("*.log", 0, "x.log", 0, CaseMode::Sensitive));
    assert!(!(glob_at("*.log", 0, "a/x.log", 0, CaseMode::Sensitive)));
    assert!(glob_at("**/x.log", 0, "a/b/x.log", 0, CaseMode::Sensitive));
    assert!(glob_at("a?c", 0, "abc", 0, CaseMode::Sensitive));
    assert!(!(glob_at("a?c", 0, "a/c", 0, CaseMode::Sensitive)));
    assert!(glob_at("ABC", 0, "abc", 0, CaseMode::Insensitive));
    assert!(!(glob_at("ABC", 0, "abc", 0, CaseMode::Sensitive)));
    Ok(())
}

// pkg/walk/walk_tests.blood:100
/// a double star spans zero or many segments at any depth
#[test]
fn test_walk_tests_100() -> Result<(), TestError> {
    assert!(glob_at("**/*.log", 0, "x.log", 0, CaseMode::Sensitive));
    assert!(glob_at("**/*.log", 0, "a/x.log", 0, CaseMode::Sensitive));
    assert!(glob_at(
        "**/*.log",
        0,
        "a/b/c/x.log",
        0,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("**/*.log", 0, "a/b/c/x.log.gz", 0, CaseMode::Sensitive)));
    assert!(glob_at("**/x", 0, "x", 0, CaseMode::Sensitive));
    assert!(glob_at("a/**/b", 0, "a/b", 0, CaseMode::Sensitive));
    assert!(glob_at("a/**/b", 0, "a/x/y/b", 0, CaseMode::Sensitive));
    assert!(!(glob_at("a/*/b", 0, "a/x/y/b", 0, CaseMode::Sensitive)));
    assert!(glob_at("*", 0, "leaf", 0, CaseMode::Sensitive));
    assert!(!(glob_at("*", 0, "a/leaf", 0, CaseMode::Sensitive)));
    Ok(())
}

// pkg/walk/walk_tests.blood:113
/// character classes support sets, ranges, negation, leading ], dashes, escapes and unclosed [
#[test]
fn test_walk_tests_113() -> Result<(), TestError> {
    assert!(glob_at("*.[oa]", 0, "foo.o", 0, CaseMode::Sensitive));
    assert!(glob_at("*.[oa]", 0, "lib.a", 0, CaseMode::Sensitive));
    assert!(!(glob_at("*.[oa]", 0, "foo.c", 0, CaseMode::Sensitive)));
    assert!(!(glob_at("*.[oa]", 0, "foo.oa", 0, CaseMode::Sensitive)));
    assert!(glob_at("*.py[cod]", 0, "mod.pyc", 0, CaseMode::Sensitive));
    assert!(glob_at("*.py[cod]", 0, "mod.pyo", 0, CaseMode::Sensitive));
    assert!(glob_at("*.py[cod]", 0, "mod.pyd", 0, CaseMode::Sensitive));
    assert!(!(glob_at("*.py[cod]", 0, "mod.py", 0, CaseMode::Sensitive)));
    assert!(glob_at("[a-z][0-9]", 0, "k7", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[a-z][0-9]", 0, "K7", 0, CaseMode::Sensitive)));
    assert!(glob_at("[a-f]", 0, "C", 0, CaseMode::Insensitive));
    assert!(glob_at("[A-F]", 0, "c", 0, CaseMode::Insensitive));
    assert!(glob_at("n[!0-9].txt", 0, "na.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("n[!0-9].txt", 0, "n5.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("m[^0-9].txt", 0, "ma.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("m[^0-9].txt", 0, "m5.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("r[]a].txt", 0, "r].txt", 0, CaseMode::Sensitive));
    assert!(glob_at("r[]a].txt", 0, "ra.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("r[]a].txt", 0, "rb.txt", 0, CaseMode::Sensitive)));
    assert!(!(glob_at("[!]]", 0, "]", 0, CaseMode::Sensitive)));
    assert!(glob_at("[!]]", 0, "x", 0, CaseMode::Sensitive));
    assert!(glob_at("d[!]-z].txt", 0, "d-.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("d[!]-z].txt", 0, "d].txt", 0, CaseMode::Sensitive)));
    assert!(!(glob_at("d[!]-z].txt", 0, "da.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("a[-z].txt", 0, "a-.txt", 0, CaseMode::Sensitive));
    assert!(glob_at("a[-z].txt", 0, "az.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("a[-z].txt", 0, "am.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("b[a-].txt", 0, "ba.txt", 0, CaseMode::Sensitive));
    assert!(glob_at("b[a-].txt", 0, "b-.txt", 0, CaseMode::Sensitive));
    assert!(glob_at("c[\\!a].txt", 0, "c!.txt", 0, CaseMode::Sensitive));
    assert!(glob_at("c[\\!a].txt", 0, "ca.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("c[\\!a].txt", 0, "cb.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("[a\\]]", 0, "]", 0, CaseMode::Sensitive));
    assert!(glob_at("[a\\]]", 0, "a", 0, CaseMode::Sensitive));
    assert!(!(glob_at("f[c-a].txt", 0, "fb.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("u[abc.txt", 0, "u[abc.txt", 0, CaseMode::Sensitive));
    assert!(!(glob_at("u[abc.txt", 0, "ua.txt", 0, CaseMode::Sensitive)));
    assert!(glob_at("u[", 0, "u[", 0, CaseMode::Sensitive));
    assert!(glob_at("u[!", 0, "u[!", 0, CaseMode::Sensitive));
    assert!(glob_at("u[]", 0, "u[]", 0, CaseMode::Sensitive));
    assert!(glob_at("a[b-", 0, "a[b-", 0, CaseMode::Sensitive));
    assert!(glob_at("a[b\\]", 0, "a[b]", 0, CaseMode::Sensitive));
    assert!(!(glob_at("a[b/c]d", 0, "a/d", 0, CaseMode::Sensitive)));
    Ok(())
}

// pkg/walk/walk_tests.blood:166
/// brace expansion handles extensions, nesting, paths, escapes and enforces the DoS cap
#[test]
fn test_walk_tests_166() -> Result<(), TestError> {
    assert!(glob_at("*.{c,h}", 0, "main.c", 0, CaseMode::Sensitive));
    assert!(glob_at("*.{c,h}", 0, "defs.h", 0, CaseMode::Sensitive));
    assert!(!(glob_at("*.{c,h}", 0, "main.rs", 0, CaseMode::Sensitive)));
    assert!(!(glob_at("*.{c,h}", 0, "src/main.c", 0, CaseMode::Sensitive)));
    assert!(glob_at("*.{c,h}", 0, "MAIN.C", 0, CaseMode::Insensitive));
    assert!(glob_at("*.{c,h}", 0, ".c", 0, CaseMode::Sensitive));
    assert!(!(glob_at("*.{c,h}", 0, "c", 0, CaseMode::Sensitive)));
    assert!(glob_at(
        "*.{tar.gz,zip}",
        0,
        "pkg.tar.gz",
        0,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "*.{tar.gz,zip}",
        0,
        "pkg.zip",
        0,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("*.{tar.gz,zip}", 0, "pkg.gz", 0, CaseMode::Sensitive)));
    let mut ts: Vec<Glob> = vec![Glob_parse("*.{ts,tsx}")];
    assert!(allowed(&(ts), "src/app.ts", EntryKind::File));
    assert!(allowed(&(ts), "src/view.tsx", EntryKind::File));
    assert!(!(allowed(&(ts), "src/app.js", EntryKind::File)));
    let mut dirs: Vec<Glob> = vec![Glob_parse("{src,inc}/*.{c,h}")];
    assert!(allowed(&(dirs), "src/a.c", EntryKind::File));
    assert!(allowed(&(dirs), "inc/b.h", EntryKind::File));
    assert!(!(allowed(&(dirs), "lib/a.c", EntryKind::File)));
    assert!(!(allowed(&(dirs), "x/src/a.c", EntryKind::File)));
    assert!(glob_at("x.{a,{b,c}}", 0, "x.a", 0, CaseMode::Sensitive));
    assert!(glob_at("x.{a,{b,c}}", 0, "x.b", 0, CaseMode::Sensitive));
    assert!(glob_at("x.{a,{b,c}}", 0, "x.c", 0, CaseMode::Sensitive));
    assert!(glob_at("x.{a}", 0, "x.a", 0, CaseMode::Sensitive));
    assert!(glob_at("x.{a,}", 0, "x.a", 0, CaseMode::Sensitive));
    assert!(!(glob_at("x.{a,}", 0, "x.", 0, CaseMode::Sensitive)));
    assert!(glob_at("x.{}", 0, "x.{}", 0, CaseMode::Sensitive));
    assert!(glob_at("x.{a,b", 0, "x.{a,b", 0, CaseMode::Sensitive));
    assert!(glob_at("a\\{b,c\\}", 0, "a{b,c}", 0, CaseMode::Sensitive));
    assert!(!(glob_at("a\\{b,c\\}", 0, "ab", 0, CaseMode::Sensitive)));
    assert!(glob_at("[{a,b}]", 0, "{", 0, CaseMode::Sensitive));
    assert!(glob_at("[{a,b}]", 0, ",", 0, CaseMode::Sensitive));
    let mut bomb: String =
        "{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}".to_owned();
    let mut expanded: Vec<String> = expand_braces(&(bomb));
    assert!(((expanded).len() <= MAX_BRACE_VARIANTS));
    assert!(!(glob_at(&(bomb), 0, "aaaaaaaaaaaa", 0, CaseMode::Sensitive)));
    let mut deep: String = "x".to_owned();
    for _i in 0..50 {
        deep = format!("{{{}}}", deep);
    }
    let mut deep_out: Vec<String> = expand_braces(&(deep));
    assert!(((deep_out).len() == 1));
    Ok(())
}

// pkg/walk/walk_tests.blood:217
/// brace expansion stays under MAX_BRACE_BYTES and each ignore file's BraceBudget
#[test]
fn test_walk_tests_217() -> Result<(), TestError> {
    let mut lit: String = "x".to_owned();
    for _i in 0..18 {
        lit = format!("{}{}", lit.to_owned(), lit.to_owned());
    }
    let mut groups: String = "{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}".to_owned();
    let mut bomb: String = format!("{}{}", groups.to_owned(), lit.to_owned());
    let mut out: Vec<String> = expand_braces(&(bomb));
    assert!((((out).len() == 1) && ((out)[0] == bomb)));
    let mut mid: String = format!("{}{}", groups.to_owned(), (lit)[0..300].to_owned());
    let mut total: usize = 0usize;
    for v in (expand_braces(&(mid))).iter().cloned() {
        total = (total + v.len());
    }
    assert!((total <= MAX_BRACE_BYTES));
    assert!(((expand_braces("{a,b}{c,d}.x")).len() == 4));
    let mut one: Ignore = Ignore_empty();
    Ignore_add(
        &mut (one),
        "",
        &(format!("{}{}", bomb.to_owned(), "\n".to_owned())),
    );
    assert!(((one.rules).len() == 1));
    let mut flat: Ignore = Ignore_empty();
    Ignore_add(
        &mut (flat),
        "",
        &(format!(
            "{}{}",
            format!("{}{}", "{a,b,c}".to_owned(), lit.to_owned()),
            "\n".to_owned()
        )),
    );
    assert!(((flat.rules).len() == 1));
    let mut text: String = "".to_owned();
    for _i in 0..257 {
        text = format!(
            "{}{}",
            text.to_owned(),
            "{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}x\n".to_owned()
        );
    }
    text = format!("{}{}", text.to_owned(), "{q,r}.log\n".to_owned());
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", &(text));
    assert!(((ig.rules).len() == (MAX_BRACE_FILE_VARIANTS + 2usize)));
    assert!((((ig.rules)[((ig.rules).len() - 1usize)]).pattern == "{q,r}.log"));
    assert!(
        ((Ignore_ignored(&(ig), "ababababx", EntryKind::File)
            && Ignore_ignored(&(ig), "bbbbbbbbx", EntryKind::File))
            && !(Ignore_ignored(&(ig), "cbbbbbbbx", EntryKind::File)))
    );
    Ignore_add(&mut (ig), "", "{m,n}.tmp\n");
    assert!(((ig.rules).len() == (MAX_BRACE_FILE_VARIANTS + 4usize)));
    assert!(
        (Ignore_ignored(&(ig), "m.tmp", EntryKind::File)
            && Ignore_ignored(&(ig), "n.tmp", EntryKind::File))
    );
    Ok(())
}

// pkg/walk/walk_tests.blood:257
/// backslash escapes, trailing spaces, tabs and CRLF follow gitignore(5)
#[test]
fn test_walk_tests_257() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(
        &mut (ig),
        "",
        "a.tmp   \r\nb.tmp\\ \nb.more\\   \nr\\\\ \nc.tmp\t\n\\#hash\n\\!bang\n!\\#keephash\n!\\!keepbang\nd\\*star\ne\\?q\nf\\[br\n\\**\n*.{foo,bar}\n   \n\\ \n",
    );
    assert!(Ignore_ignored(&(ig), "a.tmp", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a.tmp   ", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "b.tmp ", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "b.tmp", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "b.more ", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "b.more   ", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "r\\", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "r\\ ", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "c.tmp\t", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "c.tmp", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "#hash", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "!bang", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "#keephash", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "!keepbang", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "d*star", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "dxstar", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "e?q", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "exq", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "f[br", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "*anything", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/b", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "x.foo", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "x.bar", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "x.baz", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), " ", EntryKind::File));
    let mut ig2: Ignore = Ignore_empty();
    Ignore_add(&mut (ig2), "", "\\#*\n!\\#keep\n\\!*\n!\\!keep\n");
    assert!(Ignore_ignored(&(ig2), "#drop", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig2), "#keep", EntryKind::File)));
    assert!(Ignore_ignored(&(ig2), "!drop", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig2), "!keep", EntryKind::File)));
    Ok(())
}

// pkg/walk/walk_tests.blood:295
/// an ignore line that is only a bang or a slash is skipped, not read past its end
#[test]
fn test_walk_tests_295() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", "!\n/\n!/\n");
    assert!(((ig.rules).len() == 0));
    Ignore_add(&mut (ig), "", "a.tmp\n!b.tmp\n");
    assert!(((ig.rules).len() == 2));
    assert!(Ignore_ignored(&(ig), "a.tmp", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "b.tmp", EntryKind::File)));
    Ok(())
}

// pkg/walk/walk_tests.blood:305
/// ignore rules cover basenames, anchors, directories and negation
#[test]
fn test_walk_tests_305() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(
        &mut (ig),
        "",
        "*.tmp\n/root.txt\nsrc/*.x\nbuild/\n!keep.tmp\n",
    );
    assert!(Ignore_ignored(&(ig), "a/b.tmp", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/keep.tmp", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "root.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/root.txt", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "src/one.x", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/src/one.x", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "build", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig), "build", EntryKind::File)));
    Ok(())
}

// pkg/walk/walk_tests.blood:318
/// globs preserve dir_only, leading slash anchors, and last-match-wins negation
#[test]
fn test_walk_tests_318() -> Result<(), TestError> {
    let mut dir_only: Vec<Glob> = vec![Glob_parse("build/")];
    assert!(excluded(&(dir_only), "build", EntryKind::Dir));
    assert!(excluded(&(dir_only), "src/build", EntryKind::Dir));
    assert!(!(excluded(&(dir_only), "build", EntryKind::File)));
    assert!(!(excluded(&(dir_only), "build.rs", EntryKind::Dir)));
    let mut keep: Vec<Glob> = vec![Glob_parse("build/"), Glob_parse("!build")];
    assert!(!(excluded(&(keep), "build", EntryKind::Dir)));
    let mut rooted: Glob = Glob_parse("/build");
    assert!(((rooted.anchored && !(rooted.dir_only)) && (rooted.pattern == "build")));
    assert!(Glob_matches(&(rooted), "build", EntryKind::Dir));
    assert!(Glob_matches(&(rooted), "build", EntryKind::File));
    assert!(!(Glob_matches(&(rooted), "src/build", EntryKind::Dir)));
    let mut rooted_dir: Glob = Glob_parse("/build/");
    assert!(((rooted_dir.anchored && rooted_dir.dir_only) && (rooted_dir.pattern == "build")));
    assert!(Glob_matches(&(rooted_dir), "build", EntryKind::Dir));
    assert!(!(Glob_matches(&(rooted_dir), "build", EntryKind::File)));
    assert!(!(Glob_matches(&(rooted_dir), "src/build", EntryKind::Dir)));
    assert!(!(Glob_matches(&(Glob_parse("")), "", EntryKind::File)));
    assert!(!(Glob_matches(&(Glob_parse("!")), "", EntryKind::File)));
    assert!(!(Glob_matches(&(Glob_parse("/")), "", EntryKind::Dir)));
    assert!(!(Glob_matches(&(Glob_parse("!/")), "", EntryKind::Dir)));
    let mut only: Vec<Glob> = vec![Glob_parse("*.txt"), Glob_parse("!no.txt")];
    assert!(allowed(&(only), "a.txt", EntryKind::File));
    assert!(!(allowed(&(only), "a.md", EntryKind::File)));
    assert!(!(allowed(&(only), "no.txt", EntryKind::File)));
    let mut reopen: Vec<Glob> = vec![Glob_parse("!*.log"), Glob_parse("keep.log")];
    assert!(allowed(&(reopen), "keep.log", EntryKind::File));
    assert!(allowed(&(reopen), "sub/keep.log", EntryKind::File));
    assert!(!(allowed(&(reopen), "a.log", EntryKind::File)));
    assert!(!(allowed(&(reopen), "a.txt", EntryKind::File)));
    let mut reclose: Vec<Glob> = vec![Glob_parse("keep.log"), Glob_parse("!*.log")];
    assert!(!(allowed(&(reclose), "keep.log", EntryKind::File)));
    let mut neg_only: Vec<Glob> = vec![Glob_parse("!*.log")];
    assert!(allowed(&(neg_only), "a.txt", EntryKind::File));
    assert!(!(allowed(&(neg_only), "a.log", EntryKind::File)));
    Ok(())
}

// pkg/walk/walk_tests.blood:360
/// a walk applies nested, negated, .ignore and .git/info/exclude rules
#[test]
fn test_walk_tests_360() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("nested"))?;
            (fixture(&(root)))?;
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec![
                    "README.md".to_owned(),
                    "keep.log".to_owned(),
                    "src/main.rs".to_owned(),
                    "src/nested/keep.log".to_owned()
                ])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:369
/// walking a subdir inherits parent .git, .gitignore, info/exclude, .ignore and .rgignore
#[test]
fn test_walk_tests_369() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("ancestors"))?;
            let mut repo: String = std_path_join(&(root), "repo");
            let mut sub: String = std_path_join(&(repo), "sub");
            let mut deep: String = std_path_join(&(sub), "deep");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(repo), ".git/info"))))?;
            (std_sys_Fs_make_dir_all(&(deep)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("*.outer_git\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(bytes("*.outer_ig\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".rgignore")),
                &(bytes("*.outer_rg\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(repo), ".git/info/exclude")),
                &(bytes("*.excl\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(repo), ".gitignore")),
                &(bytes("*.[oa]\n/sub/only_sub.txt\n/only_root.txt\nsub/deep/x.txt\n!keep.o\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(sub), ".gitignore")),
                &(bytes("*.sub_drop\n!sub_keep.a\n")),
            ))?;
            for f in ([
                "a.outer_git".to_owned(),
                "a.outer_ig".to_owned(),
                "a.outer_rg".to_owned(),
                "a.excl".to_owned(),
                "drop.o".to_owned(),
                "keep.o".to_owned(),
                "drop.a".to_owned(),
                "sub_keep.a".to_owned(),
                "only_sub.txt".to_owned(),
                "only_root.txt".to_owned(),
                "drop.sub_drop".to_owned(),
                "ok.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(sub), &(f))), &(bytes("x"))))?;
            }
            for f in ([
                "only_sub.txt".to_owned(),
                "x.txt".to_owned(),
                "ok.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(deep), &(f))), &(bytes("x"))))?;
            }
            let mut got: Vec<String> = files(&(one_root(&(sub))));
            assert!(same(
                &(got),
                &(vec![
                    "a.outer_git".to_owned(),
                    "deep/ok.txt".to_owned(),
                    "deep/only_sub.txt".to_owned(),
                    "keep.o".to_owned(),
                    "ok.txt".to_owned(),
                    "only_root.txt".to_owned(),
                    "sub_keep.a".to_owned()
                ])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:398
/// .rgignore overrides .ignore overrides .gitignore overrides info/exclude across directories
#[test]
fn test_walk_tests_398() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("precedence"))?;
            let mut sub: String = std_path_join(&(root), "sub");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git/info"))))?;
            (std_sys_Fs_make_dir_all(&(sub)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/info/exclude")),
                &(bytes("*.c\n!x.d\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("!x.c\n*.d\n*.p\n*.q\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(bytes("!*.p\n!*.q\n*.a\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".rgignore")),
                &(bytes("*.p\n*.b\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(sub), ".gitignore")), &(bytes("!x.a\n"))))?;
            (std_sys_Fs_write(&(std_path_join(&(sub), ".ignore")), &(bytes("!x.b\n"))))?;
            for f in ([
                "x.a".to_owned(),
                "x.b".to_owned(),
                "x.c".to_owned(),
                "x.d".to_owned(),
                "x.p".to_owned(),
                "x.q".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(sub), &(f))), &(bytes("x"))))?;
            }
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec!["sub/x.c".to_owned(), "sub/x.q".to_owned()])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:420
/// .git worktree pointer files (gitdir + commondir) and nested submodules isolate properly
#[test]
fn test_walk_tests_420() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("worktree"))?;
            let mut main_git: String = std_path_join(&(root), "main/.git");
            let mut wt_git: String = std_path_join(&(main_git), "worktrees/wt1");
            let mut wt_dir: String = std_path_join(&(root), "wt1");
            let mut wt_sub: String = std_path_join(&(wt_dir), "sub");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(main_git), "info"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(wt_git), "info"))))?;
            (std_sys_Fs_make_dir_all(&(wt_sub)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(main_git), "info/exclude")),
                &(bytes("*.commexcl\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(wt_git), "info/exclude")),
                &(bytes("*.wtexcl\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(wt_git), "commondir")),
                &(bytes("../..\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(wt_dir), ".git")),
                &(bytes(&(format!("gitdir: {}\n", wt_git)))),
            ))?;
            for f in ([
                "a.commexcl".to_owned(),
                "b.wtexcl".to_owned(),
                "ok.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(wt_sub), &(f))), &(bytes("x"))))?;
            }
            let mut w1: Walk = Walk_new(&(one_root(&(wt_dir))));
            let mut g1: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w1)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (g1).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            (g1).sort_by(|a, b| (a).cmp(b));
            assert!(same(
                &(g1),
                &(vec!["sub/b.wtexcl".to_owned(), "sub/ok.txt".to_owned()])
            ));
            assert!(matches!(w1.bad, None));
            assert!(same(
                &(files(&(one_root(&(wt_sub))))),
                &(vec!["b.wtexcl".to_owned(), "ok.txt".to_owned()])
            ));
            let mut submod_git: String = std_path_join(&(root), "outer/.git/modules/mod1");
            let mut outer: String = std_path_join(&(root), "outer");
            let mut mod1: String = std_path_join(&(outer), "mod1");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(submod_git), "info"))))?;
            (std_sys_Fs_make_dir_all(&(mod1)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(outer), ".gitignore")),
                &(bytes("*.outer\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(outer), ".ignore")),
                &(bytes("*.outer_ig\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(mod1), ".git")),
                &(bytes("gitdir: ../.git/modules/mod1\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(submod_git), "info/exclude")),
                &(bytes("*.subexcl\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(mod1), ".gitignore")),
                &(bytes("*.subgit\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(outer), "top.outer")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(outer), "z_after.outer")), &(bytes("x"))))?;
            for f in ([
                "in.outer".to_owned(),
                "in.outer_ig".to_owned(),
                "in.subexcl".to_owned(),
                "in.subgit".to_owned(),
                "ok.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(mod1), &(f))), &(bytes("x"))))?;
            }
            assert!(same(
                &(files(&(one_root(&(outer))))),
                &(vec!["mod1/in.outer".to_owned(), "mod1/ok.txt".to_owned()])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:473
/// resolve_global_ignore and global gitignore apply inside repos with gitconfig, XDG and HOME precedence
#[test]
fn test_walk_tests_473() -> Result<(), TestError> {
    let mut cfg: String = "# top comment\n[user]\n\texcludesFile = /wrong\n[core \"sub\"]\n\texcludesFile = /also_wrong\n[CORE]\n\tEXCLUDESFILE = ~/.first\n\texcludesFile = \"~/my dir/gi;1\" # inline comment\n".to_owned();
    assert!(
        (if let Some(p) = (parse_gitconfig_excludes(&(cfg), "/home/user"))
            && (p == "/home/user/my dir/gi;1")
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        parse_gitconfig_excludes("[core]\n\texcludesfile = ~other/gi\n", "/home/user"),
        None
    ));
    assert!(matches!(
        parse_gitconfig_excludes("[core]\n\texcludesfile = ~/gi\n", ""),
        None
    ));
    assert!(matches!(
        parse_gitconfig_excludes(
            "[core]\n\texcludesfile = /a\n\texcludesfile = \n",
            "/home/user"
        ),
        None
    ));
    assert!(
        (if let Some(p2) =
            (parse_gitconfig_excludes("[core] excludesfile = /abs/ignore ; note\r\n", "/home/user"))
            && (p2 == "/abs/ignore")
        {
            true
        } else {
            false
        })
    );
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("globalig"))?;
            let mut home: String = std_path_join(&(root), "home");
            let mut xdg: String = std_path_join(&(root), "xdg");
            let mut repo: String = std_path_join(&(root), "repo");
            let mut plain: String = std_path_join(&(root), "plain");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(home), ".config/git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(xdg), "git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(repo), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(plain)))?;
            assert!(matches!(resolve_global_ignore("", ""), None));
            let mut want_home: String = std_path_join(&(home), ".config/git/ignore");
            assert!(
                (if let Some(rh) = (resolve_global_ignore(&(home), ""))
                    && (rh == want_home)
                {
                    true
                } else {
                    false
                })
            );
            let mut want_xdg: String = std_path_join(&(xdg), "git/ignore");
            assert!(
                (if let Some(rx) = (resolve_global_ignore(&(home), &(xdg)))
                    && (rx == want_xdg)
                {
                    true
                } else {
                    false
                })
            );
            let mut custom_gi: String = std_path_join(&(home), ".my_global_ignore");
            (std_sys_Fs_write(
                &(std_path_join(&(home), ".gitconfig")),
                &(bytes("[core]\n\texcludesFile = ~/.my_global_ignore\n")),
            ))?;
            assert!(
                (if let Some(rc) = (resolve_global_ignore(&(home), &(xdg)))
                    && (rc == custom_gi)
                {
                    true
                } else {
                    false
                })
            );
            let mut gi_bytes: Vec<u8> = ("*.swp\n").as_bytes().to_vec();
            (gi_bytes).push(0xffu8);
            (gi_bytes).push(10u8);
            for b in (("!keep.swp\n*.bak\n").as_bytes().to_vec()).iter().cloned() {
                (gi_bytes).push(b);
            }
            (std_sys_Fs_write(&(custom_gi), &(gi_bytes)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(repo), ".gitignore")),
                &(bytes("!local.swp\n")),
            ))?;
            for f in ([
                "drop.swp".to_owned(),
                "drop.bak".to_owned(),
                "keep.swp".to_owned(),
                "local.swp".to_owned(),
                "ok.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(repo), &(f))), &(bytes("x"))))?;
                (std_sys_Fs_write(&(std_path_join(&(plain), &(f))), &(bytes("x"))))?;
            }
            assert!(same(
                &(files(&(Options_new(&(vec![(repo).to_owned()]))))),
                &(vec![
                    "drop.bak".to_owned(),
                    "drop.swp".to_owned(),
                    "keep.swp".to_owned(),
                    "local.swp".to_owned(),
                    "ok.txt".to_owned()
                ])
            ));
            let mut in_repo: Options = Options_new(&(vec![(repo).to_owned()]));
            in_repo.global_ignore = resolve_global_ignore(&(home), &(xdg));
            assert!(same(
                &(files(&(in_repo))),
                &(vec![
                    "keep.swp".to_owned(),
                    "local.swp".to_owned(),
                    "ok.txt".to_owned()
                ])
            ));
            let mut out_repo: Options = Options_new(&(vec![plain.to_owned()]));
            out_repo.global_ignore = resolve_global_ignore(&(home), &(xdg));
            assert!(same(
                &(files(&(out_repo))),
                &(vec![
                    "drop.bak".to_owned(),
                    "drop.swp".to_owned(),
                    "keep.swp".to_owned(),
                    "local.swp".to_owned(),
                    "ok.txt".to_owned()
                ])
            ));
            let mut missing: Options = Options_new(&(vec![repo.to_owned()]));
            missing.global_ignore = Some(std_path_join(&(root), "does_not_exist"));
            let mut wm: Walk = Walk_new(&(missing));
            {
                loop {
                    if let None = (Walk_next(&mut (wm))) {
                        break;
                    };
                }
            };
            assert!(matches!(wm.bad, None));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:538
/// hidden entries, .git and ignore files are the caller's choice
#[test]
fn test_walk_tests_538() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("hidden"))?;
            (fixture(&(root)))?;
            let mut plain: Options = one_root(&(root));
            plain.hidden = true;
            plain.no_ignore = true;
            plain.enter_git = true;
            let mut all: Vec<String> = files(&(plain));
            assert!(((all).len() == 15));
            assert!((all).contains(&(".git/info/exclude".to_owned())));
            assert!((all).contains(&(".hid/h.txt".to_owned())));
            assert!((all).contains(&("build/x.rs".to_owned())));
            assert!((all).contains(&("a.log".to_owned())));
            let mut kept: Options = one_root(&(root));
            kept.hidden = true;
            let mut shown: Vec<String> = files(&(kept));
            assert!(((shown).len() == 8));
            assert!((shown).contains(&(".gitignore".to_owned())));
            assert!(!((shown).contains(&(".git/info/exclude".to_owned()))));
            assert!((shown).contains(&(".hid/h.txt".to_owned())));
            assert!(!((shown).contains(&("a.log".to_owned()))));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:564
/// non-UTF-8 ignore bytes record w.bad when report_non_utf8 is set and a directory named .gitignore is walked quietly
#[test]
fn test_walk_tests_564() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("badignore"))?;
            let mut gi: String = std_path_join(&(root), ".gitignore");
            (std_sys_Fs_make_dir_all(&(gi)))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "kept.txt")), &(bytes("x"))))?;
            let mut opts: Options = one_root(&(root));
            opts.gitignore = GitIgnorePolicy::ForceRepo;
            let mut w: Walk = Walk_new(&(opts));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!(same(&(got), &(vec!["kept.txt".to_owned()])));
            assert!(
                (if let None = (w.bad.clone())
                    && ((w.errors).len() == 0usize)
                {
                    true
                } else {
                    false
                })
            );
            (std_sys_Fs_remove_tree(&(root)))?;
            let mut bad_utf8: String = (fresh("badutf8"))?;
            let mut ig: String = std_path_join(&(bad_utf8), ".ignore");
            let mut raw: Vec<u8> = ("*.before\n").as_bytes().to_vec();
            (raw).push(0xffu8);
            (raw).push(0xfeu8);
            (raw).push(10u8);
            for b in (("*.after\n").as_bytes().to_vec()).iter().cloned() {
                (raw).push(b);
            }
            (std_sys_Fs_write(&(ig), &(raw)))?;
            (std_sys_Fs_write(&(std_path_join(&(bad_utf8), "x.before")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(bad_utf8), "x.after")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(bad_utf8), "ok.txt")), &(bytes("x"))))?;
            let mut w2_quiet: Walk = Walk_new(&(one_root(&(bad_utf8))));
            let mut got2_quiet: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w2_quiet)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got2_quiet).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!(same(&(got2_quiet), &(vec!["ok.txt".to_owned()])));
            assert!(
                (if let None = (w2_quiet.bad.clone())
                    && ((w2_quiet.errors).len() == 0usize)
                {
                    true
                } else {
                    false
                })
            );
            let mut opts2: Options = one_root(&(bad_utf8));
            opts2.ignore.report_non_utf8 = true;
            let mut w2: Walk = Walk_new(&(opts2));
            let mut got2: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w2)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got2).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!(same(&(got2), &(vec!["ok.txt".to_owned()])));
            assert!(
                (if let Some(p) = (w2.bad.clone())
                    && (p == ig)
                {
                    true
                } else {
                    false
                })
            );
            (std_sys_Fs_remove_tree(&(bad_utf8)))?;
            let mut clean: String = (fresh("cleanrepo"))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(clean), ".git"))))?;
            (std_sys_Fs_write(&(std_path_join(&(clean), "ok.txt")), &(bytes("x"))))?;
            let mut w3: Walk = Walk_new(&(one_root(&(clean))));
            {
                loop {
                    if let None = (Walk_next(&mut (w3))) {
                        break;
                    };
                }
            };
            assert!(matches!(w3.bad, None));
            (std_sys_Fs_remove_tree(&(clean)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:635
/// an explicit file root is one entry at depth zero
#[test]
fn test_walk_tests_635() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("fileroot"))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "one.txt")), &(bytes("x"))))?;
            let mut w: Walk = Walk_new(&(one_root(&(std_path_join(&(root), "one.txt")))));
            let mut first: Option<Entry> = Walk_next(&mut (w));
            assert!(
                matches!(first,Some(Entry{depth: 0,name:ref field,kind: std_sys_FileKind::File,..}) if field=="one.txt")
            );
            assert!(matches!(Walk_next(&mut (w)), None));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:647
/// trees deeper than 64 walk cleanly, and MAX_DEPTH is far past any real tree
#[test]
fn test_walk_tests_647() -> Result<(), TestError> {
    assert!((MAX_DEPTH == 4096usize));
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root70: String = (fresh_abs("deep70"))?;
            let mut d70: String = root70.to_owned();
            for i in 0..70usize {
                d70 = format!("{}/d", d70);
                (std_sys_Fs_create_dir(d70.to_owned()))?;
                (std_sys_Fs_write(&(format!("{}/f{}.txt", d70, i)), &(bytes("x"))))?;
            }
            let mut w70: Walk = Walk_new(&(one_root(&(root70))));
            let mut count70: usize = 0usize;
            {
                loop {
                    match Walk_next(&mut (w70)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                count70 = (count70 + 1usize);
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!((count70 == 70usize));
            assert!(matches!(w70.bad, None));
            (std_sys_Fs_remove_tree(&(root70)))?;
            let mut root: String = (fresh_abs("deep"))?;
            let mut dir: String = root.to_owned();
            for _ in 0..300usize {
                dir = format!("{}/d", dir);
                (std_sys_Fs_create_dir(dir.to_owned()))?;
                (std_sys_Fs_write(&(format!("{}/f", dir)), &(bytes("x"))))?;
            }
            let mut wmax: Walk = Walk_new(&(one_root(&(root))));
            let mut count: usize = 0usize;
            {
                loop {
                    match Walk_next(&mut (wmax)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                count = (count + 1usize);
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!((count == 300usize));
            assert!(matches!(wmax.bad, None));
            let mut bounded: Options = one_root(&(root));
            bounded.max_depth = 3usize;
            let mut wb: Walk = Walk_new(&(bounded));
            {
                loop {
                    if let None = (Walk_next(&mut (wb))) {
                        break;
                    };
                }
            };
            assert!(matches!(wb.bad, None));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:699
/// opts.sorted = false skips per-dir sorting while yielding the exact same files
#[test]
fn test_walk_tests_699() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("unsorted"))?;
            (fixture(&(root)))?;
            let mut u: Options = one_root(&(root));
            u.sorted = false;
            assert!(same(
                &(files(&(u))),
                &(vec![
                    "README.md".to_owned(),
                    "keep.log".to_owned(),
                    "src/main.rs".to_owned(),
                    "src/nested/keep.log".to_owned()
                ])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:710
/// excludes honor trailing-slash dir_only and leading-slash root anchors
#[test]
fn test_walk_tests_710() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("exclude"))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "keep"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "drop"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "nested/drop"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "keep/a.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "keep/drop")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "drop/b.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "nested/drop/c.txt")),
                &(bytes("x")),
            ))?;
            let mut shut: Options = one_root(&(root));
            (shut.excludes).push(Glob_parse("drop/"));
            assert!(same(
                &(files(&(shut))),
                &(vec!["keep/a.txt".to_owned(), "keep/drop".to_owned()])
            ));
            let mut anchored: Options = one_root(&(root));
            (anchored.excludes).push(Glob_parse("/drop"));
            assert!(same(
                &(files(&(anchored))),
                &(vec![
                    "keep/a.txt".to_owned(),
                    "keep/drop".to_owned(),
                    "nested/drop/c.txt".to_owned()
                ])
            ));
            let mut reopened: Options = one_root(&(root));
            (reopened.excludes).push(Glob_parse("drop/"));
            (reopened.excludes).push(Glob_parse("!drop"));
            assert!(same(
                &(files(&(reopened))),
                &(vec![
                    "drop/b.txt".to_owned(),
                    "keep/a.txt".to_owned(),
                    "keep/drop".to_owned(),
                    "nested/drop/c.txt".to_owned()
                ])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:734
/// a repository's .gitignore waits when the caller says it is not one
#[test]
fn test_walk_tests_734() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("repo"))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".gitignore")), &(bytes("*.log\n"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "a.log")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "keep.txt")), &(bytes("x"))))?;
            let mut outside: Options = one_root(&(root));
            outside.gitignore = GitIgnorePolicy::Never;
            assert!(same(
                &(files(&(outside))),
                &(vec!["a.log".to_owned(), "keep.txt".to_owned()])
            ));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            let mut inside: Options = one_root(&(root));
            inside.gitignore = GitIgnorePolicy::RepoOnly;
            assert!(same(&(files(&(inside))), &(vec!["keep.txt".to_owned()])));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:751
/// yielding a directory defers listing its children until the next pull
#[test]
fn test_walk_tests_751() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("lazy"))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            let mut bad_ig: Vec<u8> = bytes("*.skip\n");
            (bad_ig).push(0xffu8);
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/.ignore")), &(bad_ig)))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/a.txt")), &(bytes("x"))))?;
            let mut opts: Options = one_root(&(root));
            opts.gitignore = GitIgnorePolicy::Always;
            opts.ignore.report_non_utf8 = true;
            let mut w: Walk = Walk_new(&(opts));
            let mut first: Option<Entry> = Walk_next(&mut (w));
            assert!(
                matches!(first,Some(Entry{name:ref field,kind: std_sys_FileKind::Dir,..}) if field=="sub")
            );
            assert!(matches!(w.bad, None));
            let mut second: Option<Entry> = Walk_next(&mut (w));
            assert!(matches!(second,Some(Entry{rel:ref field,..}) if field=="sub/a.txt"));
            assert!(matches!(w.bad, Some(_)));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:776
/// nested .git inside a non-repo root enables .gitignore only for that subtree and handles bad .git files
#[test]
fn test_walk_tests_776() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("nested_nonrepo"))?;
            let mut proj: String = std_path_join(&(root), "proj");
            let mut sib: String = std_path_join(&(root), "sib");
            let mut badg: String = std_path_join(&(root), "badg");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(proj), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(sib)))?;
            (std_sys_Fs_make_dir_all(&(badg)))?;
            (std_sys_Fs_write(&(std_path_join(&(proj), ".gitignore")), &(bytes("*.tmp\n"))))?;
            (std_sys_Fs_write(&(std_path_join(&(sib), ".gitignore")), &(bytes("*.tmp\n"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(badg), ".git")),
                &(bytes("not a gitdir pointer\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(badg), ".gitignore")), &(bytes("*.tmp\n"))))?;
            for d in ([proj.to_owned(), sib.to_owned(), badg.to_owned()])
                .iter()
                .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(d), "drop.tmp")), &(bytes("x"))))?;
                (std_sys_Fs_write(&(std_path_join(&(d), "keep.txt")), &(bytes("x"))))?;
            }
            let mut w: Walk = Walk_new(&(one_root(&(root))));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            (got).sort_by(|a, b| (a).cmp(b));
            assert!(same(
                &(got),
                &(vec![
                    "badg/keep.txt".to_owned(),
                    "proj/keep.txt".to_owned(),
                    "sib/drop.tmp".to_owned(),
                    "sib/keep.txt".to_owned()
                ])
            ));
            assert!(matches!(w.bad, None));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:808
/// multi-root walk rewinds repo status and ancestor ignore rules between roots
#[test]
fn test_walk_tests_808() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("multiroot"))?;
            let mut repo_sub: String = std_path_join(&(root), "repo/sub");
            let mut plain: String = std_path_join(&(root), "plain");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "repo/.git"))))?;
            (std_sys_Fs_make_dir_all(&(repo_sub)))?;
            (std_sys_Fs_make_dir_all(&(plain)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "repo/.gitignore")),
                &(bytes("*.log\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(plain), ".gitignore")),
                &(bytes("*.log\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(repo_sub), "a.log")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(repo_sub), "ok.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(plain), "b.log")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(plain), "ok2.txt")), &(bytes("x"))))?;
            assert!(same(
                &(files(&(Options_new(&(vec![repo_sub.to_owned(), plain.to_owned()]))))),
                &(vec![
                    "b.log".to_owned(),
                    "ok.txt".to_owned(),
                    "ok2.txt".to_owned()
                ])
            ));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:830
pub fn ref_base_sub(mut base: &[u8], mut rel: &[u8], mut fold: bool) -> usize {
    let mut blen: usize = base.len();
    if (blen == 0usize) {
        return 0usize;
    };
    if (rel.len() > blen) && ((rel)[blen] == 47u8) {
        let mut i: usize = 0usize;
        while (i < blen) {
            let mut ca: u8 = (base)[i];
            let mut cb: u8 = (rel)[i];
            let mut eq: bool = if fold {
                (std_text_ascii_lower(ca) == std_text_ascii_lower(cb))
            } else {
                (ca == cb)
            };
            if !(eq) {
                return (rel.len() + 1usize);
            };
            i = (i + 1usize);
        }
        return (blen + 1usize);
    };
    (rel.len() + 1usize)
}

// pkg/walk/walk_tests.blood:848
pub fn verdict_linear(mut ig: &Ignore, mut rel: &str, mut is_dir: bool) -> Option<bool> {
    let mut best_tier: u8 = 0u8;
    let mut matched: bool = false;
    let mut state: bool = false;
    for i in 0..((*ig).rules).len() {
        let mut r: Rule = ((*ig).rules)[i].clone();
        if matched && (r.tier < best_tier) {
            continue;
        };
        if (((((*ig).meta)[i]).score & SCORE_SEQ_MASK) <= (*ig).git_floor)
            && ((r.tier == 1u8) || (r.tier == 2u8))
        {
            continue;
        };
        if r.dir_only && !(is_dir) {
            continue;
        };
        let mut base: &[u8] = (((*ig).bases)[r.base]).as_slice();
        let mut fold: bool = Ignore_is_fold(&(*ig));
        let mut case_mode: CaseMode = if fold {
            CaseMode::Insensitive
        } else {
            CaseMode::Sensitive
        };
        let mut hit: bool = if ((*ig).is_ancestor)[r.base] {
            if r.anchored {
                match_ancestor_anchored((r.pattern).as_bytes(), base, (rel).as_bytes(), case_mode)
            } else {
                glob_at_plain(
                    (r.pattern).as_bytes(),
                    0,
                    (rel).as_bytes(),
                    leaf_start(rel, 0),
                    case_mode,
                )
            }
        } else {
            let mut sub: usize = ref_base_sub(base, (rel).as_bytes(), fold);
            if (sub > (*rel).len()) {
                continue;
            };
            let mut start: usize = if r.anchored {
                sub
            } else {
                leaf_start(rel, sub)
            };
            glob_at_plain(
                (r.pattern).as_bytes(),
                0,
                (rel).as_bytes(),
                start,
                case_mode,
            )
        };
        if hit {
            best_tier = r.tier;
            matched = true;
            state = !(r.negated);
        };
    }
    if matched { Some(state) } else { None }
}

// pkg/walk/walk_tests.blood:881
pub fn same_verdict(mut a: Option<bool>, mut b: Option<bool>) -> bool {
    match a {
        None => {
            matches!(b, None)
        }
        Some(av) => {
            (if let Some(bv) = (b)
                && (av == bv)
            {
                true
            } else {
                false
            })
        }
    }
}

// pkg/walk/walk_tests.blood:888
pub fn check_parity(mut ig: &Ignore, mut paths: &[String]) -> usize {
    let mut checks: usize = 0usize;
    for i in 0..paths.len() {
        let mut p: String = (paths)[i].clone();
        assert!(same_verdict(
            Ignore_verdict(&(*ig), &(p), EntryKind::File),
            verdict_linear(&(*ig), &(p), false)
        ));
        assert!(same_verdict(
            Ignore_verdict(&(*ig), &(p), EntryKind::Dir),
            verdict_linear(&(*ig), &(p), true)
        ));
        checks = (checks + 2usize);
    }
    checks
}

// pkg/walk/walk_tests.blood:899
/// bucketed Ignore.verdict has 100% differential parity with linear scan across 500+ cases and rewinds
#[test]
fn test_walk_tests_899() -> Result<(), TestError> {
    let mut paths: Vec<String> = vec![
        "".to_owned(),
        "a/".to_owned(),
        "src/".to_owned(),
        "/root_only".to_owned(),
        "main.rs".to_owned(),
        "lib.rs".to_owned(),
        "foo.rs".to_owned(),
        ".rs".to_owned(),
        "rs".to_owned(),
        "foo.".to_owned(),
        "foo..rs".to_owned(),
        "a.o".to_owned(),
        "keep.o".to_owned(),
        "anc_keep.o".to_owned(),
        "excl_keep.o".to_owned(),
        "a.a".to_owned(),
        "a.c".to_owned(),
        "a.h".to_owned(),
        "x.log".to_owned(),
        "keep.log".to_owned(),
        "x.tmp".to_owned(),
        "x.swp".to_owned(),
        "global_keep.swp".to_owned(),
        "x.bak".to_owned(),
        "target".to_owned(),
        "node_modules".to_owned(),
        ".DS_Store".to_owned(),
        "root_only".to_owned(),
        "root_dir".to_owned(),
        "a.top".to_owned(),
        "sub/a.top".to_owned(),
        "sub/root_only".to_owned(),
        "sub/root_dir".to_owned(),
        "sub/target".to_owned(),
        "app.tar.gz".to_owned(),
        "special.tar.gz".to_owned(),
        "plain.gz".to_owned(),
        "keep.d".to_owned(),
        "drop.d".to_owned(),
        "alpha".to_owned(),
        "beta".to_owned(),
        "gamma".to_owned(),
        "mod.pyc".to_owned(),
        "na.pat".to_owned(),
        "n5.pat".to_owned(),
        "#hash".to_owned(),
        "!bang".to_owned(),
        "d*star".to_owned(),
        "sp ".to_owned(),
        "f.tmp".to_owned(),
        "café.txt".to_owned(),
        "deep.hit".to_owned(),
        "x/y/deep.hit".to_owned(),
        "a/b".to_owned(),
        "a/x/y/b".to_owned(),
        "only_sub.txt".to_owned(),
        "anc_root_only".to_owned(),
        "anc_exact".to_owned(),
        "anc_dir".to_owned(),
        "anc_star.log".to_owned(),
        "sub/anc_star.log".to_owned(),
        "ign_exact".to_owned(),
        "x.ign_keep".to_owned(),
        "rg_force.ign_keep".to_owned(),
        "x.rg".to_owned(),
        "x.dup".to_owned(),
        "x.excl".to_owned(),
        "src/main.rs".to_owned(),
        "src/lib.rs".to_owned(),
        "src/other.rs".to_owned(),
        "src/local_only".to_owned(),
        "src/a.loc".to_owned(),
        "src/deep/local_only".to_owned(),
        "src/deep/a.loc".to_owned(),
        "src/sub_target".to_owned(),
        "src/one.x".to_owned(),
        "src/x.log".to_owned(),
        "src/src_ign.rs".to_owned(),
        "src/a.o".to_owned(),
        "src/.rs".to_owned(),
        "src2/main.rs".to_owned(),
        "src/inner/main.rs".to_owned(),
        "src/inner/lib.rs".to_owned(),
        "src/inner/z.inner".to_owned(),
        "src/inner/a.rs".to_owned(),
        "src/submod/a.rs".to_owned(),
        "src/submod/a.o".to_owned(),
        "src/submod/a.swp".to_owned(),
        "src/submod/x.rg".to_owned(),
        "src/submod/drop.submod".to_owned(),
        "src/submod/keep.submod".to_owned(),
        "src/submod/ign_exact".to_owned(),
        "a.d/plain".to_owned(),
        "foo]bar".to_owned(),
        "x.{}".to_owned(),
        "x.{a,b".to_owned(),
    ];
    let mut ig: Ignore = Ignore_empty();
    let mut total: usize = check_parity(&(ig), &((paths).as_slice()));
    Ignore_add_tiered(
        &mut (ig),
        "sub",
        BaseKind::Ancestor,
        "*.o\n!anc_keep.o\nanc_exact\n/anc_root_only\n/*.o\nsub/only_sub.txt\n**/anc_star.log\nanc_dir/\n",
        Tier::Gitignore,
    );
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "*.swp\n.DS_Store\n*.bak\n!global_keep.swp\n",
        Tier::Global,
    );
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "*.excl\n*.o\n!excl_keep.o\ntarget/\n",
        Tier::Exclude,
    );
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "*.rs\n*.o\n*.log\n*.tmp\ntarget/\nnode_modules/\n.DS_Store\n/root_only\n/root_dir/\n/*.top\n!main.rs\n!keep.log\n!keep.o\n*.tar.gz\n*.gz\n!special.tar.gz\n*.{c,h}\n{alpha,beta}\n*.[oa]\n*.py[cod]\n[!0-9].pat\n\\#hash\n\\!bang\nd\\*star\nsp\\ \n*.t\\mp\n**/deep.hit\na/**/b\nsrc/*.x\ncafé.txt\n*.d/\n!keep.d/\n*.dup\n*.dup\n!*.dup\n*.dup\nfoo]bar\nx.{}\nx.{a,b\n",
        Tier::Gitignore,
    );
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "!*.ign_keep\n*.o\nign_exact\n!target/\n",
        Tier::Ignore,
    );
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "rg_force.ign_keep\n!ign_exact\n*.rg\n",
        Tier::Rgignore,
    );
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    let mut m_root: (usize, usize) = Ignore_mark(&(ig));
    Ignore_add_tiered(
        &mut (ig),
        "src",
        BaseKind::UnderRoot,
        "*.rs\n!lib.rs\nmain.rs\n/local_only\n/*.loc\nsub_target/\n!*.log\n*.o\n",
        Tier::Gitignore,
    );
    Ignore_add_tiered(
        &mut (ig),
        "src",
        BaseKind::UnderRoot,
        "!src_ign.rs\n",
        Tier::Ignore,
    );
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    let mut m_src: (usize, usize) = Ignore_mark(&(ig));
    Ignore_add_tiered(
        &mut (ig),
        "src/inner",
        BaseKind::UnderRoot,
        "*.inner\n!main.rs\n*.rs\nlib.rs\n!*.dup\n",
        Tier::Gitignore,
    );
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    Ignore_rewind(&mut (ig), m_src);
    assert!(!((ig.ext).contains_key(&"inner".to_owned())));
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    let mut prev_floor: usize = Ignore_enter_repo(&mut (ig));
    Ignore_add_tiered(
        &mut (ig),
        "src/submod",
        BaseKind::UnderRoot,
        "*.submod\n!keep.submod\n",
        Tier::Gitignore,
    );
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    Ignore_rewind(&mut (ig), m_src);
    assert!(
        (!((ig.ext).contains_key(&"submod".to_owned()))
            && !((ig.exact).contains_key(&"keep.submod".to_owned())))
    );
    Ignore_restore_repo(&mut (ig), prev_floor);
    Ignore_rewind(&mut (ig), m_root);
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "!*.rs\n!*.o\nkeep.log\n!target/\n",
        Tier::Rgignore,
    );
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    Ignore_rewind(&mut (ig), (0usize, 0usize));
    assert!(
        (((((ig.rules).len() == 0) && ((ig.exact).len() == 0)) && ((ig.ext).len() == 0))
            && ((ig.general).len() == 0))
    );
    total = (total + check_parity(&(ig), &((paths).as_slice())));
    assert!((total > 1000usize));
    Ok(())
}

// pkg/walk/walk_tests.blood:969
/// non-UTF-8 byte in .gitignore/.ignore/.rgignore/gitconfig skips only the bad line
#[test]
fn test_walk_tests_969() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("latin1_ignore"))?;
            let mut repo: String = std_path_join(&(root), "repo");
            let mut home: String = std_path_join(&(root), "home");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(repo), ".git/info"))))?;
            (std_sys_Fs_make_dir_all(&(home)))?;
            let mut gi: Vec<u8> = ("caf").as_bytes().to_vec();
            (gi).push(0xe9u8);
            for b in ((".txt\n*.tmp").as_bytes().to_vec()).iter().cloned() {
                (gi).push(b);
            }
            (std_sys_Fs_write(&(std_path_join(&(repo), ".gitignore")), &(gi)))?;
            let mut ig_b: Vec<u8> = ("*.log\r\nbad").as_bytes().to_vec();
            (ig_b).push(0xe9u8);
            for b in (("\r\n!keep.log\r\n").as_bytes().to_vec()).iter().cloned() {
                (ig_b).push(b);
            }
            (std_sys_Fs_write(&(std_path_join(&(repo), ".ignore")), &(ig_b)))?;
            let mut rg_b: Vec<u8> = ("*.rg\nbad").as_bytes().to_vec();
            (rg_b).push(0xe9u8);
            (std_sys_Fs_write(&(std_path_join(&(repo), ".rgignore")), &(rg_b)))?;
            let mut custom_gi: String = std_path_join(&(home), ".gignore");
            (std_sys_Fs_write(&(custom_gi), &(bytes("*.glob\n"))))?;
            let mut cfg_b: Vec<u8> = ("[user]\n\tname = Ren").as_bytes().to_vec();
            (cfg_b).push(0xe9u8);
            for b in (("\n[core]\n\texcludesFile = ~/.gignore\n")
                .as_bytes()
                .to_vec())
            .iter()
            .cloned()
            {
                (cfg_b).push(b);
            }
            (std_sys_Fs_write(&(std_path_join(&(home), ".gitconfig")), &(cfg_b)))?;
            assert!(
                (if let Some(gpath) = (resolve_global_ignore(&(home), ""))
                    && (gpath == custom_gi)
                {
                    true
                } else {
                    false
                })
            );
            for f in ([
                "drop.tmp".to_owned(),
                "drop.log".to_owned(),
                "keep.log".to_owned(),
                "drop.rg".to_owned(),
                "drop.glob".to_owned(),
                "ok.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(repo), &(f))), &(bytes("x"))))?;
            }
            let mut opts: Options = one_root(&(repo));
            opts.global_ignore = resolve_global_ignore(&(home), "");
            opts.ignore.report_non_utf8 = true;
            let mut w: Walk = Walk_new(&(opts));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            (got).sort_by(|a, b| (a).cmp(b));
            assert!(same(
                &(got),
                &(vec!["keep.log".to_owned(), "ok.txt".to_owned()])
            ));
            assert!(((w.errors).len() == 3usize));
            assert!(((Walk_all_errors(&(w))).len() == 3usize));
            assert!(
                (if let Some(first) = (w.bad.clone())
                    && (first == (w.errors)[0])
                {
                    true
                } else {
                    false
                })
            );
            assert!(((w.errors)[0] == std_path_join(&(repo), ".gitignore")));
            assert!(((w.errors)[1] == std_path_join(&(repo), ".ignore")));
            assert!(((w.errors)[2] == std_path_join(&(repo), ".rgignore")));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1030
/// Walk.errors and Walk.all_errors preserve every unreadable path in encounter order while keeping Walk.bad as first
#[test]
fn test_walk_tests_1030() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("multi_errors"))?;
            let mut miss1: String = std_path_join(&(root), "missing_one");
            let mut good: String = std_path_join(&(root), "good");
            let mut miss2: String = std_path_join(&(root), "missing_two");
            let mut sub_a: String = std_path_join(&(good), "a");
            let mut sub_b: String = std_path_join(&(good), "b");
            (std_sys_Fs_make_dir_all(&((sub_a).to_owned())))?;
            (std_sys_Fs_make_dir_all(&((sub_b).to_owned())))?;
            let mut bad_gi: Vec<u8> = bytes("*.skip\n");
            (bad_gi).push(0xffu8);
            let mut bad_ig: Vec<u8> = bytes("*.skip\n");
            (bad_ig).push(0xfeu8);
            (std_sys_Fs_write(&(std_path_join(&(sub_a), ".gitignore")), &(bad_gi)))?;
            (std_sys_Fs_write(&(std_path_join(&(sub_b), ".ignore")), &(bad_ig)))?;
            (std_sys_Fs_write(&(std_path_join(&(sub_a), "ok_a.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(sub_b), "ok_b.txt")), &(bytes("x"))))?;
            let mut opts: Options =
                Options_new(&(vec![(miss1).to_owned(), (good).to_owned(), (miss2).to_owned()]));
            opts.gitignore = GitIgnorePolicy::Always;
            opts.ignore.report_non_utf8 = true;
            let mut w: Walk = Walk_new(&(opts));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            (got).sort_by(|a, b| (a).cmp(b));
            assert!(same(
                &(got),
                &(vec!["a/ok_a.txt".to_owned(), "b/ok_b.txt".to_owned()])
            ));
            assert!(
                (if let Some(first) = (w.bad.clone())
                    && (first == miss1)
                {
                    true
                } else {
                    false
                })
            );
            let mut errs: &[String] = Walk_all_errors(&(w));
            assert!((errs.len() == 4usize));
            assert!(((errs)[0] == miss1));
            assert!(((errs)[1] == std_path_join(&(sub_a), ".gitignore")));
            assert!(((errs)[2] == std_path_join(&(sub_b), ".ignore")));
            assert!(((errs)[3] == miss2));
            assert!(((w.errors).len() == 4usize));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1075
pub fn split_parity_ok(mut ig: &Ignore, mut rel: &str, mut is_dir: bool) -> bool {
    let mut kind: EntryKind = if is_dir {
        EntryKind::Dir
    } else {
        EntryKind::File
    };
    let mut want: Option<bool> = verdict_linear(&(*ig), rel, is_dir);
    if !(same_verdict(Ignore_verdict(&(*ig), rel, kind), want)) {
        return false;
    };
    let mut leaf: usize = leaf_start(rel, 0usize);
    let mut scratch: EntryScratch = EntryScratch_new();
    if (leaf == 0usize) {
        same_verdict(
            ignore_verdict_entry(
                &(*ig),
                ("").as_bytes(),
                (rel).as_bytes(),
                kind,
                &mut (scratch),
            ),
            want,
        )
    } else if (leaf <= (*rel).len()) {
        let mut parent: String = (rel)[0..(leaf - 1usize)].to_owned();
        let mut name: String = (rel)[leaf..(*rel).len()].to_owned();
        same_verdict(
            ignore_verdict_entry(
                &(*ig),
                (parent).as_bytes(),
                (name).as_bytes(),
                kind,
                &mut (scratch),
            ),
            want,
        )
    } else {
        true
    }
}

// pkg/walk/walk_tests.blood:1092
/// fast rule opcodes, Bloom rewinds, flat braces, and verdict_entry match linear scan
#[test]
fn test_walk_tests_1092() -> Result<(), TestError> {
    let mut cases: Vec<String> = vec![
        "".to_owned(),
        "x".to_owned(),
        ".log".to_owned(),
        ".min.js".to_owned(),
        "a.min.js".to_owned(),
        "keep.min.js".to_owned(),
        "a.tar.gz".to_owned(),
        "foo.".to_owned(),
        "temp_0".to_owned(),
        "temp_".to_owned(),
        "xtemp_0".to_owned(),
        "ast_gen.blood".to_owned(),
        "mod_001.blood".to_owned(),
        "core.dump".to_owned(),
        "snap_1.txt".to_owned(),
        "snap_.txt".to_owned(),
        "xsnap_1.txt".to_owned(),
        "draft-3.md".to_owned(),
        "final-3.md".to_owned(),
        "store.db-wal".to_owned(),
        "store.db-".to_owned(),
        "store.db".to_owned(),
        "a~".to_owned(),
        "~".to_owned(),
        "generated".to_owned(),
        "a/generated".to_owned(),
        "a/b/generated".to_owned(),
        "cache/x.bin".to_owned(),
        "a/cache/x.bin".to_owned(),
        "a/cache/x.meta".to_owned(),
        "docs/draft-1.md".to_owned(),
        "docs/sec/nested/draft-9.md".to_owned(),
        "docs/sec/final-9.md".to_owned(),
        "src/vendor/legacy".to_owned(),
        "src/vendor/legacy2".to_owned(),
        "x/src/vendor/legacy".to_owned(),
        "vendor".to_owned(),
        "vendor/a".to_owned(),
        "vendor/a/b".to_owned(),
        "vendor2/a".to_owned(),
        "a/b".to_owned(),
        "a/b/c".to_owned(),
        "a//b".to_owned(),
        "pkg/sub_02/x.dat".to_owned(),
        "pkg/sub_03/x.dat".to_owned(),
        "only_sub.txt".to_owned(),
        "deep/a.txt".to_owned(),
        "deep/sub/b.txt".to_owned(),
        "anc_temp_1".to_owned(),
        "anc.db-shm".to_owned(),
        "foo..bar".to_owned(),
        "foo.bar".to_owned(),
        "fooabar".to_owned(),
        "test_4.out".to_owned(),
        "test_a.out".to_owned(),
        "edit.swp".to_owned(),
        "edit.swo".to_owned(),
        "edit.orig".to_owned(),
        "pre_a_suf.rs".to_owned(),
        "pre_b_suf.rs".to_owned(),
        "alpha".to_owned(),
        "beta".to_owned(),
        "x.{}".to_owned(),
        "x.{a,b".to_owned(),
        "foo]bar".to_owned(),
        "f.tmp".to_owned(),
        "d/x.keep".to_owned(),
    ];
    let mut ig: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig),
        "sub",
        BaseKind::Ancestor,
        "sub/only_sub.txt\nsub/deep/**\n**/anc_leaf\n*.min.js\nanc_temp_*\n*.db-*\n",
        Tier::Gitignore,
    );
    let mut m1: (usize, usize) = Ignore_mark(&(ig));
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "**/generated/\n**/**/deep_leaf\n**/*.bin\n!cache/keep.bin\n*.tar.gz\n!keep.min.js\ntemp_*\n*_gen.blood\n*~\ncore.*\n**/snap_*.txt\ndocs/**/draft-*.md\nsrc/vendor/legacy\nvendor/**\na/b/**\na//b\nfoo\\..bar\nfoo[a.]bar\ntest_[0-9].out\n*.{swp,swo,orig}\npre_{a,b}_suf.rs\n{alpha,beta}\nx.{}\nx.{a,b\nfoo]bar\n*.t\\mp\n",
        Tier::Gitignore,
    );
    let mut m2: (usize, usize) = Ignore_mark(&(ig));
    Ignore_add_tiered(
        &mut (ig),
        "pkg",
        BaseKind::UnderRoot,
        "sub_02/*.dat\n!temp_0\n*.keep\n",
        Tier::Gitignore,
    );
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "!docs/draft-1.md\n!a.tar.gz\n",
        Tier::Ignore,
    );
    for i in 0..(cases).len() {
        assert!(split_parity_ok(&(ig), &((cases)[i]), false));
        assert!(split_parity_ok(&(ig), &((cases)[i]), true));
    }
    let mut mid_rule: usize = (m2.1 + 1usize);
    Ignore_rewind(&mut (ig), ((m2.0 + 1usize), mid_rule));
    for i in 0..(cases).len() {
        assert!(split_parity_ok(&(ig), &((cases)[i]), false));
        assert!(split_parity_ok(&(ig), &((cases)[i]), true));
    }
    Ignore_rewind(&mut (ig), m2);
    for i in 0..(cases).len() {
        assert!(split_parity_ok(&(ig), &((cases)[i]), false));
        assert!(split_parity_ok(&(ig), &((cases)[i]), true));
    }
    Ignore_rewind(&mut (ig), m1);
    for i in 0..(cases).len() {
        assert!(split_parity_ok(&(ig), &((cases)[i]), false));
        assert!(split_parity_ok(&(ig), &((cases)[i]), true));
    }
    Ignore_rewind(&mut (ig), (0usize, 0usize));
    assert!(((ig.rules).len() == 0usize));
    assert!(matches!(
        Ignore_verdict(&(ig), "a.min.js", EntryKind::File),
        None
    ));
    let mut globs: Vec<Glob> = vec![
        Glob_parse("*.blood"),
        Glob_parse("*.{rs,md,}"),
        Glob_parse("!*_gen.blood"),
        Glob_parse("!**/generated/"),
        Glob_parse("src/**/*.blood"),
        Glob_parse("a{b,c}d"),
        Glob_parse("Makefile"),
    ];
    assert!(allowed(&(globs), "foo.blood", EntryKind::File));
    assert!(!(allowed(&(globs), "foo_gen.blood", EntryKind::File)));
    assert!(allowed(&(globs), "src/x/foo_gen.blood", EntryKind::File));
    assert!(allowed(&(globs), "README.md", EntryKind::File));
    assert!(!(allowed(&(globs), "a/generated", EntryKind::Dir)));
    assert!(allowed(&(globs), "abd", EntryKind::File));
    assert!(allowed(&(globs), "acd", EntryKind::File));
    assert!(!(allowed(&(globs), "aed", EntryKind::File)));
    assert!(!(allowed(&(globs), "abx", EntryKind::File)));
    assert!(allowed(&(globs), "dir/Makefile", EntryKind::File));
    assert!(!(allowed(&(globs), "dir/Makefile2", EntryKind::File)));
    assert!(excluded(
        &(vec![Glob_parse("*.{c,h}"), Glob_parse("!keep.h")]),
        "a.c",
        EntryKind::File
    ));
    assert!(
        !(excluded(
            &(vec![Glob_parse("*.{c,h}"), Glob_parse("!keep.h")]),
            "keep.h",
            EntryKind::File
        ))
    );
    assert!(!(excluded(&(vec![Glob_parse("*.{c,h}")]), "a.rs", EntryKind::File)));
    assert!(glob_at(
        "a/**/b",
        0usize,
        "a/b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a/**/b", 0usize, "a/bc", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "temp_*",
        0usize,
        "temp_123456789",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "*_gen.blood",
        0usize,
        "x_gen.blood",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(
        !(glob_at(
            "*_gen.blood",
            0usize,
            "gen.blood",
            0usize,
            CaseMode::Sensitive
        ))
    );
    assert!(glob_at("a\\d", 0usize, "ad", 0usize, CaseMode::Sensitive));
    assert!(!(glob_at("a\\d", 0usize, "a\\d", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[b-d]e",
        0usize,
        "ace",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[z-a]e", 0usize, "ace", 0usize, CaseMode::Sensitive)));
    Ok(())
}

// pkg/walk/walk_tests.blood:1186
/// anchored bare globstar (/**, !/**, /**/) matches nested paths and ancestor bases
#[test]
fn test_walk_tests_1186() -> Result<(), TestError> {
    let mut paths: Vec<String> = vec![
        "top.txt".to_owned(),
        "sub/nested.txt".to_owned(),
        "sub/deep/keep.txt".to_owned(),
        "sub".to_owned(),
        "sub/deep".to_owned(),
        "other/x.rs".to_owned(),
    ];
    let mut ig: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        "/**\n!sub/\n!sub/deep/\n!keep.txt\n",
        Tier::Gitignore,
    );
    for p in (paths).iter().cloned() {
        assert!(split_parity_ok(&(ig), &(p), false));
        assert!(split_parity_ok(&(ig), &(p), true));
    }
    assert!(matches!(
        Ignore_verdict(&(ig), "top.txt", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(ig), "sub/nested.txt", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(ig), "sub/deep/keep.txt", EntryKind::File),
        Some(false)
    ));
    let mut ig_anc: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig_anc),
        "parent/sub",
        BaseKind::Ancestor,
        "/**\n",
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict(&(ig_anc), "sub/nested.txt", EntryKind::File),
        Some(true)
    ));
    assert!(split_parity_ok(&(ig_anc), "sub/nested.txt", false));
    Ignore_add_tiered(
        &mut (ig_anc),
        "parent/sub",
        BaseKind::Ancestor,
        "!/**\n",
        Tier::Ignore,
    );
    assert!(matches!(
        Ignore_verdict(&(ig_anc), "sub/nested.txt", EntryKind::File),
        Some(false)
    ));
    assert!(split_parity_ok(&(ig_anc), "sub/nested.txt", false));
    let mut ig_dir: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig_dir),
        "",
        BaseKind::UnderRoot,
        "/**/\n",
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict(&(ig_dir), "sub/nested.txt", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict(&(ig_dir), "sub/deep", EntryKind::Dir),
        Some(true)
    ));
    assert!(split_parity_ok(&(ig_dir), "sub/nested.txt", false));
    assert!(split_parity_ok(&(ig_dir), "sub/deep", true));
    let mut ig_star: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig_star),
        "",
        BaseKind::UnderRoot,
        "/*\n/***\n",
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict(&(ig_star), "top.txt", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(ig_star), "sub/nested.txt", EntryKind::File),
        None
    ));
    assert!(split_parity_ok(&(ig_star), "top.txt", false));
    assert!(split_parity_ok(&(ig_star), "sub/nested.txt", false));
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("anchored_globstar"))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub/deep"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("/**\n!sub/\n!sub/deep/\n!keep.txt\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "drop.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "keep.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/drop2.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/deep/keep.txt")),
                &(bytes("x")),
            ))?;
            let mut w: Walk = Walk_new(&(one_root(&(root))));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            (got).sort_by(|a, b| (a).cmp(b));
            (std_sys_Fs_remove_tree(&(root)))?;
            assert!(same(
                &(got),
                &(vec!["keep.txt".to_owned(), "sub/deep/keep.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1249
/// glob_at rejects out-of-bounds pi or ti without trapping
#[test]
fn test_walk_tests_1249() -> Result<(), TestError> {
    assert!(!(glob_at("*.{rs,md}", 0usize, "a", 10usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*.{rs,md}", 0usize, "", 1usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*.{rs,md}", 0usize, "a.rs", 10usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a{b,c}", 10usize, "ab", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*.rs", 10usize, "a.rs", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("", 1usize, "", 1usize, CaseMode::Sensitive)));
    assert!(glob_at("a", 1usize, "b", 1usize, CaseMode::Sensitive));
    assert!(glob_at("*", 0usize, "a", 1usize, CaseMode::Sensitive));
    Ok(())
}

// pkg/walk/walk_tests.blood:1260
/// negated excludes (positive -g) override hidden and ignore rules while honoring rule order
#[test]
fn test_walk_tests_1260() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("posglob"))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".hidden"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub/ignored_dir"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("skip.log\nignored_dir/\n.foo.txt\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "a.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".foo.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".hidden/h.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/b.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/skip.log")), &(bytes("x"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/ignored_dir/c.txt")),
                &(bytes("x")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".git/config")), &(bytes("x"))))?;
            let mut g_gi: Options = one_root(&(root));
            (g_gi.excludes).push(Glob_parse("!.gitignore"));
            let mut got_gi: Vec<String> = files(&(g_gi));
            assert!((got_gi).contains(&(".gitignore".to_owned())));
            assert!(!((got_gi).contains(&(".hidden/h.txt".to_owned()))));
            assert!(!((got_gi).contains(&(".git/config".to_owned()))));
            assert!(!((got_gi).contains(&("sub/skip.log".to_owned()))));
            let mut g_log: Options = one_root(&(root));
            (g_log.excludes).push(Glob_parse("!*.log"));
            assert!((files(&(g_log))).contains(&("sub/skip.log".to_owned())));
            let mut g_txt: Options = one_root(&(root));
            (g_txt.excludes).push(Glob_parse("!*.txt"));
            assert!((files(&(g_txt))).contains(&(".foo.txt".to_owned())));
            let mut drop_last: Options = one_root(&(root));
            (drop_last.excludes).push(Glob_parse("!*.log"));
            (drop_last.excludes).push(Glob_parse("skip.log"));
            assert!(!((files(&(drop_last))).contains(&("sub/skip.log".to_owned()))));
            let mut keep_last: Options = one_root(&(root));
            (keep_last.excludes).push(Glob_parse("skip.log"));
            (keep_last.excludes).push(Glob_parse("!*.log"));
            assert!((files(&(keep_last))).contains(&("sub/skip.log".to_owned())));
            let mut no_dir: Options = one_root(&(root));
            (no_dir.excludes).push(Glob_parse("!c.txt"));
            assert!(!((files(&(no_dir))).contains(&("sub/ignored_dir/c.txt".to_owned()))));
            let mut with_dir: Options = one_root(&(root));
            (with_dir.excludes).push(Glob_parse("!ignored_dir/"));
            (with_dir.excludes).push(Glob_parse("!c.txt"));
            assert!((files(&(with_dir))).contains(&("sub/ignored_dir/c.txt".to_owned())));
            let mut star: Options = one_root(&(root));
            (star.excludes).push(Glob_parse("!*"));
            assert!(!((files(&(star))).contains(&(".git/config".to_owned()))));
            assert!((files(&(star))).contains(&(".hidden/h.txt".to_owned())));
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1326
/// opts.sorted = false respects virtual MemFs and never reads host filesystem
#[test]
fn test_walk_tests_1326() -> Result<(), TestError> {
    let mut host_root: String = {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut r: String = (fresh("memfs-isolation"))?;
            (std_sys_Fs_write(&(std_path_join(&(r), "host-secret.txt")), &(bytes("host"))))?;
            r.to_owned()
        }
    };
    defer!({
        {
            let _layers = layer("std.sys.SystemFs");
            {
                let _ = std_sys_Fs_remove_tree(&(host_root));
            }
        };
    });
    {
        let _layers = layer("std.sys.MemFs");
        {
            let mut vroot: String = "/virtual-unsorted".to_owned();
            (std_sys_Fs_make_dir_all(&(std_path_join(&(vroot), "sub"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "z.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "a.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "sub/m.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(vroot), ".ignore")),
                &(bytes("drop.txt\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "drop.txt")), &(bytes("v"))))?;
            let mut vu: Options = one_root(&(vroot));
            vu.sorted = false;
            assert!(same(
                &(files(&(vu))),
                &(vec![
                    "a.txt".to_owned(),
                    "sub/m.txt".to_owned(),
                    "z.txt".to_owned()
                ])
            ));
            (std_sys_Fs_make_dir_all(&(host_root)))?;
            let mut hu: Options = one_root(&(host_root));
            hu.sorted = false;
            assert!(((files(&(hu))).len() == 0usize));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1357
/// opts.sorted = true sorts MemFs listings before dot-file scan and yields sorted order
#[test]
fn test_walk_tests_1357() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.MemFs");
        {
            let mut vroot: String = "/virtual-sorted-dots".to_owned();
            (std_sys_Fs_make_dir_all(&(std_path_join(&(vroot), "zzz"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(vroot), "aaa"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(vroot), ".git"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "z.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "a.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "!bang.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "skip.log")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "drop.ig")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "drop.rg")), &(bytes("v"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(vroot), ".gitignore")),
                &(bytes("*.log\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), ".ignore")), &(bytes("drop.ig\n"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(vroot), ".rgignore")),
                &(bytes("drop.rg\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "aaa/z.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "aaa/a.txt")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "aaa/skip.log")), &(bytes("v"))))?;
            (std_sys_Fs_write(&(std_path_join(&(vroot), "zzz/b.txt")), &(bytes("v"))))?;
            let mut raw: Vec<std_sys_DirEntry> = (std_sys_Fs_list(&(vroot)))?;
            let mut aaa_idx: usize = (raw).len();
            let mut gi_idx: usize = (raw).len();
            for i in 0..(raw).len() {
                if (((raw)[i]).name == "aaa") {
                    aaa_idx = i;
                } else if (((raw)[i]).name == ".gitignore") {
                    gi_idx = i;
                };
            }
            assert!((aaa_idx < gi_idx));
            let mut opts: Options = one_root(&(vroot));
            assert!(opts.sorted);
            let mut w: Walk = Walk_new(&(opts));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => (got).push(e.rel.to_owned()),
                        None => break,
                    };
                }
            };
            assert!(same(
                &(got),
                &(vec![
                    "!bang.txt".to_owned(),
                    "a.txt".to_owned(),
                    "aaa".to_owned(),
                    "aaa/a.txt".to_owned(),
                    "aaa/z.txt".to_owned(),
                    "z.txt".to_owned(),
                    "zzz".to_owned(),
                    "zzz/b.txt".to_owned()
                ])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1401
/// Glob derives Eq/Show, clones cleanly, and excluded_bytes runs with zero heap allocations
#[test]
fn test_walk_tests_1401() -> Result<(), TestError> {
    let mut g1: Glob = Glob_parse("*.tmp");
    let mut g2: Glob = (g1).clone();
    let mut g3: Glob = Glob_parse("!keep.tmp");
    let mut g4: Glob = Glob_parse("cache/build/*.o");
    let mut g5: Glob = Glob_parse("**/node_modules/");
    assert!(((g1 == g2) && (g1 != g3)));
    let mut shown: String = format!("{}", g1);
    assert!((shown).contains("*.tmp"));
    let mut globs: Vec<Glob> = vec![g1.clone(), g3.clone(), g4.clone(), g5.clone()];
    let mut scratch: Bytes = Vec::<u8>::with_capacity(128usize);
    let mut before_allocs: usize = std_perf_heap_allocs();
    assert!(excluded_bytes(
        &(globs),
        ("src").as_bytes(),
        ("foo.tmp").as_bytes(),
        EntryKind::File,
        &mut (scratch)
    ));
    assert!(
        !(excluded_bytes(
            &(globs),
            ("src").as_bytes(),
            ("keep.tmp").as_bytes(),
            EntryKind::File,
            &mut (scratch)
        ))
    );
    assert!(excluded_bytes(
        &(globs),
        ("cache/build").as_bytes(),
        ("unit.o").as_bytes(),
        EntryKind::File,
        &mut (scratch)
    ));
    assert!(
        !(excluded_bytes(
            &(globs),
            ("src/build").as_bytes(),
            ("unit.o").as_bytes(),
            EntryKind::File,
            &mut (scratch)
        ))
    );
    assert!(excluded_bytes(
        &(globs),
        ("packages/ui").as_bytes(),
        ("node_modules").as_bytes(),
        EntryKind::Dir,
        &mut (scratch)
    ));
    assert!(
        !(excluded_bytes(
            &(globs),
            ("packages/ui").as_bytes(),
            ("node_modules").as_bytes(),
            EntryKind::File,
            &mut (scratch)
        ))
    );
    let mut bad_leaf: [u8; 6] = [b'x', 0xFFu8, b'.', b't', b'm', b'p'];
    assert!(excluded_bytes(
        &(globs),
        ("src").as_bytes(),
        &(bad_leaf),
        EntryKind::File,
        &mut (scratch)
    ));
    let mut after_allocs: usize = std_perf_heap_allocs();
    assert!((after_allocs == before_allocs));
    Ok(())
}

// pkg/walk/walk_tests.blood:1428
/// compute_fd_plan_for obeys prlimit --nofile=17 and single-buffer DirJob packs full/rel/leaf views
#[test]
fn test_walk_tests_1428() -> Result<(), TestError> {
    let mut tight: FdPlan = compute_fd_plan_for(0usize, 16usize, 17usize);
    assert!(((tight.workers == 6usize) && (tight.pin_budget == 0u32)));
    assert!(((3usize + (tight.workers * 2usize)) <= 17usize));
    let mut roomy: FdPlan = compute_fd_plan_for(8usize, 16usize, 1024usize);
    assert!(((roomy.workers == 8usize) && (roomy.pin_budget == 5u32)));
    let mut r: DirJob = DirJob_root("/usr", 42usize, 4096usize, false);
    assert!(
        (((DirJob_full_len(&(r)) == 4usize) && (DirJob_leaf_len(&(r)) == 0usize))
            && ((r.path_cstr).as_bytes()[4usize] == 0u8))
    );
    let mut c1: DirJob = DirJob_child(
        &(r),
        1u32,
        0u32,
        ("share").as_bytes(),
        42usize,
        0usize,
        true,
    );
    assert!(
        ((((DirJob_full_len(&(c1)) == 10usize) && (c1.leaf_off == 5u32)) && (c1.rel_off == 5u32))
            && (DirJob_leaf_len(&(c1)) == 5usize))
    );
    assert!(((c1.path_cstr).as_bytes()[10usize] == 0u8));
    let mut c2: DirJob = DirJob_child(&(c1), 2u32, 3u32, ("man").as_bytes(), 42usize, 0usize, true);
    assert!(
        ((((DirJob_full_len(&(c2)) == 14usize) && (c2.leaf_off == 11u32)) && (c2.rel_off == 5u32))
            && (DirJob_leaf_len(&(c2)) == 3usize))
    );
    assert!(((c2.path_cstr).as_bytes()[14usize] == 0u8));
    let mut slash_r: DirJob = DirJob_root("/", 1usize, 4096usize, false);
    let mut sc1: DirJob = DirJob_child(
        &(slash_r),
        1u32,
        0u32,
        ("etc").as_bytes(),
        1usize,
        0usize,
        false,
    );
    assert!(
        ((((DirJob_full_len(&(sc1)) == 4usize) && (sc1.leaf_off == 1u32))
            && (sc1.rel_off == 1u32))
            && (DirJob_leaf_len(&(sc1)) == 3usize))
    );
    Ok(())
}

// pkg/walk/walk_tests.blood:1450
/// UTF-8 BOM is stripped only on line 1 across .gitignore, .ignore, .rgignore and raw-byte fallback
#[test]
fn test_walk_tests_1450() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", "\u{feff}*.log\n\u{feff}*.tmp\n");
    assert!(Ignore_ignored(&(ig), "a.log", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "b.tmp", EntryKind::File)));
    let mut ig_comment: Ignore = Ignore_empty();
    Ignore_add(&mut (ig_comment), "", "\u{feff}#comment\n*.tmp\n");
    assert!(!(Ignore_ignored(&(ig_comment), "#comment", EntryKind::File)));
    assert!(Ignore_ignored(&(ig_comment), "x.tmp", EntryKind::File));
    let mut ig_neg: Ignore = Ignore_empty();
    Ignore_add(&mut (ig_neg), "", "*.log\n");
    Ignore_add(&mut (ig_neg), "", "\u{feff}!keep.log\n");
    assert!(Ignore_ignored(&(ig_neg), "drop.log", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_neg), "keep.log", EntryKind::File)));
    let mut ig_anc: Ignore = Ignore_empty();
    Ignore_add(&mut (ig_anc), "", "\u{feff}/top.txt\n");
    assert!(Ignore_ignored(&(ig_anc), "top.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_anc), "sub/top.txt", EntryKind::File)));
    let mut ig_only: Ignore = Ignore_empty();
    Ignore_add(&mut (ig_only), "", "\u{feff}");
    assert!(((ig_only.rules).len() == 0usize));
    let mut raw: Vec<u8> = vec![0xEFu8, 0xBBu8, 0xBFu8];
    for b in (("*.log\ncaf").as_bytes().to_vec()).iter().cloned() {
        (raw).push(b);
    }
    (raw).push(0xE9u8);
    for b in ((".txt\n*.bak\n").as_bytes().to_vec()).iter().cloned() {
        (raw).push(b);
    }
    let mut ig_bytes: Ignore = Ignore_empty();
    Ignore_add_bytes_tiered(
        &mut (ig_bytes),
        "",
        BaseKind::UnderRoot,
        &((raw).as_slice()),
        Tier::Gitignore,
    );
    assert!(Ignore_ignored(&(ig_bytes), "first.log", EntryKind::File));
    assert!(Ignore_ignored(&(ig_bytes), "third.bak", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_bytes), "keep.txt", EntryKind::File)));
    let mut short_bom: [u8; 2] = [0xEFu8, 0xBBu8];
    let mut ig_short: Ignore = Ignore_empty();
    Ignore_add_bytes_tiered(
        &mut (ig_short),
        "",
        BaseKind::UnderRoot,
        &(short_bom),
        Tier::Gitignore,
    );
    assert!(((ig_short.rules).len() == 0usize));
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("b2_walk_bom"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &([0xEFu8, 0xBBu8, 0xBFu8, b'*', b'.', b'l', b'o', b'g', b'\n']),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &([0xEFu8, 0xBBu8, 0xBFu8, b'*', b'.', b'i', b'g', b'n', b'\n']),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".rgignore")),
                &([0xEFu8, 0xBBu8, 0xBFu8, b'*', b'.', b'r', b'g', b'\n']),
            ))?;
            for f in ([
                "a.log".to_owned(),
                "b.ign".to_owned(),
                "c.rg".to_owned(),
                "keep.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(root), &(f))), &(bytes("x"))))?;
            }
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec!["keep.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:1509
/// bracket classes containing / never match path separators and match other members per gitignore(5)
#[test]
fn test_walk_tests_1509() -> Result<(), TestError> {
    assert!(glob_at(
        "a[/x]b",
        0usize,
        "axb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[/x]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[/x]b", 0usize, "a[/x]b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[/x]b", 0usize, "a/x]b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[x/]b",
        0usize,
        "axb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[x/]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[b/c]d",
        0usize,
        "abd",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "a[b/c]d",
        0usize,
        "acd",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[b/c]d", 0usize, "a/d", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[/]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[/]b", 0usize, "axb", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[\\/]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[\\/]b", 0usize, "a\\b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[.-0]b",
        0usize,
        "a.b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "a[.-0]b",
        0usize,
        "a0b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[.-0]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[!x/y]b",
        0usize,
        "azb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[!x/y]b", 0usize, "axb", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[!x/y]b", 0usize, "ayb", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[!x/y]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[^/x]b",
        0usize,
        "ayb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[^/x]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[]/]b",
        0usize,
        "a]b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[]/]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[/]]b", 0usize, "a]b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[/]]b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at("a[/b", 0usize, "a[/b", 0usize, CaseMode::Sensitive));
    assert!(!(glob_at("a[/b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a\\[/x]b",
        0usize,
        "a[/x]b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a\\[/x]b", 0usize, "axb", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "sub/a[/x]b",
        0usize,
        "sub/axb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("sub/a[/x]b", 0usize, "sub/a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "a[/x]b/c",
        0usize,
        "axb/c",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a[/x]b/c", 0usize, "a/b/c", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "**/a[/x]b",
        0usize,
        "sub/axb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("**/a[/x]b", 0usize, "sub/a/b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "{a[/,x]b,c}",
        0usize,
        "a,b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "{a[/,x]b,c}",
        0usize,
        "axb",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("{a[/,x]b,c}", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    assert!(matches!(
        match_class(
            ("[/x]").as_bytes(),
            0usize,
            4usize,
            47u8,
            CaseMode::Sensitive
        ),
        ClassStep::NoMatch
    ));
    assert!(matches!(
        match_class(
            ("[.-0]").as_bytes(),
            0usize,
            5usize,
            47u8,
            CaseMode::Sensitive
        ),
        ClassStep::NoMatch
    ));
    assert!(matches!(
        match_class(
            ("[!x]").as_bytes(),
            0usize,
            4usize,
            47u8,
            CaseMode::Sensitive
        ),
        ClassStep::NoMatch
    ));
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(
        &mut (ig),
        "",
        "a[/x]b\nsub/a[y/z]b\na[/x]b/leaf.txt\na[/x]b.log\n",
    );
    assert!(Ignore_ignored(&(ig), "axb", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/b", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "a[/x]b", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "sub/axb", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "sub/ayb", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "sub/azb", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "sub/a/b", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "axb/leaf.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/b/leaf.txt", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "axb.log", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "a/b.log", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "sub/axb.log", EntryKind::File)));
    let mut cands: Vec<String> = vec![
        "axb".to_owned(),
        "a/b".to_owned(),
        "a[/x]b".to_owned(),
        "a/x]b".to_owned(),
        "sub/axb".to_owned(),
        "sub/ayb".to_owned(),
        "sub/azb".to_owned(),
        "sub/a/b".to_owned(),
        "axb/leaf.txt".to_owned(),
        "a/b/leaf.txt".to_owned(),
        "axb.log".to_owned(),
        "a/b.log".to_owned(),
        "sub/axb.log".to_owned(),
        "x]b".to_owned(),
    ];
    let _ = check_parity(&(ig), &(cands));
    for i in 0..(cands).len() {
        assert!(split_parity_ok(&(ig), &((cands)[i]), false));
        assert!(split_parity_ok(&(ig), &((cands)[i]), true));
    }
    let mut ex: Vec<Glob> = vec![Glob_parse("a[/x]b")];
    let mut scratch: Bytes = Vec::<u8>::with_capacity(32usize);
    assert!(excluded_bytes(
        &(ex),
        ("").as_bytes(),
        ("axb").as_bytes(),
        EntryKind::File,
        &mut (scratch)
    ));
    assert!(
        !(excluded_bytes(
            &(ex),
            ("a").as_bytes(),
            ("b").as_bytes(),
            EntryKind::File,
            &mut (scratch)
        ))
    );
    assert!(
        !(excluded_bytes(
            &(ex),
            ("a[").as_bytes(),
            ("x]b").as_bytes(),
            EntryKind::File,
            &mut (scratch)
        ))
    );
    assert!(
        !(excluded_bytes(
            &(ex),
            ("sub").as_bytes(),
            ("axb").as_bytes(),
            EntryKind::File,
            &mut (scratch)
        ))
    );
    Ok(())
}

// pkg/walk/walk_tests.blood:1593
/// trailing unescaped backslash matches nothing and escaped literals work across globs and ignores
#[test]
fn test_walk_tests_1593() -> Result<(), TestError> {
    assert!(!(glob_at("\\", 0usize, "\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("\\", 0usize, "", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("foo\\", 0usize, "foo\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("foo\\", 0usize, "foo", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("foo\\\\\\", 0usize, "foo\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("foo\\\\\\", 0usize, "foo\\\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*\\", 0usize, "abc\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*\\", 0usize, "\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*\\", 0usize, "", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("?\\", 0usize, "a\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[b\\", 0usize, "a[b\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[b\\", 0usize, "a[b", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("a[b-\\", 0usize, "a[b-\\", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("{a,b}\\", 0usize, "a\\", 0usize, CaseMode::Sensitive)));
    assert!(
        !(glob_at(
            "sub/foo\\",
            0usize,
            "sub/foo\\",
            0usize,
            CaseMode::Sensitive
        ))
    );
    assert!(glob_at("\\\\", 0usize, "\\", 0usize, CaseMode::Sensitive));
    assert!(glob_at(
        "foo\\\\",
        0usize,
        "foo\\",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "foo\\\\\\\\",
        0usize,
        "foo\\\\",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at(
        "*.t\\mp",
        0usize,
        "x.tmp",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at("*\\a", 0usize, "a", 0usize, CaseMode::Sensitive));
    assert!(glob_at("*\\a", 0usize, "zzza", 0usize, CaseMode::Sensitive));
    assert!(glob_at("a\\/b", 0usize, "a/b", 0usize, CaseMode::Sensitive));
    assert!(glob_at(
        "a\\\\/b",
        0usize,
        "a\\/b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at("a\\\\/b", 0usize, "a/b", 0usize, CaseMode::Sensitive)));
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(
        &mut (ig),
        "",
        "keep\\\n\\\n!\\\nfoo\\\\\\\nd\\/\n{x,y}\\\nbar\\\\\nspc\\ \ntwo\\\\ \nthree\\\\\\ \nok\\\\/\na\\/b\n",
    );
    assert!(!(Ignore_ignored(&(ig), "keep", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "keep\\", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "\\", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "foo\\", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "foo\\\\", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "d", EntryKind::Dir)));
    assert!(!(Ignore_ignored(&(ig), "d\\", EntryKind::Dir)));
    assert!(!(Ignore_ignored(&(ig), "x\\", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "bar\\", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "spc ", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "two\\", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "two\\ ", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "three\\ ", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "ok\\", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig), "ok\\", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "a/b", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "ab", EntryKind::File)));
    let mut cands: Vec<String> = vec![
        "keep".to_owned(),
        "keep\\".to_owned(),
        "\\".to_owned(),
        "foo\\".to_owned(),
        "foo\\\\".to_owned(),
        "d".to_owned(),
        "d\\".to_owned(),
        "bar\\".to_owned(),
        "spc ".to_owned(),
        "two\\".to_owned(),
        "two\\ ".to_owned(),
        "three\\ ".to_owned(),
        "ok\\".to_owned(),
        "a/b".to_owned(),
        "ab".to_owned(),
    ];
    let _ = check_parity(&(ig), &(cands));
    for i in 0..(cands).len() {
        assert!(split_parity_ok(&(ig), &((cands)[i]), false));
        assert!(split_parity_ok(&(ig), &((cands)[i]), true));
    }
    Ok(())
}

// pkg/walk/walk_tests.blood:1653
pub fn walk_ext_brace_zero_alloc(mut pat: &str, mut text: &str, mut fold: bool) -> bool {
    glob_at(
        pat,
        0usize,
        text,
        0usize,
        if fold {
            CaseMode::Insensitive
        } else {
            CaseMode::Sensitive
        },
    )
}

// pkg/walk/walk_tests.blood:1657
/// try_ext_brace_match takes zero-alloc fast path on closed *.{ext} and rejects unclosed *.{ext
#[test]
fn test_walk_tests_1657() -> Result<(), TestError> {
    assert!(matches!(
        try_ext_brace_match(
            "*.{c,h}",
            0usize,
            ("foo.c").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{c,h}",
            0usize,
            ("foo.h").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{c,h}",
            0usize,
            ("foo.rs").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(false)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{tar.gz,zip}",
            0usize,
            ("pkg.tar.gz").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{c,h}",
            0usize,
            ("FOO.C").as_bytes(),
            0usize,
            CaseMode::Insensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{c,h}",
            0usize,
            ("dir/foo.c").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            false
        ),
        Some(false)
    ));
    assert!(walk_ext_brace_zero_alloc("*.{ts,tsx}", "app.tsx", false));
    assert!(!(walk_ext_brace_zero_alloc("*.{ts,tsx}", "app.js", false)));
    assert!(walk_ext_brace_zero_alloc("*.{ts,tsx}", "APP.TS", true));
    assert!(matches!(
        try_ext_brace_match(
            "*.{c,h",
            0usize,
            ("foo.c").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        None
    ));
    assert!(!(glob_at("*.{c,h", 0usize, "foo.c", 0usize, CaseMode::Sensitive)));
    assert!(!(glob_at("*.{c,h", 0usize, "foo.h", 0usize, CaseMode::Sensitive)));
    assert!(glob_at(
        "*.{c,h",
        0usize,
        "foo.{c,h",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(Glob_matches(&(Glob_parse("*.{c,h")), "foo.c", EntryKind::File)));
    assert!(Glob_matches(
        &(Glob_parse("*.{c,h")),
        "foo.{c,h",
        EntryKind::File
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:1678
/// Ignore.verdict_bytes and exclude_verdict_entry handle non-UTF-8 bases, ancestors, and leaves uniformly
#[test]
fn test_walk_tests_1678() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    let mut bad_base: Bytes = Vec::<u8>::new();
    (bad_base).extend_from_slice(("dir_").as_bytes());
    (bad_base).push(0xffu8);
    Ignore_add_tiered_bytes(
        &mut (ig),
        &((bad_base).as_slice()),
        BaseKind::UnderRoot,
        "*.o\nsub/skip.txt\n!keep.o\n",
        Tier::Gitignore,
    );
    let mut anc_pfx: Bytes = Vec::<u8>::new();
    (anc_pfx).extend_from_slice(("top_").as_bytes());
    (anc_pfx).push(0xfeu8);
    Ignore_add_tiered_bytes(
        &mut (ig),
        &((anc_pfx).as_slice()),
        BaseKind::Ancestor,
        "*.anc\n/top_*/sub/anc_hit.txt\n",
        Tier::Gitignore,
    );
    let mut f_ign: Bytes = (bad_base).clone();
    (f_ign).extend_from_slice(("/a.o").as_bytes());
    let mut f_bad_ext: Bytes = (bad_base).clone();
    (f_bad_ext).extend_from_slice(("/bad_").as_bytes());
    (f_bad_ext).push(0xfdu8);
    (f_bad_ext).extend_from_slice((".o").as_bytes());
    let mut f_keep: Bytes = (bad_base).clone();
    (f_keep).extend_from_slice(("/keep.o").as_bytes());
    let mut f_sub: Bytes = (bad_base).clone();
    (f_sub).extend_from_slice(("/sub/skip.txt").as_bytes());
    let mut f_anc_ext: Bytes = (bad_base).clone();
    (f_anc_ext).extend_from_slice(("/x.anc").as_bytes());
    let mut f_anc_path: Bytes = Vec::<u8>::new();
    (f_anc_path).extend_from_slice(("sub/anc_hit.txt").as_bytes());
    let mut f_out: Bytes = Vec::<u8>::new();
    (f_out).extend_from_slice(("other/a.o").as_bytes());
    assert!(Ignore_ignored_bytes(
        &(ig),
        &((f_ign).as_slice()),
        EntryKind::File
    ));
    assert!(Ignore_ignored_bytes(
        &(ig),
        &((f_bad_ext).as_slice()),
        EntryKind::File
    ));
    assert!(!(Ignore_ignored_bytes(&(ig), &((f_keep).as_slice()), EntryKind::File)));
    assert!(Ignore_ignored_bytes(
        &(ig),
        &((f_sub).as_slice()),
        EntryKind::File
    ));
    assert!(Ignore_ignored_bytes(
        &(ig),
        &((f_anc_ext).as_slice()),
        EntryKind::File
    ));
    assert!(Ignore_ignored_bytes(
        &(ig),
        &((f_anc_path).as_slice()),
        EntryKind::File
    ));
    assert!(!(Ignore_ignored_bytes(&(ig), &((f_out).as_slice()), EntryKind::File)));
    let mut scratch: EntryScratch = EntryScratch_new();
    let mut bad_leaf_o: Bytes = Vec::<u8>::new();
    (bad_leaf_o).extend_from_slice(("bad_").as_bytes());
    (bad_leaf_o).push(0xfdu8);
    (bad_leaf_o).extend_from_slice((".o").as_bytes());
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            &((bad_base).as_slice()),
            &((bad_leaf_o).as_slice()),
            EntryKind::File,
            &mut (scratch)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (scratch));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            &((bad_base).as_slice()),
            b"keep.o",
            EntryKind::File,
            &mut (scratch)
        ),
        Some(false)
    ));
    let mut globs: Vec<Glob> = vec![Glob_parse("*.o"), Glob_parse("!keep.o")];
    EntryScratch_reset(&mut (scratch));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            &((bad_base).as_slice()),
            &((bad_leaf_o).as_slice()),
            EntryKind::File,
            &mut (scratch)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (scratch));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            &((bad_base).as_slice()),
            b"keep.o",
            EntryKind::File,
            &mut (scratch)
        ),
        Some(false)
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:1733
/// ancestor anchored matcher reuses its joined buffer across fold, globstar, and first-segment reject
#[test]
fn test_walk_tests_1733() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    assert!(match_ancestor_anchored_into(
        b"repo/sub/x/y.txt",
        b"repo/sub",
        b"x/y.txt",
        CaseMode::Sensitive,
        &mut (buf)
    ));
    assert!(std_bytes_eq(&((buf).as_slice()), b"repo/sub/x/y.txt"));
    assert!(
        !(match_ancestor_anchored_into(
            b"other/sub/x/y.txt",
            b"repo/sub",
            b"x/y.txt",
            CaseMode::Sensitive,
            &mut (buf)
        ))
    );
    assert!(std_bytes_eq(&((buf).as_slice()), b"repo/sub/x/y.txt"));
    assert!(match_ancestor_anchored_into(
        b"repo/sub/**/y.txt",
        b"repo/sub",
        b"x/y.txt",
        CaseMode::Sensitive,
        &mut (buf)
    ));
    assert!(std_bytes_eq(&((buf).as_slice()), b"repo/sub/x/y.txt"));
    assert!(
        !(match_ancestor_anchored_into(
            b"repo/sub/**/z.txt",
            b"repo/sub",
            b"x/y.txt",
            CaseMode::Sensitive,
            &mut (buf)
        ))
    );
    assert!(std_bytes_eq(&((buf).as_slice()), b"repo/sub/x/y.txt"));
    assert!(match_ancestor_anchored_into(
        b"**/x/y.txt",
        b"repo/sub",
        b"x/y.txt",
        CaseMode::Sensitive,
        &mut (buf)
    ));
    assert!(std_bytes_eq(&((buf).as_slice()), b"repo/sub/x/y.txt"));
    assert!(
        !(match_ancestor_anchored_into(
            b"**/x/z.txt",
            b"repo/sub",
            b"x/y.txt",
            CaseMode::Sensitive,
            &mut (buf)
        ))
    );
    assert!(
        !(match_ancestor_anchored_into(b"repo", b"repo", b"x", CaseMode::Sensitive, &mut (buf)))
    );
    assert!(
        !(match_ancestor_anchored_into(
            b"src/a/**/b.txt",
            b"SRC",
            b"a/deep/B.TXT",
            CaseMode::Sensitive,
            &mut (buf)
        ))
    );
    assert!(std_bytes_eq(&((buf).as_slice()), b"repo/sub/x/y.txt"));
    assert!(match_ancestor_anchored_into(
        b"src/a/**/b.txt",
        b"SRC",
        b"a/deep/B.TXT",
        CaseMode::Insensitive,
        &mut (buf)
    ));
    assert!(std_bytes_eq(&((buf).as_slice()), b"SRC/a/deep/B.TXT"));
    assert!(
        !(match_ancestor_anchored_into(b"src/x", b"SRC", b"x", CaseMode::Sensitive, &mut (buf)))
    );
    assert!(std_bytes_eq(&((buf).as_slice()), b"SRC/a/deep/B.TXT"));
    assert!(match_ancestor_anchored_into(
        b"src/x",
        b"SRC",
        b"x",
        CaseMode::Insensitive,
        &mut (buf)
    ));
    assert!(std_bytes_eq(&((buf).as_slice()), b"SRC/x"));
    assert!(match_ancestor_anchored(
        b"repo/sub/**/y.txt",
        b"repo/sub",
        b"x/y.txt",
        CaseMode::Sensitive
    ));
    assert!(
        !(match_ancestor_anchored(
            b"other/**/y.txt",
            b"repo/sub",
            b"x/y.txt",
            CaseMode::Sensitive
        ))
    );
    assert!(match_ancestor_anchored(
        b"src/a/**/b.txt",
        b"SRC",
        b"a/deep/B.TXT",
        CaseMode::Insensitive
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:1767
/// ancestor anchored ignore entry verdicts reuse scratch across calls with fold and globstar
#[test]
fn test_walk_tests_1767() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (ig), CaseMode::Insensitive);
    Ignore_add_tiered(
        &mut (ig),
        "REPO/Sub",
        BaseKind::Ancestor,
        "REPO/Sub/**/Drop*\n**/Sub/**/Anc*\n[Oo]ther/**/Gone*\n",
        Tier::Gitignore,
    );
    let mut es: EntryScratch = EntryScratch_new();
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"deep/nested",
            b"drop.txt",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"", b"drop.txt", EntryKind::File, &mut (es)),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"x/y/z", b"anc.log", EntryKind::File, &mut (es)),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"deep", b"gone.txt", EntryKind::File, &mut (es)),
        None
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"deep", b"keep.txt", EntryKind::File, &mut (es)),
        None
    ));
    EntryScratch_reset(&mut (es));
    let mut before_allocs: usize = std_perf_heap_allocs();
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"deep/nested",
            b"drop.txt",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"", b"drop.txt", EntryKind::File, &mut (es)),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"x/y/z", b"anc.log", EntryKind::File, &mut (es)),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"deep", b"gone.txt", EntryKind::File, &mut (es)),
        None
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"deep", b"keep.txt", EntryKind::File, &mut (es)),
        None
    ));
    let mut after_allocs: usize = std_perf_heap_allocs();
    assert!((after_allocs == before_allocs));
    let mut plain: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (plain),
        "repo",
        BaseKind::Ancestor,
        "repo/**/drop*\n",
        Tier::Gitignore,
    );
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(plain), b"sub", b"drop.txt", EntryKind::File, &mut (es)),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(plain), b"sub", b"DROP.txt", EntryKind::File, &mut (es)),
        None
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry(&(plain), b"sub", b"drop.txt", EntryKind::Dir, &mut (es)),
        Some(true)
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:1814
/// compiled brace globs match anchored multi-segment paths through full and entry checks
#[test]
fn test_walk_tests_1814() -> Result<(), TestError> {
    let mut globs: Vec<Glob> = vec![Glob_parse("{src,inc}/**/*.{c,h}")];
    assert!(excluded(&(globs), "src/a/x.c", EntryKind::File));
    assert!(excluded(&(globs), "inc/b/y.h", EntryKind::File));
    assert!(!(excluded(&(globs), "lib/a/x.c", EntryKind::File)));
    let mut es: EntryScratch = EntryScratch_new();
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            b"src/a",
            b"x.c",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            b"inc/b",
            b"y.h",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            b"lib/a",
            b"x.c",
            EntryKind::File,
            &mut (es)
        ),
        None
    ));
    let mut folded: Vec<Glob> = vec![Glob_parse_case_insensitive("{SRC,INC}/**/*.{C,H}")];
    assert!(excluded(&(folded), "src/a/x.c", EntryKind::File));
    assert!(excluded(&(folded), "Inc/B/Y.H", EntryKind::Dir));
    assert!(!(excluded(&(folded), "lib/a/x.c", EntryKind::File)));
    let mut literal: Glob = Glob {
        pattern: "{src,inc}/**/*.{c,h}".to_owned(),
        negated: false,
        dir_only: false,
        anchored: true,
        case_insensitive: false,
        brace_pattern: "".to_owned(),
        brace_variants: vec![],
    };
    assert!(Glob_matches(&(literal), "src/a/x.c", EntryKind::File));
    assert!(!(Glob_matches(&(literal), "lib/a/x.c", EntryKind::File)));
    assert!(((globs)[0] == literal));
    let mut mut_g: Glob = Glob_parse("{a,b}/x.c");
    mut_g.pattern = "{c,d}/x.c".to_owned();
    assert!(
        (Glob_matches(&(mut_g), "c/x.c", EntryKind::File)
            && !(Glob_matches(&(mut_g), "a/x.c", EntryKind::File)))
    );
    EntryScratch_reset(&mut (es));
    let mut before_allocs: usize = std_perf_heap_allocs();
    assert!(excluded(&(globs), "src/a/x.c", EntryKind::File));
    assert!(excluded(&(globs), "inc/b/y.h", EntryKind::File));
    assert!(!(excluded(&(globs), "lib/a/x.c", EntryKind::File)));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            b"src/a",
            b"x.c",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            b"inc/b",
            b"y.h",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        exclude_verdict_entry(
            &((globs).as_slice()),
            b"lib/a",
            b"x.c",
            EntryKind::File,
            &mut (es)
        ),
        None
    ));
    let mut after_allocs: usize = std_perf_heap_allocs();
    assert!((after_allocs == before_allocs));
    Ok(())
}

// pkg/walk/walk_tests.blood:1853
/// rewinding a child keeps a parent's trailing non-UTF-8 raw rule
#[test]
fn test_walk_tests_1853() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    let mut rules: Bytes = Vec::<u8>::new();
    (rules).extend_from_slice(("*.o\n").as_bytes());
    (rules).extend_from_slice(("caf").as_bytes());
    (rules).push(0xe9u8);
    (rules).extend_from_slice((".txt\n").as_bytes());
    Ignore_add_bytes_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        &((rules).as_slice()),
        Tier::Gitignore,
    );
    let mut cafe: Bytes = Vec::<u8>::new();
    (cafe).extend_from_slice(("caf").as_bytes());
    (cafe).push(0xe9u8);
    (cafe).extend_from_slice((".txt").as_bytes());
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((cafe).as_slice()), EntryKind::File),
        Some(true)
    ));
    let mut parent_mark: (usize, usize) = Ignore_mark(&(ig));
    Ignore_add_tiered(
        &mut (ig),
        "child",
        BaseKind::UnderRoot,
        "!keep.txt\n",
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"child/keep.txt", EntryKind::File),
        Some(false)
    ));
    Ignore_rewind(&mut (ig), parent_mark);
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"child/keep.txt", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((cafe).as_slice()), EntryKind::File),
        Some(true)
    ));
    assert!(Ignore_ignored(&(ig), "a.o", EntryKind::File));
    Ok(())
}

// pkg/walk/walk_tests.blood:1874
/// RawWalk path helpers preserve non-UTF-8 bytes through normalization, ancestor discovery, lossy diagnostics, and sorting
#[test]
fn test_walk_tests_1874() -> Result<(), TestError> {
    let mut raw: Bytes = Vec::<u8>::new();
    (raw).extend_from_slice(("/tmp/repo/a/../dir_").as_bytes());
    (raw).push(0xffu8);
    (raw).extend_from_slice(("/./sub/").as_bytes());
    let mut norm: Bytes = normalize_raw_path(&((raw).as_slice()));
    let mut want_norm: Bytes = Vec::<u8>::new();
    (want_norm).extend_from_slice(("/tmp/repo/dir_").as_bytes());
    (want_norm).push(0xffu8);
    (want_norm).extend_from_slice(("/sub").as_bytes());
    assert!(std_bytes_eq(
        &((norm).as_slice()),
        &((want_norm).as_slice())
    ));
    let mut ancs: Vec<RawAncestor> = collect_ancestors_bytes(&((norm).as_slice()));
    assert!(((ancs).len() == 3usize));
    let mut want_a0: Bytes = Vec::<u8>::new();
    (want_a0).extend_from_slice(("/tmp/repo/dir_").as_bytes());
    (want_a0).push(0xffu8);
    assert!(std_bytes_eq(
        &((((ancs)[0usize]).dir).as_slice()),
        &((want_a0).as_slice())
    ));
    assert!(std_bytes_eq(
        &((((ancs)[0usize]).prefix).as_slice()),
        b"sub"
    ));
    assert!(std_bytes_eq(
        &((((ancs)[1usize]).dir).as_slice()),
        b"/tmp/repo"
    ));
    let mut want_p1: Bytes = Vec::<u8>::new();
    (want_p1).extend_from_slice(("dir_").as_bytes());
    (want_p1).push(0xffu8);
    (want_p1).extend_from_slice(("/sub").as_bytes());
    assert!(std_bytes_eq(
        &((((ancs)[1usize]).prefix).as_slice()),
        &((want_p1).as_slice())
    ));
    assert!(std_bytes_eq(&((((ancs)[2usize]).dir).as_slice()), b"/tmp"));
    assert!((lossy_path_bytes(&((want_p1).as_slice())) == "dir_\u{fffd}/sub"));
    assert!(std_bytes_eq(
        &(leaf_of_bytes(&((want_a0).as_slice()))),
        &(&((want_p1).as_slice())[0..5])
    ));
    let mut ro: RawOptions = RawOptions_new(&(vec![(want_a0).clone()]));
    assert!(
        (if (ro.gitignore == GitIgnorePolicy::RepoOnly)
            && ro.sorted
            && let None = (ro.max_depth)
        {
            true
        } else {
            false
        })
    );
    assert!(
        (((ro.roots).len() == 1usize)
            && std_bytes_eq(&(((ro.roots)[0usize]).as_slice()), &((want_a0).as_slice())))
    );
    Ok(())
}

// pkg/walk/walk_tests.blood:1910
pub fn build_symlink_loop_memfs() -> std_test_MemFs {
    let mut fs: std_test_MemFs = std_test_MemFs_new();
    match (|| -> Result<_, IoError> {
        Ok({
            (std_test_MemFs_make_dir_all(&mut (fs), "/repo/sub".to_owned()))?;
            (std_test_MemFs_write(&mut (fs), "/repo/real.txt".to_owned(), [111u8, 107u8]))?;
            (std_test_MemFs_write(&mut (fs), "/repo/sub/leaf.txt".to_owned(), [120u8]))?;
            (std_test_MemFs_symlink(&mut (fs), "/repo/sub/back".to_owned(), "/repo".to_owned()))?;
            (std_test_MemFs_symlink(&mut (fs), "/repo/self".to_owned(), "/repo/self".to_owned()))?;
            (std_test_MemFs_symlink(&mut (fs), "/repo/a".to_owned(), "/repo/b".to_owned()))?;
            (std_test_MemFs_symlink(&mut (fs), "/repo/b".to_owned(), "/repo/a".to_owned()))?;
            (std_test_MemFs_symlink(&mut (fs), "/repo/.git".to_owned(), "/repo/.git".to_owned()))?;
            (std_test_MemFs_symlink(&mut (fs), "/loop_root".to_owned(), "/loop_root".to_owned()))?;
            fs.clone()
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => std_test_MemFs_new(),
    }
}

// pkg/walk/walk_tests.blood:2031
/// hostile symlink loops in tree, .git, and explicit root terminate cleanly without looping
#[test]
fn test_walk_tests_2031() -> Result<(), TestError> {
    {
        let _layers = layer("SymlinkLoopFs");
        {
            let mut w: Walk =
                Walk_new(&(Options_new(&(vec!["/repo".to_owned(), "/loop_root".to_owned()]))));
            let mut seen: Vec<String> = Vec::<String>::new();
            let mut symlinks: usize = 0usize;
            while let Some(e) = (Walk_next(&mut (w))) {
                (seen).push((e.rel).to_owned());
                if let std_sys_FileKind::Symlink = (e.kind) {
                    symlinks = (symlinks + 1usize);
                };
                assert!(((seen).len() < 32usize));
            }
            assert!(
                (((seen).contains(&("real.txt".to_owned()))
                    && (seen).contains(&("sub".to_owned())))
                    && (seen).contains(&("sub/leaf.txt".to_owned())))
            );
            assert!(
                ((((seen).contains(&("sub/back".to_owned()))
                    && (seen).contains(&("self".to_owned())))
                    && (seen).contains(&("a".to_owned())))
                    && (seen).contains(&("b".to_owned())))
            );
            assert!((symlinks == 4usize));
            assert!(matches!((w.bad.clone()).as_deref(), Some("/loop_root")));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2048
/// hostile NUL roots, malformed gitignore, brace DoS, and directory-as-gitignore
#[test]
fn test_walk_tests_2048() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    let mut evil_ig: Bytes = Vec::<u8>::new();
    (evil_ig).extend_from_slice(("!\n/\n!/\n///\n   \n# comment\n").as_bytes());
    (evil_ig).extend_from_slice(("bad\\\n").as_bytes());
    (evil_ig).extend_from_slice(("[unclosed\n[^unclosed\n[z-a]\n").as_bytes());
    (evil_ig)
        .extend_from_slice(("{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}{a,b}\n").as_bytes());
    (evil_ig).extend_from_slice(
        ("{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{a}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}\n")
            .as_bytes(),
    );
    (evil_ig).extend_from_slice(("nul").as_bytes());
    (evil_ig).push(0u8);
    (evil_ig).extend_from_slice(("line\n").as_bytes());
    (evil_ig).extend_from_slice(("*.tmp\r\n!keep.tmp\n").as_bytes());
    Ignore_add_bytes_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        &((evil_ig).as_slice()),
        Tier::Gitignore,
    );
    assert!(Ignore_ignored(&(ig), "x.tmp", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "keep.tmp", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "normal.rs", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "[unclosed", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "m", EntryKind::File)));
    {
        let _layers = layer("std.sys.MemFs");
        {
            (std_sys_Fs_make_dir_all("/hroot/.gitignore"))?;
            (std_sys_Fs_write("/hroot/good.txt", &([49u8])))?;
            let mut opts: Options =
                Options_new(&(vec!["/bad\0root".to_owned(), "/hroot".to_owned()]));
            opts.gitignore = GitIgnorePolicy::Always;
            let mut w: Walk = Walk_new(&(opts));
            let mut files: Vec<String> = Vec::<String>::new();
            while let Some(e) = (Walk_next(&mut (w))) {
                if let std_sys_FileKind::File = (e.kind) {
                    (files).push((e.rel).to_owned());
                };
            }
            assert!((((files).len() == 1usize) && ((files)[0usize] == "good.txt")));
            assert!(((w.errors).len() == 1usize));
            assert!(((w.errors)[0usize] == "/bad\0root"));
        }
    };
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut w_sys: Walk =
                Walk_new(&(Options_new(&(vec!["/tmp/walk-bad\0root".to_owned()]))));
            assert!(matches!(Walk_next(&mut (w_sys)), None));
            assert!(matches!(
                (w_sys.bad.clone()).as_deref(),
                Some("/tmp/walk-bad\0root")
            ));
        }
    };
    assert!((lossy_path_bytes(b"plain/utf8") == "plain/utf8"));
    let mut bad_seq: Bytes = Vec::<u8>::new();
    (bad_seq).extend_from_slice(("a").as_bytes());
    (bad_seq).push(0xe2u8);
    (bad_seq).push(0x82u8);
    (bad_seq).push(0x80u8);
    (bad_seq).extend_from_slice(("b").as_bytes());
    assert!(std_bytes_is_valid_utf8(
        (lossy_path_bytes(&((bad_seq).as_slice()))).as_bytes()
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:2098
/// case-insensitive Glob, raw non-UTF-8 ignore lines, RootIgnore.custom, and RawListConfig.follow
#[test]
fn test_walk_tests_2098() -> Result<(), TestError> {
    let mut g_ext: Glob = Glob_parse_case_insensitive("*.TXT");
    assert!(g_ext.case_insensitive);
    assert!(Glob_matches(&(g_ext), "README.txt", EntryKind::File));
    assert!(Glob_matches(&(g_ext), "sub/NOTES.Txt", EntryKind::File));
    assert!(!(Glob_matches(&(g_ext), "sub/notes.md", EntryKind::File)));
    let mut g_anch: Glob = Glob_parse_case_insensitive("/Src/**/*.Blood");
    assert!(Glob_matches(&(g_anch), "src/a/Main.BLOOD", EntryKind::File));
    assert!(!(Glob_matches(&(g_anch), "other/src/a/Main.blood", EntryKind::File)));
    let mut g_neg: Glob = Glob_parse_case_insensitive("!*.TMP");
    assert!((g_neg.negated && g_neg.case_insensitive));
    assert!(Glob_matches(&(g_neg), "foo.tmp", EntryKind::File));
    let mut ig: Ignore = Ignore_empty();
    let mut latin1_ig: Bytes = Vec::<u8>::new();
    (latin1_ig).extend_from_slice(("caf").as_bytes());
    (latin1_ig).push(0xe9u8);
    (latin1_ig).extend_from_slice((".txt\n").as_bytes());
    (latin1_ig).extend_from_slice(("*.skip\n").as_bytes());
    (latin1_ig).extend_from_slice(("!keep").as_bytes());
    (latin1_ig).push(0xe9u8);
    (latin1_ig).extend_from_slice((".skip\n").as_bytes());
    Ignore_add_bytes_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        &((latin1_ig).as_slice()),
        Tier::Gitignore,
    );
    assert!(Ignore_has_any_rules(&(ig)));
    assert!(Ignore_ignored(&(ig), "drop.skip", EntryKind::File));
    let mut cafe_name: Bytes = Vec::<u8>::new();
    (cafe_name).extend_from_slice(("caf").as_bytes());
    (cafe_name).push(0xe9u8);
    (cafe_name).extend_from_slice((".txt").as_bytes());
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((cafe_name).as_slice()), EntryKind::File),
        Some(true)
    ));
    let mut keep_name: Bytes = Vec::<u8>::new();
    (keep_name).extend_from_slice(("keep").as_bytes());
    (keep_name).push(0xe9u8);
    (keep_name).extend_from_slice((".skip").as_bytes());
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((keep_name).as_slice()), EntryKind::File),
        Some(false)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"normal.txt", EntryKind::File),
        None
    ));
    let mut rig: RootIgnore = RootIgnore_empty();
    RootIgnore_add_custom_ignore_bytes(&mut (rig), b"", b"*.custom\n!keep.custom\n");
    assert!(Ignore_has_any_rules(&(rig.custom)));
    let mut dig: DirIgnore = DirIgnore_root(false);
    let mut sc: EntryScratch = EntryScratch_new();
    assert!(RootIgnore_is_ignored_entry(
        &(rig),
        &(dig),
        b"",
        b"a.custom",
        EntryKind::File,
        &mut (sc)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(
        !(RootIgnore_is_ignored_entry(
            &(rig),
            &(dig),
            b"",
            b"keep.custom",
            EntryKind::File,
            &mut (sc)
        ))
    );
    EntryScratch_reset(&mut (sc));
    assert!(
        !(RootIgnore_is_ignored_entry(
            &(rig),
            &(dig),
            b"",
            b"other.txt",
            EntryKind::File,
            &mut (sc)
        ))
    );
    {
        let _layers = layer("std.sys.MemFs");
        {
            (std_sys_Fs_make_dir_all("/ci/sub"))?;
            (std_sys_Fs_write("/ci/TOP.TXT", &([49u8])))?;
            (std_sys_Fs_write("/ci/sub/mid.txt", &([49u8])))?;
            (std_sys_Fs_write("/ci/sub/other.dat", &([49u8])))?;
            let mut wo: Options = Options_new(&(vec!["/ci".to_owned()]));
            wo.excludes = vec![Glob_parse_case_insensitive("*.DAT")];
            let mut found: Vec<String> = files(&(wo));
            assert!(same(
                &(found),
                &(vec!["TOP.TXT".to_owned(), "sub/mid.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2156
/// brace-expanded dir_only and anchored rules resolve trailing and leading slashes per variant
#[test]
fn test_walk_tests_2156() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", "{foo/,bar}\n{target/,dist/}\n");
    assert!(Ignore_ignored(&(ig), "foo", EntryKind::Dir));
    assert!(Ignore_ignored(&(ig), "sub/foo", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig), "foo", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "sub/foo", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "bar", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "sub/bar", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "bar", EntryKind::Dir));
    assert!(Ignore_ignored(&(ig), "target", EntryKind::Dir));
    assert!(Ignore_ignored(&(ig), "sub/target", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig), "target", EntryKind::File)));
    assert!(Ignore_ignored(&(ig), "dist", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig), "dist", EntryKind::File)));
    let mut flat_cands: Vec<String> = vec![
        "foo".to_owned(),
        "sub/foo".to_owned(),
        "bar".to_owned(),
        "sub/bar".to_owned(),
        "target".to_owned(),
        "sub/target".to_owned(),
        "dist".to_owned(),
        "sub/dist".to_owned(),
        "other".to_owned(),
    ];
    let _ = check_parity(&(ig), &(flat_cands));
    for i in 0..(flat_cands).len() {
        assert!(split_parity_ok(&(ig), &((flat_cands)[i]), false));
        assert!(split_parity_ok(&(ig), &((flat_cands)[i]), true));
    }
    let mut ig_anc: Ignore = Ignore_empty();
    Ignore_add(
        &mut (ig_anc),
        "",
        "{/rootdir/,anyfile}\n/{out_dir/,out_file}\n{a/{b/,c},d/}\n{/,ok}\n{bad\\/,good}\n",
    );
    assert!(Ignore_ignored(&(ig_anc), "rootdir", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig_anc), "rootdir", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig_anc), "sub/rootdir", EntryKind::Dir)));
    assert!(Ignore_ignored(&(ig_anc), "anyfile", EntryKind::File));
    assert!(Ignore_ignored(&(ig_anc), "sub/anyfile", EntryKind::File));
    assert!(Ignore_ignored(&(ig_anc), "out_dir", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig_anc), "out_dir", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig_anc), "sub/out_dir", EntryKind::Dir)));
    assert!(Ignore_ignored(&(ig_anc), "out_file", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_anc), "sub/out_file", EntryKind::File)));
    assert!(Ignore_ignored(&(ig_anc), "a/b", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig_anc), "a/b", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig_anc), "x/a/b", EntryKind::Dir)));
    assert!(Ignore_ignored(&(ig_anc), "a/c", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_anc), "x/a/c", EntryKind::File)));
    assert!(Ignore_ignored(&(ig_anc), "d", EntryKind::Dir));
    assert!(Ignore_ignored(&(ig_anc), "sub/d", EntryKind::Dir));
    assert!(!(Ignore_ignored(&(ig_anc), "d", EntryKind::File)));
    assert!(Ignore_ignored(&(ig_anc), "ok", EntryKind::File));
    assert!(Ignore_ignored(&(ig_anc), "good", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_anc), "bad\\", EntryKind::Dir)));
    let mut anc_cands: Vec<String> = vec![
        "rootdir".to_owned(),
        "sub/rootdir".to_owned(),
        "anyfile".to_owned(),
        "sub/anyfile".to_owned(),
        "out_dir".to_owned(),
        "sub/out_dir".to_owned(),
        "out_file".to_owned(),
        "sub/out_file".to_owned(),
        "a/b".to_owned(),
        "x/a/b".to_owned(),
        "a/c".to_owned(),
        "x/a/c".to_owned(),
        "d".to_owned(),
        "sub/d".to_owned(),
        "ok".to_owned(),
        "good".to_owned(),
        "bad\\".to_owned(),
    ];
    let _ = check_parity(&(ig_anc), &(anc_cands));
    for i in 0..(anc_cands).len() {
        assert!(split_parity_ok(&(ig_anc), &((anc_cands)[i]), false));
        assert!(split_parity_ok(&(ig_anc), &((anc_cands)[i]), true));
    }
    let mut ig_neg: Ignore = Ignore_empty();
    Ignore_add(&mut (ig_neg), "", "*\n!{foo/,bar}\n");
    assert!(!(Ignore_ignored(&(ig_neg), "foo", EntryKind::Dir)));
    assert!(Ignore_ignored(&(ig_neg), "foo", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig_neg), "bar", EntryKind::File)));
    assert!(Ignore_ignored(&(ig_neg), "other", EntryKind::File));
    let mut g: Glob = Glob_parse("{foo/,bar}");
    assert!(Glob_matches(&(g), "foo", EntryKind::Dir));
    assert!(Glob_matches(&(g), "sub/foo", EntryKind::Dir));
    assert!(!(Glob_matches(&(g), "foo", EntryKind::File)));
    assert!(!(Glob_matches(&(g), "sub/foo", EntryKind::File)));
    assert!(Glob_matches(&(g), "bar", EntryKind::File));
    assert!(Glob_matches(&(g), "sub/bar", EntryKind::File));
    assert!(Glob_matches(&(g), "bar", EntryKind::Dir));
    let mut g_lead: Glob = Glob_parse("{/foo/,bar}");
    assert!(Glob_matches(&(g_lead), "foo", EntryKind::Dir));
    assert!(!(Glob_matches(&(g_lead), "foo", EntryKind::File)));
    assert!(!(Glob_matches(&(g_lead), "sub/foo", EntryKind::Dir)));
    assert!(Glob_matches(&(g_lead), "sub/bar", EntryKind::File));
    let mut g_outer: Glob = Glob_parse("/{foo/,bar}");
    assert!(Glob_matches(&(g_outer), "foo", EntryKind::Dir));
    assert!(!(Glob_matches(&(g_outer), "foo", EntryKind::File)));
    assert!(!(Glob_matches(&(g_outer), "sub/foo", EntryKind::Dir)));
    assert!(Glob_matches(&(g_outer), "bar", EntryKind::File));
    assert!(!(Glob_matches(&(g_outer), "sub/bar", EntryKind::File)));
    let mut g_ci: Glob = Glob_parse_case_insensitive("{Foo/,Bar}");
    assert!(Glob_matches(&(g_ci), "sub/FOO", EntryKind::Dir));
    assert!(!(Glob_matches(&(g_ci), "sub/FOO", EntryKind::File)));
    assert!(Glob_matches(&(g_ci), "sub/BAR", EntryKind::File));
    let mut g_gs: Glob = Glob_parse("**/{foo/,bar}");
    assert!(Glob_matches(&(g_gs), "foo", EntryKind::Dir));
    assert!(Glob_matches(&(g_gs), "sub/foo", EntryKind::Dir));
    assert!(!(Glob_matches(&(g_gs), "foo", EntryKind::File)));
    assert!(Glob_matches(&(g_gs), "sub/bar", EntryKind::File));
    let mut ex_list: Vec<Glob> = vec![Glob_parse("{foo/,bar}")];
    let mut sc: EntryScratch = EntryScratch_new();
    assert!(excluded(&(ex_list), "foo", EntryKind::Dir));
    assert!(!(excluded(&(ex_list), "foo", EntryKind::File)));
    assert!(excluded(&(ex_list), "sub/foo", EntryKind::Dir));
    assert!(!(excluded(&(ex_list), "sub/foo", EntryKind::File)));
    assert!(excluded(&(ex_list), "bar", EntryKind::File));
    assert!(excluded(&(ex_list), "sub/bar", EntryKind::File));
    assert!(matches!(
        exclude_verdict_entry(
            &((ex_list).as_slice()),
            b"",
            b"foo",
            EntryKind::Dir,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry(
            &((ex_list).as_slice()),
            b"",
            b"foo",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry(
            &((ex_list).as_slice()),
            b"sub",
            b"foo",
            EntryKind::Dir,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry(
            &((ex_list).as_slice()),
            b"sub",
            b"foo",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry(
            &((ex_list).as_slice()),
            b"sub",
            b"bar",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    let mut allow_list: Vec<Glob> = vec![Glob_parse("!{foo/,bar}")];
    assert!(!(allowed(&(allow_list), "foo", EntryKind::Dir)));
    assert!(allowed(&(allow_list), "foo", EntryKind::File));
    assert!(!(allowed(&(allow_list), "bar", EntryKind::File)));
    EntryScratch_reset(&mut (sc));
    assert!(
        !(allowed_entry(
            &((allow_list).as_slice()),
            b"sub",
            b"foo",
            EntryKind::Dir,
            &mut (sc)
        ))
    );
    EntryScratch_reset(&mut (sc));
    assert!(allowed_entry(
        &((allow_list).as_slice()),
        b"sub",
        b"foo",
        EntryKind::File,
        &mut (sc)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(
        !(allowed_entry(
            &((allow_list).as_slice()),
            b"sub",
            b"bar",
            EntryKind::File,
            &mut (sc)
        ))
    );
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("brace_dir_only"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "foo"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "target"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "skipd"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("{foo/,bar}\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(bytes("{target/,dist/}\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "foo/inside.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/foo")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "bar")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/bar")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "target/bin.o")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/target")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "skipd/drop.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/skipd")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "skipf")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "keep.txt")), &(bytes("x"))))?;
            let mut wo: Options = one_root(&(root));
            wo.excludes = vec![Glob_parse("{skipd/,skipf}")];
            assert!(same(
                &(files(&(wo))),
                &(vec![
                    "keep.txt".to_owned(),
                    "sub/foo".to_owned(),
                    "sub/skipd".to_owned(),
                    "sub/target".to_owned()
                ])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2314
/// expand_tilde expands bare ~ and ~/ to home and rejects empty home or ~user
#[test]
fn test_walk_tests_2314() -> Result<(), TestError> {
    assert!(matches!(
        (expand_tilde("~", "/home/alice")).as_deref(),
        Some("/home/alice")
    ));
    assert!(matches!(
        (expand_tilde("~/", "/home/alice")).as_deref(),
        Some("/home/alice")
    ));
    assert!(matches!(
        (expand_tilde("~/.gitignore", "/home/alice")).as_deref(),
        Some("/home/alice/.gitignore")
    ));
    assert!(matches!(expand_tilde("~", ""), None));
    assert!(matches!(expand_tilde("~/", ""), None));
    assert!(matches!(expand_tilde("~/.gitignore", ""), None));
    assert!(matches!(
        expand_tilde("~bob/.gitignore", "/home/alice"),
        None
    ));
    assert!(matches!(
        (expand_tilde("/abs/ignore", "")).as_deref(),
        Some("/abs/ignore")
    ));
    assert!(matches!(expand_tilde("", "/home/alice"), None));
    assert!(matches!(
        (parse_gitconfig_excludes("[core]\n\texcludesFile = ~\n", "/home/alice")).as_deref(),
        Some("/home/alice")
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:2327
/// ignore negations re-include hidden dot-entries exactly like ripgrep (hidden filter vs whitelist)
#[test]
fn test_walk_tests_2327() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("hidden_neg"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".hdir"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "visible.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".env")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".env.example")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".other_hidden")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".hdir/inside.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("*.env\n!.env.example\n")),
            ))?;
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec![".env.example".to_owned(), "visible.txt".to_owned()])
            ));
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("!.gitignore\n!.hdir/\n")),
            ))?;
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec![
                    ".gitignore".to_owned(),
                    ".hdir/inside.txt".to_owned(),
                    "visible.txt".to_owned()
                ])
            ));
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("!.hdir/inside.txt\n")),
            ))?;
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec!["visible.txt".to_owned()])
            ));
            (std_sys_Fs_write(&(std_path_join(&(root), ".git/KEYFILE")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".gitignore")), &(bytes("# key\n"))))?;
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec!["visible.txt".to_owned()])
            ));
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("!.git/\n")),
            ))?;
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec![".git/KEYFILE".to_owned(), "visible.txt".to_owned()])
            ));
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("*.env\n!.env.example\n")),
            ))?;
            let mut ni: Options = one_root(&(root));
            ni.no_ignore = true;
            assert!(same(&(files(&(ni))), &(vec!["visible.txt".to_owned()])));
            let mut hid: Options = one_root(&(root));
            hid.hidden = true;
            assert!(same(
                &(files(&(hid))),
                &(vec![
                    ".env.example".to_owned(),
                    ".gitignore".to_owned(),
                    ".hdir/inside.txt".to_owned(),
                    ".other_hidden".to_owned(),
                    "visible.txt".to_owned()
                ])
            ));
            let mut plain: String = (fresh("hidden_neg_ignore"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(plain));
            });
            (std_sys_Fs_write(&(std_path_join(&(plain), "visible.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(plain), ".env.example")), &(bytes("x"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(plain), ".ignore")),
                &(bytes("!.env.example\n")),
            ))?;
            assert!(same(
                &(files(&(one_root(&(plain))))),
                &(vec![".env.example".to_owned(), "visible.txt".to_owned()])
            ));
            (std_sys_Fs_write(&(std_path_join(&(plain), ".ignore")), &(bytes(""))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(plain), ".rgignore")),
                &(bytes("!.env.example\n")),
            ))?;
            assert!(same(
                &(files(&(one_root(&(plain))))),
                &(vec![".env.example".to_owned(), "visible.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2383
/// A14-P1-4: .git whitelisted by both Options.excludes and .gitignore !.git/ stays monotonically included
#[test]
fn test_walk_tests_2383() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("a14_p1_4_git_mono"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git/refs"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/HEAD")),
                &(bytes("ref: refs/heads/main\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/refs/main")),
                &(bytes("deadbeef\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "src.txt")), &(bytes("ok\n"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("!.git/\n")),
            ))?;
            let mut o1: Options = one_root(&(root));
            assert!(same(
                &(files(&(o1))),
                &(vec![
                    ".git/HEAD".to_owned(),
                    ".git/refs/main".to_owned(),
                    "src.txt".to_owned()
                ])
            ));
            let mut o2: Options = one_root(&(root));
            o2.excludes = vec![Glob_parse("!.git/"), Glob_parse("!.git/**")];
            assert!(same(
                &(files(&(o2))),
                &(vec![
                    ".git/HEAD".to_owned(),
                    ".git/refs/main".to_owned(),
                    "src.txt".to_owned()
                ])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2405
/// MAX_WORKERS=32 scales FdPlan across 18..32 cores and StealShared tickets
#[test]
fn test_walk_tests_2405() -> Result<(), TestError> {
    assert!((MAX_WORKERS == 32usize));
    let mut m18: FdPlan = compute_fd_plan_for(0usize, 18usize, 1024usize);
    assert!(((m18.workers == 18usize) && (m18.pin_budget == 4u32)));
    let mut m32: FdPlan = compute_fd_plan_for(0usize, 32usize, 1024usize);
    assert!(((m32.workers == 32usize) && (m32.pin_budget == 4u32)));
    let mut capped: FdPlan = compute_fd_plan_for(64usize, 64usize, 4096usize);
    assert!(((capped.workers == MAX_WORKERS) && (capped.pin_budget == 4u32)));
    let mut seeds: Vec<DirJob> = vec![
        DirJob_root("/a", 1usize, 0usize, false),
        DirJob_root("/b", 1usize, 0usize, false),
    ];
    let mut sh = StealShared_new(&mut (seeds), 2u32, 18usize, 0usize);
    assert!((StealShared_alloc_tickets(&(sh), 5u32) == 2u32));
    assert!((StealShared_alloc_tickets(&(sh), 3u32) == 7u32));
    let (ftk, rem) = StealShared_finish(sh.clone());
    assert!(((ftk == 10u32) && ((rem).len() == 2usize)));
    Ok(())
}

// pkg/walk/walk_tests.blood:2425
pub fn walk_test_env_map(mut pairs: &[(String, String)]) -> std_sys_EnvMap {
    ((std_sys_EnvMap_from_in(Bucket::Exact, pairs)).ok())
        .unwrap_or_else(|| std_sys_EnvMap_empty_in(Bucket::Exact))
}

// pkg/walk/walk_tests.blood:2429
pub fn walk_test_env_map_userprofile() -> std_sys_EnvMap {
    walk_test_env_map(&([("USERPROFILE".to_owned(), "C:/Users/Alice".to_owned())]))
}

// pkg/walk/walk_tests.blood:2439
pub fn walk_test_env_map_homebeats() -> std_sys_EnvMap {
    walk_test_env_map(
        &([
            ("HOME".to_owned(), "/home/alice".to_owned()),
            ("USERPROFILE".to_owned(), "C:/Users/Alice".to_owned()),
        ]),
    )
}

// pkg/walk/walk_tests.blood:2449
/// Windows backslash separators, drive prefixes, UNC, verbatim paths, POSIX literal safety, and USERPROFILE
#[test]
fn test_walk_tests_2449() -> Result<(), TestError> {
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"a\\b", std_path_PathFlavor::Posix)),
        b"a\\b"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"/dir/a\\b", std_path_PathFlavor::Posix)),
        b"a\\b"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo", std_path_PathFlavor::Posix)),
        b"C:foo"
    ));
    let mut px_norm: Bytes = normalize_raw_path_in(b"/tmp/a\\b/./c", std_path_PathFlavor::Posix);
    assert!(std_bytes_eq(&((px_norm).as_slice()), b"/tmp/a\\b/c"));
    let mut px_join: Bytes = join_path_bytes_in(b"/dir", b"C:foo", std_path_PathFlavor::Posix);
    assert!(std_bytes_eq(&((px_join).as_slice()), b"/dir/C:foo"));
    let mut wj1: Bytes = join_path_bytes_in(b"C:\\dir", b"sub", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj1).as_slice()), b"C:\\dir\\sub"));
    let mut wj2: Bytes = join_path_bytes_in(b"C:\\", b"sub", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj2).as_slice()), b"C:\\sub"));
    let mut wj3: Bytes = join_path_bytes_in(b"C:", b"foo", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj3).as_slice()), b"C:foo"));
    let mut wj4: Bytes = join_path_bytes_in(b"C:foo", b"bar", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj4).as_slice()), b"C:foo\\bar"));
    let mut wj5: Bytes =
        join_path_bytes_in(b"\\\\?\\C:\\dir", b"sub", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj5).as_slice()), b"\\\\?\\C:\\dir\\sub"));
    let mut wj6: Bytes = join_path_bytes_in(b"/hroot", b".gitignore", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj6).as_slice()), b"/hroot/.gitignore"));
    let mut wj7: Bytes = join_path_bytes_in(b"foo/bar", b"baz", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj7).as_slice()), b"foo/bar/baz"));
    let mut wj8: Bytes = join_path_bytes_in(b"foo\\bar", b"baz", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj8).as_slice()), b"foo\\bar\\baz"));
    let mut wj9: Bytes =
        join_path_bytes_in(b"\\\\server\\share", b"sub", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((wj9).as_slice()), b"\\\\server\\share\\sub"));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:\\Users\\Alice\\file.txt", std_path_PathFlavor::Windows)),
        b"file.txt"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:\\Users\\Alice\\", std_path_PathFlavor::Windows)),
        b"Alice"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:\\", std_path_PathFlavor::Windows)),
        b"C:\\"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:\\\\", std_path_PathFlavor::Windows)),
        b"C:\\"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"a\\b\\c", std_path_PathFlavor::Windows)),
        b"c"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(
            b"\\\\?\\C:\\Users\\Alice\\file.txt",
            std_path_PathFlavor::Windows
        )),
        b"file.txt"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"\\\\server\\share", std_path_PathFlavor::Windows)),
        b"\\\\server\\share"
    ));
    let mut n1: Bytes = normalize_raw_path_in(
        b"C:\\Users\\Alice\\..\\Bob\\.\\repo\\",
        std_path_PathFlavor::Windows,
    );
    assert!(std_bytes_eq(&((n1).as_slice()), b"C:/Users/Bob/repo"));
    let mut n2: Bytes = normalize_raw_path_in(b"C:\\..\\..\\foo", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((n2).as_slice()), b"C:/foo"));
    let mut n3: Bytes = normalize_raw_path_in(b"C:\\", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((n3).as_slice()), b"C:/"));
    let mut n4: Bytes = normalize_raw_path_in(b"a\\b\\..\\c", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((n4).as_slice()), b"a/c"));
    let mut n5: Bytes =
        normalize_raw_path_in(b"\\\\server\\share\\a\\..\\b", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((n5).as_slice()), b"//server/share/b"));
    let mut n6: Bytes =
        normalize_raw_path_in(b"//server/share/../../b", std_path_PathFlavor::Windows);
    assert!(std_bytes_eq(&((n6).as_slice()), b"//server/share/b"));
    let mut n7: Bytes = normalize_raw_path_in(
        b"\\\\?\\C:\\Users\\Alice\\repo",
        std_path_PathFlavor::Windows,
    );
    assert!(std_bytes_eq(
        &((n7).as_slice()),
        b"\\\\?\\C:\\Users\\Alice\\repo"
    ));
    let mut ancs_fwd: Vec<RawAncestor> =
        collect_ancestors_bytes_in(b"C:/Users/Alice/repo", std_path_PathFlavor::Windows);
    assert!(((ancs_fwd).len() == 2usize));
    assert!(std_bytes_eq(
        &((((ancs_fwd)[0usize]).dir).as_slice()),
        b"C:/Users/Alice"
    ));
    assert!(std_bytes_eq(
        &((((ancs_fwd)[0usize]).prefix).as_slice()),
        b"repo"
    ));
    assert!(std_bytes_eq(
        &((((ancs_fwd)[1usize]).dir).as_slice()),
        b"C:/Users"
    ));
    assert!(std_bytes_eq(
        &((((ancs_fwd)[1usize]).prefix).as_slice()),
        b"Alice/repo"
    ));
    let mut ancs_bs: Vec<RawAncestor> =
        collect_ancestors_bytes_in(b"C:\\Users\\Alice\\repo", std_path_PathFlavor::Windows);
    assert!(((ancs_bs).len() == 2usize));
    assert!(std_bytes_eq(
        &((((ancs_bs)[0usize]).dir).as_slice()),
        b"C:\\Users\\Alice"
    ));
    assert!(std_bytes_eq(
        &((((ancs_bs)[1usize]).dir).as_slice()),
        b"C:\\Users"
    ));
    assert!(
        ((collect_ancestors_bytes_in(b"C:/repo", std_path_PathFlavor::Windows)).len() == 0usize)
    );
    assert!(((collect_ancestors_bytes_in(b"C:/", std_path_PathFlavor::Windows)).len() == 0usize));
    let mut ancs_unc: Vec<RawAncestor> = collect_ancestors_bytes_in(
        b"\\\\server\\share\\repo\\sub",
        std_path_PathFlavor::Windows,
    );
    assert!(((ancs_unc).len() == 2usize));
    assert!(std_bytes_eq(
        &((((ancs_unc)[0usize]).dir).as_slice()),
        b"\\\\server\\share\\repo"
    ));
    assert!(std_bytes_eq(
        &((((ancs_unc)[1usize]).dir).as_slice()),
        b"\\\\server\\share"
    ));
    assert!(
        ((collect_ancestors_bytes_in(b"\\\\server\\share", std_path_PathFlavor::Windows)).len()
            == 0usize)
    );
    let mut ancs_unc_fwd: Vec<RawAncestor> =
        collect_ancestors_bytes_in(b"//server/share/repo/sub", std_path_PathFlavor::Windows);
    assert!(((ancs_unc_fwd).len() == 2usize));
    assert!(std_bytes_eq(
        &((((ancs_unc_fwd)[0usize]).dir).as_slice()),
        b"//server/share/repo"
    ));
    assert!(std_bytes_eq(
        &((((ancs_unc_fwd)[1usize]).dir).as_slice()),
        b"//server/share"
    ));
    let mut ancs_verb: Vec<RawAncestor> = collect_ancestors_bytes_in(
        b"\\\\?\\C:\\Users\\Alice\\repo",
        std_path_PathFlavor::Windows,
    );
    assert!(((ancs_verb).len() == 2usize));
    assert!(std_bytes_eq(
        &((((ancs_verb)[0usize]).dir).as_slice()),
        b"\\\\?\\C:\\Users\\Alice"
    ));
    assert!(std_bytes_eq(
        &((((ancs_verb)[1usize]).dir).as_slice()),
        b"\\\\?\\C:\\Users"
    ));
    let mut gd: Bytes = resolve_rel_dir_bytes_in(
        b"D:\\wt",
        "D:\\repo\\.git\\worktrees\\wt",
        std_path_PathFlavor::Windows,
    );
    assert!(std_bytes_eq(
        &((gd).as_slice()),
        b"D:/repo/.git/worktrees/wt"
    ));
    assert!(
        (if let Some(ex) = (expand_tilde_in(
            "~\\.gitignore",
            "C:/Users/Alice",
            std_path_PathFlavor::Windows
        )) && (ex == "C:/Users/Alice/.gitignore")
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        expand_tilde_in("~\\.gitignore", "/home/alice", std_path_PathFlavor::Posix),
        None
    ));
    {
        let _layers = layer("std.sys.SystemFs");
        {
            {
                let _layers = layer("WalkUserProfileEnv");
                {
                    assert!(
                        (if let Some(p1) = (resolve_global_ignore_env())
                            && (p1 == "C:/Users/Alice/.config/git/ignore")
                        {
                            true
                        } else {
                            false
                        })
                    );
                }
            };
            {
                let _layers = layer("WalkHomeBeatsProfileEnv");
                {
                    assert!(
                        (if let Some(p2) = (resolve_global_ignore_env())
                            && (p2 == "/home/alice/.config/git/ignore")
                        {
                            true
                        } else {
                            false
                        })
                    );
                }
            };
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2557
/// DirJob.child_in and excluded_bytes_in handle Windows separators, drive roots, UNC roots, and POSIX literal backslashes
#[test]
fn test_walk_tests_2557() -> Result<(), TestError> {
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    let mut posix: std_path_PathFlavor = std_path_PathFlavor::Posix;
    let mut r_drv: DirJob = DirJob_root("C:\\", 1usize, 0usize, false);
    let mut c_drv: DirJob = DirJob_child_in(
        win,
        &(r_drv),
        1u32,
        0u32,
        ("Users").as_bytes(),
        1usize,
        0usize,
        false,
    );
    assert!(std_bytes_eq(
        &(&(c_drv.path_cstr)[0usize..DirJob_full_len(&(c_drv))]),
        b"C:\\Users"
    ));
    let mut gc_drv: DirJob = DirJob_child_in(
        win,
        &(c_drv),
        2u32,
        0u32,
        ("demo").as_bytes(),
        1usize,
        0usize,
        false,
    );
    assert!(std_bytes_eq(
        &(&(gc_drv.path_cstr)[0usize..DirJob_full_len(&(gc_drv))]),
        b"C:\\Users\\demo"
    ));
    assert!(std_bytes_eq(
        &(&(gc_drv.path_cstr)[(gc_drv.rel_off as usize)..DirJob_full_len(&(gc_drv))]),
        b"Users\\demo"
    ));
    let mut jp_posix: Bytes = join_path_cstr_in(posix, &(new_cstr("/tmp/dir")), b"sub");
    assert!(std_bytes_eq(&((jp_posix).as_slice()), b"/tmp/dir/sub\0"));
    let mut jp_posix_s: Bytes = join_path_cstr_in(posix, &(new_cstr("/tmp/dir/")), b"sub");
    assert!(std_bytes_eq(&((jp_posix_s).as_slice()), b"/tmp/dir/sub\0"));
    let mut jp_win: Bytes = join_path_cstr_in(win, &(new_cstr("C:\\dir")), b"sub");
    assert!(std_bytes_eq(&((jp_win).as_slice()), b"C:\\dir\\sub\0"));
    let mut jp_win_s: Bytes = join_path_cstr_in(win, &(new_cstr("C:\\dir\\")), b"sub");
    assert!(std_bytes_eq(&((jp_win_s).as_slice()), b"C:\\dir\\sub\0"));
    let mut jp_win_f: Bytes = join_path_cstr_in(win, &(new_cstr("C:/dir/")), b"sub");
    assert!(std_bytes_eq(&((jp_win_f).as_slice()), b"C:/dir/sub\0"));
    let mut jp_win_bare: Bytes = join_path_cstr_in(win, &(new_cstr("C:")), b"sub");
    assert!(std_bytes_eq(&((jp_win_bare).as_slice()), b"C:sub\0"));
    let mut jp_win_empty: Bytes = join_path_cstr_in(win, &(new_cstr("")), b"sub");
    assert!(std_bytes_eq(&((jp_win_empty).as_slice()), b"sub\0"));
    let mut r_unc: DirJob = DirJob_root("\\\\server\\share\\", 1usize, 0usize, false);
    let mut c_unc: DirJob = DirJob_child_in(
        win,
        &(r_unc),
        1u32,
        0u32,
        ("logs").as_bytes(),
        1usize,
        0usize,
        false,
    );
    assert!(std_bytes_eq(
        &(&(c_unc.path_cstr)[0usize..DirJob_full_len(&(c_unc))]),
        b"\\\\server\\share\\logs"
    ));
    let mut r_rel: DirJob = DirJob_root("C:", 1usize, 0usize, false);
    let mut c_rel: DirJob = DirJob_child_in(
        win,
        &(r_rel),
        1u32,
        0u32,
        ("work").as_bytes(),
        1usize,
        0usize,
        false,
    );
    assert!(std_bytes_eq(
        &(&(c_rel.path_cstr)[0usize..DirJob_full_len(&(c_rel))]),
        b"C:work"
    ));
    let mut r_posix: DirJob = DirJob_root("/usr", 1usize, 0usize, false);
    let mut c_posix: DirJob = DirJob_child_in(
        posix,
        &(r_posix),
        1u32,
        0u32,
        ("bin").as_bytes(),
        1usize,
        0usize,
        false,
    );
    assert!(std_bytes_eq(
        &(&(c_posix.path_cstr)[0usize..DirJob_full_len(&(c_posix))]),
        b"/usr/bin"
    ));
    let mut globs: Vec<Glob> = vec![
        Glob_parse("sub/nested/*.tmp"),
        Glob_parse("sub/{a,b}/*.log"),
    ];
    let mut scratch: Bytes = Vec::<u8>::new();
    assert!(excluded_bytes_in(
        win,
        &(globs),
        b"sub\\nested",
        b"x.tmp",
        EntryKind::File,
        &mut (scratch)
    ));
    assert!(
        !(excluded_bytes_in(
            win,
            &(globs),
            b"sub\\other",
            b"x.tmp",
            EntryKind::File,
            &mut (scratch)
        ))
    );
    assert!(excluded_bytes_in(
        win,
        &(globs),
        b"sub\\a",
        b"app.log",
        EntryKind::File,
        &mut (scratch)
    ));
    assert!(
        !(excluded_bytes_in(
            posix,
            &(globs),
            b"sub\\nested",
            b"x.tmp",
            EntryKind::File,
            &mut (scratch)
        ))
    );
    assert!(excluded_bytes_in(
        posix,
        &(globs),
        b"sub/nested",
        b"x.tmp",
        EntryKind::File,
        &mut (scratch)
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:2607
/// nested .gitignore and MK_PATH_PREFIX rules match backslash parent_rel under Windows while keeping POSIX literal
#[test]
fn test_walk_tests_2607() -> Result<(), TestError> {
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    let mut posix: std_path_PathFlavor = std_path_PathFlavor::Posix;
    assert!((base_sub_parent_in(win, b"src", b"src\\nested", CaseMode::Sensitive) == 4usize));
    assert!(
        (base_sub_parent_in(
            win,
            b"src\\nested",
            b"src\\nested\\deep",
            CaseMode::Sensitive
        ) == 11usize)
    );
    assert!(
        (base_sub_parent_in(win, b"src/nested", b"src\\nested", CaseMode::Sensitive) == 11usize)
    );
    assert!((base_sub_parent_in(posix, b"src", b"src\\nested", CaseMode::Sensitive) == NO_SUB));
    assert!((base_sub_parent_in(posix, b"src", b"src/nested", CaseMode::Sensitive) == 4usize));
    assert!((base_sub_parent_in(win, b"src", b"SRC\\nested", CaseMode::Insensitive) == 4usize));
    assert!((base_sub_parent_in(posix, b"Sub", b"sub/nested", CaseMode::Insensitive) == 4usize));
    assert!((base_sub_parent_in(posix, b"Sub", b"sub/nested", CaseMode::Sensitive) == NO_SUB));
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", "build/out/**\n");
    Ignore_add(
        &mut (ig),
        "src",
        "*.rs\n!keep.rs\nnested/deep/**\nsub/*.log\n",
    );
    Ignore_add(&mut (ig), "src\\mod", "*.tmp\n");
    let mut es: EntryScratch = EntryScratch_new();
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"src\\nested",
            b"deep.rs",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"src\\nested",
            b"keep.rs",
            EntryKind::File,
            &mut (es)
        ),
        Some(false)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"src\\nested\\deep",
            b"file.txt",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"src\\nested\\deep\\inner",
            b"file.txt",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"build\\out",
            b"a.bin",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"build\\out\\x",
            b"a.bin",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"src\\sub",
            b"app.log",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            win,
            &(ig),
            b"src\\mod\\leaf",
            b"x.tmp",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            posix,
            &(ig),
            b"src\\nested",
            b"deep.rs",
            EntryKind::File,
            &mut (es)
        ),
        None
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            posix,
            &(ig),
            b"src\\nested\\deep",
            b"file.txt",
            EntryKind::File,
            &mut (es)
        ),
        None
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            posix,
            &(ig),
            b"build\\out",
            b"a.bin",
            EntryKind::File,
            &mut (es)
        ),
        None
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            posix,
            &(ig),
            b"src/nested",
            b"deep.rs",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(
            posix,
            &(ig),
            b"src/nested/deep",
            b"file.txt",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    let mut igm: Ignore = Ignore_empty();
    Ignore_add(
        &mut (igm),
        "",
        "**/cache/**\n**/a/b/**\n**///**\n!**/cache/keep\n*~\npre*suf\n*q*\n",
    );
    Ignore_add(&mut (igm), "sub", "**/deep/**\n");
    assert!(matches!(
        Ignore_verdict(&(igm), "cache", EntryKind::Dir),
        None
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "cache/f", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "p/cache/keep", EntryKind::File),
        Some(false)
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "p/xcache/f", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "a//b", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "a///b", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "sub/deep/f", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "other/deep/f", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "foo~", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "pre_1_suf", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igm), "aqb", EntryKind::File),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(win, &(igm), b"p\\a\\b", b"c", EntryKind::File, &mut (es)),
        Some(true)
    ));
    EntryScratch_reset(&mut (es));
    assert!(matches!(
        ignore_verdict_entry_in(posix, &(igm), b"p\\a\\b", b"c", EntryKind::File, &mut (es)),
        None
    ));
    let mut ig_anc: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig_anc),
        "anc/cache",
        BaseKind::Ancestor,
        "**/cache/**\n",
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict(&(ig_anc), "leaf.txt", EntryKind::File),
        Some(true)
    ));
    let mut igc: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (igc), CaseMode::Insensitive);
    Ignore_add(
        &mut (igc),
        "",
        "Foo*\n*Bar\nPre*Suf\n*Mid*\nBuild/Out/**\n**/Cache/**\nExact/Path.RS\n",
    );
    assert!(matches!(
        Ignore_verdict(&(igc), "fOo_1", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "xBAR", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "PRE_SUF", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "xMiDy", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "BUILD/OUT/a", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "X/CACHE/Y", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "EXACT/PATH.RS", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(igc), "other/file.txt", EntryKind::File),
        None
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:2695
/// POSIX bracket classes feed globs, ignore rules and folded --iglob alike
#[test]
fn test_walk_tests_2695() -> Result<(), TestError> {
    assert!(glob_at("[[:alpha:]]*", 0, "abc", 0, CaseMode::Sensitive));
    assert!(glob_at("[[:alpha:]]*", 0, "Z9", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:alpha:]]*", 0, "9ab", 0, CaseMode::Sensitive)));
    assert!(!(glob_at("[[:alpha:]]*", 0, "_ab", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:upper:]]*", 0, "ABC", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:upper:]]*", 0, "abc", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:lower:]]*", 0, "abc", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:lower:]]*", 0, "ABC", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:digit:]]*", 0, "7x", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:digit:]]*", 0, "x7", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:xdigit:]]*", 0, "f0", 0, CaseMode::Sensitive));
    assert!(glob_at("[[:xdigit:]]*", 0, "F9", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:xdigit:]]*", 0, "g0", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:alnum:]_]*", 0, "_x", 0, CaseMode::Sensitive));
    assert!(glob_at("[[:word:]]*", 0, "_x", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:word:]]*", 0, "-x", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:punct:]]*", 0, "-x", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:punct:]]*", 0, "ax", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:blank:]]x", 0, "\tx", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:blank:]]x", 0, "\nx", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:space:]]x", 0, "\nx", 0, CaseMode::Sensitive));
    assert!(glob_at("[[:cntrl:]]x", 0, "\tx", 0, CaseMode::Sensitive));
    assert!(glob_at("[[:print:]]x", 0, " x", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:print:]]x", 0, "\tx", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:graph:]]x", 0, "!x", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:graph:]]x", 0, " x", 0, CaseMode::Sensitive)));
    assert!(glob_at("[[:ascii:]]x", 0, "ax", 0, CaseMode::Sensitive));
    assert!(glob_at("[[:upper:]]*", 0, "abc", 0, CaseMode::Insensitive));
    assert!(glob_at("[[:lower:]]*", 0, "ABC", 0, CaseMode::Insensitive));
    assert!(!(glob_at("[![:upper:]]*", 0, "abc", 0, CaseMode::Insensitive)));
    assert!(glob_at("[![:digit:]]*", 0, "abc", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[![:digit:]]*", 0, "1bc", 0, CaseMode::Sensitive)));
    assert!(glob_at("[^[:space:]]*", 0, "abc", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[^[:space:]]*", 0, " abc", 0, CaseMode::Sensitive)));
    assert!(glob_at("[a[:digit:]]*", 0, "a9", 0, CaseMode::Sensitive));
    assert!(glob_at("[a[:digit:]]*", 0, "9a", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[a[:digit:]]*", 0, "bb", 0, CaseMode::Sensitive)));
    assert!(glob_at(
        "[[:alpha:][:digit:]]*",
        0,
        "7z",
        0,
        CaseMode::Sensitive
    ));
    assert!(glob_at("[[:alpha:]]x", 0, "ax", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:alpha:]]x", 0, "a]", 0, CaseMode::Sensitive)));
    assert!(glob_at("[x[a]", 0, "[", 0, CaseMode::Sensitive));
    assert!(!(glob_at("[[:punct:]]x", 0, "/x", 0, CaseMode::Sensitive)));
    assert!(glob_at(
        "src/[[:upper:]]*",
        0,
        "src/Main.blood",
        0,
        CaseMode::Sensitive
    ));
    assert!(
        !(glob_at(
            "src/[[:upper:]]*",
            0,
            "src/main.blood",
            0,
            CaseMode::Sensitive
        ))
    );
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", "[[:upper:]]*\n!Keep.txt\n");
    assert!(Ignore_ignored(&(ig), "ABC.txt", EntryKind::File));
    assert!(Ignore_ignored(&(ig), "B.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig), "abc.txt", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "1.txt", EntryKind::File)));
    assert!(!(Ignore_ignored(&(ig), "Keep.txt", EntryKind::File)));
    let mut ig2: Ignore = Ignore_empty();
    Ignore_add(&mut (ig2), "", "[![:digit:]]*\n");
    assert!(Ignore_ignored(&(ig2), "abc.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(ig2), "1.txt", EntryKind::File)));
    let mut g: Vec<Glob> = vec![Glob_parse("[[:alpha:]]*")];
    assert!(allowed(&(g), "abc.txt", EntryKind::File));
    assert!(!(allowed(&(g), "1.txt", EntryKind::File)));
    let mut g_fold: Vec<Glob> = vec![Glob_parse_case_insensitive("[[:upper:]]*")];
    assert!(allowed(&(g_fold), "abc.txt", EntryKind::File));
    assert!(allowed(&(g_fold), "ABC.txt", EntryKind::File));
    assert!(!(allowed(&(g_fold), "1.txt", EntryKind::File)));
    Ok(())
}

// pkg/walk/walk_tests.blood:2770
/// a directory named .ignore, .gitignore or .rgignore is walked quietly as plain directories
#[test]
fn test_walk_tests_2770() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("ignoredirs"))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".ignore"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".gitignore"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".rgignore"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".ignore/kept.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "ok.txt")), &(bytes("x"))))?;
            let mut opts: Options = one_root(&(root));
            opts.hidden = true;
            let mut w: Walk = Walk_new(&(opts));
            let mut got: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!((got).contains(&(".ignore/kept.txt".to_owned())));
            assert!((got).contains(&("ok.txt".to_owned())));
            assert!(
                (if let None = (w.bad.clone())
                    && ((w.errors).len() == 0usize)
                {
                    true
                } else {
                    false
                })
            );
            (std_sys_Fs_remove_tree(&(root)))?;
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2799
pub fn count_prefix(mut rels: &Vec<String>, mut prefix: &str) -> usize {
    let mut n: usize = 0usize;
    for r in (*rels).iter().cloned() {
        if (r).starts_with(prefix) {
            n += 1usize;
        };
    }
    n
}

// pkg/walk/walk_tests.blood:2805
/// granular ignore options drop exactly one source each: dot files, global, .git/info/exclude
#[test]
fn test_walk_tests_2805() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("granular_ignore"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git/info"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("git.txt\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/info/exclude")),
                &(bytes("excluded.txt\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(bytes("dotignore.txt\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".rgignore")),
                &(bytes("rgignore.txt\n")),
            ))?;
            let mut global: String = format!("{}-global", root);
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove(&(global)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            (std_sys_Fs_write(&(global), &(bytes("global.txt\n"))))?;
            for n in ([
                "git.txt".to_owned(),
                "excluded.txt".to_owned(),
                "dotignore.txt".to_owned(),
                "rgignore.txt".to_owned(),
                "global.txt".to_owned(),
                "keep.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(root), &(n))), &(bytes("x"))))?;
            }
            let mut base: Options = one_root(&(root));
            base.global_ignore = Some((global).to_owned());
            assert!(same(
                &(files(&((base).clone()))),
                &(vec!["keep.txt".to_owned()])
            ));
            let mut no_dot: Options = (base).clone();
            no_dot.ignore.no_ignore_dot = true;
            assert!(same(
                &(files(&(no_dot))),
                &(vec![
                    "dotignore.txt".to_owned(),
                    "keep.txt".to_owned(),
                    "rgignore.txt".to_owned()
                ])
            ));
            let mut no_excl: Options = (base).clone();
            no_excl.ignore.no_ignore_exclude = true;
            assert!(same(
                &(files(&(no_excl))),
                &(vec!["excluded.txt".to_owned(), "keep.txt".to_owned()])
            ));
            let mut no_global: Options = (base).clone();
            no_global.ignore.no_ignore_global = true;
            assert!(same(
                &(files(&(no_global))),
                &(vec!["global.txt".to_owned(), "keep.txt".to_owned()])
            ));
            let mut no_dot_all: Options = (no_dot).clone();
            no_dot_all.ignore.no_ignore_exclude = true;
            no_dot_all.ignore.no_ignore_global = true;
            assert!(same(
                &(files(&(no_dot_all))),
                &(vec![
                    "dotignore.txt".to_owned(),
                    "excluded.txt".to_owned(),
                    "global.txt".to_owned(),
                    "keep.txt".to_owned(),
                    "rgignore.txt".to_owned()
                ])
            ));
            let mut loose: String = (fresh("granular_require_git"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(loose));
            });
            (std_sys_Fs_write(
                &(std_path_join(&(loose), ".gitignore")),
                &(bytes("loose.txt\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(loose), "loose.txt")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(loose), "keep.txt")), &(bytes("x"))))?;
            let mut no_git: Options = one_root(&(loose));
            no_git.gitignore = GitIgnorePolicy::Always;
            assert!(same(&(files(&(no_git))), &(vec!["keep.txt".to_owned()])));
            let mut require_git: Options = one_root(&(loose));
            assert!(same(
                &(files(&(require_git))),
                &(vec!["keep.txt".to_owned(), "loose.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2859
/// ignore_file_case_insensitive folds every ignore rule while the default stays case-sensitive
#[test]
fn test_walk_tests_2859() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("fold_ignore"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("*.TXT\nSub/*.LOG\n")),
            ))?;
            for n in ([
                "lower.txt".to_owned(),
                "upper.TXT".to_owned(),
                "keep.md".to_owned(),
                "sub/a.log".to_owned(),
                "sub/B.LOG".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_Fs_write(&(std_path_join(&(root), &(n))), &(bytes("x"))))?;
            }
            assert!(same(
                &(files(&(one_root(&(root))))),
                &(vec![
                    "keep.md".to_owned(),
                    "lower.txt".to_owned(),
                    "sub/B.LOG".to_owned(),
                    "sub/a.log".to_owned()
                ])
            ));
            let mut folded: Options = one_root(&(root));
            folded.ignore.ignore_file_case_insensitive = true;
            assert!(same(&(files(&(folded))), &(vec!["keep.md".to_owned()])));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2880
/// ignore_file_case_insensitive never rewrites entry paths: case survives a folded rule scan
#[test]
fn test_walk_tests_2880() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("fold_rel_case"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "Sub"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(bytes("other/foo.txt\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "Sub/Keep.MD")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "Sub/other.txt")), &(bytes("x"))))?;
            let mut folded: Options = one_root(&(root));
            folded.ignore.ignore_file_case_insensitive = true;
            assert!(same(
                &(files(&(folded))),
                &(vec!["Sub/Keep.MD".to_owned(), "Sub/other.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:2900
/// ignore_file_case_insensitive keeps bracket classes intact: [[:upper:]] and [A-_] match either case
#[test]
fn test_walk_tests_2900() -> Result<(), TestError> {
    let mut upper: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (upper), CaseMode::Insensitive);
    Ignore_add(&mut (upper), "", "[[:upper:]]*\n");
    assert!(Ignore_ignored(&(upper), "ABC.txt", EntryKind::File));
    assert!(Ignore_ignored(&(upper), "abc.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(upper), "1.txt", EntryKind::File)));
    let mut range: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (range), CaseMode::Insensitive);
    Ignore_add(&mut (range), "", "[A-_]*\n");
    assert!(Ignore_ignored(&(range), "ABC.txt", EntryKind::File));
    assert!(Ignore_ignored(&(range), "abc.txt", EntryKind::File));
    assert!(Ignore_ignored(&(range), "_note.md", EntryKind::File));
    assert!(!(Ignore_ignored(&(range), "1.txt", EntryKind::File)));
    let mut plain: Ignore = Ignore_empty();
    Ignore_add(&mut (plain), "", "[[:upper:]]*\n[A-_]*\n");
    assert!(Ignore_ignored(&(plain), "ABC.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(plain), "abc.txt", EntryKind::File)));
    Ok(())
}

// pkg/walk/walk_tests.blood:2925
/// ignore_file_case_insensitive: **/ leaf prefixes and folded bases match the linear oracle
#[test]
fn test_walk_tests_2925() -> Result<(), TestError> {
    let mut star_paths: Vec<String> = vec![
        "foo.txt".to_owned(),
        "FOO.txt".to_owned(),
        "x/y/Foo.md".to_owned(),
        "deep/a/b/FOO".to_owned(),
        "bar.txt".to_owned(),
        "abc".to_owned(),
        "ABC".to_owned(),
        "sub/Abc".to_owned(),
        "1.txt".to_owned(),
        "a.log".to_owned(),
        "A.LOG".to_owned(),
        "d/b/zzLog".to_owned(),
        "a.txt".to_owned(),
        "x.tar.gz".to_owned(),
        "X.TAR.GZ".to_owned(),
        "d/e/y.Tar.Gz".to_owned(),
        "plain.gz".to_owned(),
    ];
    let mut p_foo: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (p_foo), CaseMode::Insensitive);
    Ignore_add(&mut (p_foo), "", "**/FOO*\n");
    assert!(
        (Ignore_ignored(&(p_foo), "foo.txt", EntryKind::File)
            && Ignore_ignored(&(p_foo), "x/y/Foo.md", EntryKind::File))
    );
    assert!(Ignore_ignored(&(p_foo), "deep/a/b/FOO", EntryKind::File));
    assert!(!(Ignore_ignored(&(p_foo), "bar.txt", EntryKind::File)));
    let mut p_upper: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (p_upper), CaseMode::Insensitive);
    Ignore_add(&mut (p_upper), "", "**/[[:upper:]]*\n");
    assert!(
        (Ignore_ignored(&(p_upper), "abc.txt", EntryKind::File)
            && Ignore_ignored(&(p_upper), "sub/ABC", EntryKind::File))
    );
    assert!(!(Ignore_ignored(&(p_upper), "1.txt", EntryKind::File)));
    let mut p_log: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (p_log), CaseMode::Insensitive);
    Ignore_add(&mut (p_log), "", "**/*LOG\n");
    assert!(
        (Ignore_ignored(&(p_log), "a.log", EntryKind::File)
            && Ignore_ignored(&(p_log), "d/b/zzLog", EntryKind::File))
    );
    assert!(!(Ignore_ignored(&(p_log), "a.txt", EntryKind::File)));
    let mut p_tar: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (p_tar), CaseMode::Insensitive);
    Ignore_add(&mut (p_tar), "", "**/*.tar.gz\n");
    assert!(
        (Ignore_ignored(&(p_tar), "x.tar.gz", EntryKind::File)
            && Ignore_ignored(&(p_tar), "d/e/y.Tar.Gz", EntryKind::File))
    );
    assert!(!(Ignore_ignored(&(p_tar), "plain.gz", EntryKind::File)));
    let mut star: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (star), CaseMode::Insensitive);
    Ignore_add(
        &mut (star),
        "",
        "**/FOO*\n**/[[:upper:]]*\n**/*LOG\n**/*.tar.gz\n",
    );
    let _ = check_parity(&(star), &((star_paths).as_slice()));
    assert!(
        ((Ignore_ignored(&(star), "x/y/Foo.md", EntryKind::File)
            && Ignore_ignored(&(star), "a.log", EntryKind::File))
            && Ignore_ignored(&(star), "x.tar.gz", EntryKind::File))
    );
    assert!(!(Ignore_ignored(&(star), "1.txt", EntryKind::File)));
    let mut base_ig: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (base_ig), CaseMode::Insensitive);
    Ignore_add(&mut (base_ig), "Sub", "*.txt\n");
    let mut base_paths: Vec<String> = vec![
        "sub/a.txt".to_owned(),
        "Sub/A.TXT".to_owned(),
        "sub/deep/b.txt".to_owned(),
        "sub/a.md".to_owned(),
        "other/c.txt".to_owned(),
    ];
    let _ = check_parity(&(base_ig), &((base_paths).as_slice()));
    assert!(Ignore_ignored(&(base_ig), "sub/a.txt", EntryKind::File));
    assert!(Ignore_ignored(&(base_ig), "Sub/A.TXT", EntryKind::File));
    assert!(!(Ignore_ignored(&(base_ig), "sub/a.md", EntryKind::File)));
    assert!(!(Ignore_ignored(&(base_ig), "other/c.txt", EntryKind::File)));
    let mut es: EntryScratch = EntryScratch_new();
    assert!(matches!(
        ignore_verdict_entry(&(base_ig), b"sub", b"a.txt", EntryKind::File, &mut (es)),
        Some(true)
    ));
    assert!(matches!(
        ignore_verdict_entry(
            &(base_ig),
            b"sub/deep",
            b"b.txt",
            EntryKind::File,
            &mut (es)
        ),
        Some(true)
    ));
    assert!(matches!(
        ignore_verdict_entry(&(base_ig), b"sub", b"a.md", EntryKind::File, &mut (es)),
        None
    ));
    let mut plain: Ignore = Ignore_empty();
    Ignore_add(&mut (plain), "Sub", "*.txt\n");
    Ignore_add(&mut (plain), "", "**/FOO*\n");
    let mut plain_paths: Vec<String> = vec![
        "sub/a.txt".to_owned(),
        "Sub/a.txt".to_owned(),
        "foo.txt".to_owned(),
        "FOO.txt".to_owned(),
    ];
    let _ = check_parity(&(plain), &((plain_paths).as_slice()));
    assert!(!(Ignore_ignored(&(plain), "sub/a.txt", EntryKind::File)));
    assert!(Ignore_ignored(&(plain), "Sub/a.txt", EntryKind::File));
    assert!(!(Ignore_ignored(&(plain), "foo.txt", EntryKind::File)));
    assert!(Ignore_ignored(&(plain), "FOO.txt", EntryKind::File));
    Ok(())
}

// pkg/walk/walk_tests.blood:2996
/// ignore_file_case_insensitive folds .git/info/exclude and the global gitignore through Walk
#[test]
fn test_walk_tests_2996() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut root: String = (fresh("fold_exclude"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            let mut global: String = (fresh("fold_global_ignore"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(global));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git/info"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/info/exclude")),
                &(bytes("BUILD.LOG\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(global), "ignore")),
                &(bytes("GLOBAL.TMP\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "build.log")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "global.tmp")), &(bytes("x"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "keep.txt")), &(bytes("x"))))?;
            let mut plain: Options = one_root(&(root));
            plain.global_ignore = Some(std_path_join(&(global), "ignore"));
            assert!(same(
                &(files(&(plain))),
                &(vec![
                    "build.log".to_owned(),
                    "global.tmp".to_owned(),
                    "keep.txt".to_owned()
                ])
            ));
            let mut folded: Options = one_root(&(root));
            folded.global_ignore = Some(std_path_join(&(global), "ignore"));
            folded.ignore.ignore_file_case_insensitive = true;
            assert!(same(&(files(&(folded))), &(vec!["keep.txt".to_owned()])));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3021
/// an explicit non-regular root operand is yielded, matching rg --files /dev/null
#[test]
fn test_walk_tests_3021() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs");
        {
            let mut present: bool = (std_sys_Fs_exists("/dev/null"))?;
            if !(present) {
                return Ok(());
            };
            let mut w: Walk = Walk_new(&(one_root("/dev/null")));
            let mut seen: usize = 0usize;
            {
                loop {
                    match Walk_next(&mut (w)) {
                        Some(e) => {
                            seen += 1usize;
                            assert!(
                                ((!(matches!(e.kind, std_sys_FileKind::Dir))
                                    && (e.rel.len() == 0usize))
                                    && (e.name == "null"))
                            );
                        }
                        None => break,
                    };
                }
            };
            assert!((seen == 1usize));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3041
/// Darwin's bulk listing names every entry from the kernel record and keeps S_IFMT whole
#[test]
fn test_walk_tests_3041() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.FdAtSys,walk.DarwinBulkSys,std.os.Libc");
        {
            let mut root: String = (fresh("bulk-meta"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_write(&(std_path_join(&(root), "a.bin")), &(bytes("12345"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "sub/inner.txt")), &(bytes("x"))))?;
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut cfg: RawListConfig = RawListConfig {
                sort_entries: true,
                want_meta: true,
                scan_ignore_dots: true,
                files_and_dirs_only: false,
                drop_hidden: false,
                drop_hidden_dirs: false,
                nul_terminate: false,
                filter_files: false,
                follow: false,
            };
            let mut names: Bytes = Vec::<u8>::new();
            let mut items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
            let mut dent: Bytes = (RAW_BULK_CHUNK).zeroed();
            let _ = (list_dir_raw(
                &(dir),
                cfg,
                &(|_leaf| true),
                &mut (dent),
                &mut (names),
                &mut (items),
            ))?;
            let mut saw_file: bool = false;
            let mut saw_dir: bool = false;
            for i in 0..(items).len() {
                let mut it: RawDirItem = (items)[i];
                let mut leaf: &[u8] =
                    (&(names)[(it.off as usize)..((it.off as usize) + (it.len as usize))]);
                if std_bytes_eq(leaf, b"a.bin") {
                    saw_file = true;
                    assert!(matches!(it.kind, std_sys_FileKind::File));
                    if (std_os_target_os() == 1u8) {
                        assert!(
                            ((it.meta.present && (it.meta.size == 5usize))
                                && (it.meta.mtime_ns != 0i64))
                        );
                        assert!(((it.meta.mode & 0xF000u16) == 0x8000u16));
                    };
                } else if std_bytes_eq(leaf, b"sub") {
                    saw_dir = true;
                    assert!(matches!(it.kind, std_sys_FileKind::Dir));
                    if (std_os_target_os() == 1u8) {
                        assert!((it.meta.present && ((it.meta.mode & 0xF000u16) == 0x4000u16)));
                    };
                };
            }
            assert!((saw_file && saw_dir));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3084
/// DigBank reuses a freed slot, and a zero-ref publish parks nothing
#[test]
fn test_walk_tests_3084() -> Result<(), TestError> {
    let mut bank: DigBank = DigBank_new();
    let mut root: DirIgnore = DirIgnore_root(false);
    let mut a: usize = DigBank_publish(&mut (bank), DirIgnore_clone_state(&(root)), 1usize);
    assert!((DigBank_live_slots(&(bank)) == 1usize));
    let mut got: DirIgnore = DigBank_take(&mut (bank), a);
    assert!(((DigBank_live_slots(&(bank)) == 0usize) && !(DirIgnore_has_rules(&(got)))));
    let mut b: usize = DigBank_publish(&mut (bank), DirIgnore_clone_state(&(root)), 1usize);
    assert!(((b != a) && !(DirIgnore_has_rules(&(DigBank_snapshot(&(bank), a))))));
    DigBank_release(&mut (bank), b);
    assert!((DigBank_live_slots(&(bank)) == 0usize));
    let mut shared: usize = DigBank_publish(&mut (bank), DirIgnore_root(true), 2usize);
    assert!(
        ((DigBank_take(&mut (bank), shared)).in_repo && (DigBank_live_slots(&(bank)) == 1usize))
    );
    assert!(
        (((DigBank_take(&mut (bank), shared)).in_repo && (DigBank_live_slots(&(bank)) == 0usize))
            && !((DigBank_take(&mut (bank), shared)).in_repo))
    );
    let mut mx: std_sync_Mutex<DigBank> = std_sync_Mutex_new(DigBank_new());
    let mut none: usize = publish_dig(&(mx), DirIgnore_clone_state(&(root)), 0usize);
    assert!((none == 0usize));
    let mut empty: DigBank = std_sync_Mutex_into_inner(mx.clone());
    assert!((DigBank_live_slots(&(empty)) == 0usize));
    Ok(())
}

// pkg/walk/walk_tests.blood:3108
pub fn build_hidden_tag_memfs() -> std_test_MemFs {
    match (|| -> Result<_, IoError> {
        Ok({
            let mut fs: std_test_MemFs = std_test_MemFs_new();
            (std_test_MemFs_make_dir_all(&mut (fs), "/repo/.git".to_owned()))?;
            (std_test_MemFs_make_dir_all(&mut (fs), "/repo/hdir".to_owned()))?;
            (std_test_MemFs_write(&mut (fs), "/repo/.gitignore".to_owned(), bytes("*.log\n")))?;
            (std_test_MemFs_write(&mut (fs), "/repo/plain.txt".to_owned(), bytes("x")))?;
            (std_test_MemFs_write(&mut (fs), "/repo/secret.txt".to_owned(), bytes("x")))?;
            (std_test_MemFs_write(&mut (fs), "/repo/ign_secret.log".to_owned(), bytes("x")))?;
            (std_test_MemFs_write(&mut (fs), "/repo/hdir/inside.txt".to_owned(), bytes("x")))?;
            fs.clone()
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => std_test_MemFs_new(),
    }
}

// pkg/walk/walk_tests.blood:3187
/// Walk honors DirEntry.hidden (hides by default, shows with hidden=true while respecting .gitignore, keeps explicit root)
#[test]
fn test_walk_tests_3187() -> Result<(), TestError> {
    {
        let _layers = layer("HiddenTagFs");
        {
            assert!(same(
                &(files(&(one_root("/repo")))),
                &(vec!["plain.txt".to_owned()])
            ));
            let mut no_ig: Options = one_root("/repo");
            no_ig.no_ignore = true;
            assert!(same(&(files(&(no_ig))), &(vec!["plain.txt".to_owned()])));
            let mut with_h: Options = one_root("/repo");
            with_h.hidden = true;
            assert!(same(
                &(files(&(with_h))),
                &(vec![
                    ".gitignore".to_owned(),
                    "hdir/inside.txt".to_owned(),
                    "plain.txt".to_owned(),
                    "secret.txt".to_owned()
                ])
            ));
            let mut with_hi: Options = one_root("/repo");
            with_hi.hidden = true;
            with_hi.no_ignore = true;
            assert!(same(
                &(files(&(with_hi))),
                &(vec![
                    ".gitignore".to_owned(),
                    "hdir/inside.txt".to_owned(),
                    "ign_secret.log".to_owned(),
                    "plain.txt".to_owned(),
                    "secret.txt".to_owned()
                ])
            ));
            assert!(same(
                &(files(&(one_root("/repo/hdir")))),
                &(vec!["inside.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3209
/// Unicode: lower_ascii_str folds only ASCII and a folded stack indexes UTF-8 rule keys
#[test]
fn test_walk_tests_3209() -> Result<(), TestError> {
    assert!((lower_ascii_str("CAFÉ/Ünïcode/A-Bc.TXT") == "cafÉ/Ünïcode/a-bc.txt"));
    assert!((lower_ascii_str("日本語/🔥/café") == "日本語/🔥/café"));
    assert!((lower_ascii_str("MiXeD") == "mixed"));
    assert!((lower_ascii_str("") == ""));
    let mut ig: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (ig), CaseMode::Insensitive);
    let mut rules: Vec<u8> = bytes("日本語/café.TXT\n!keep🔥.TXT\n");
    Ignore_add_bytes_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        &((rules).as_slice()),
        Tier::Gitignore,
    );
    assert!(Ignore_has_any_rules(&(ig)));
    let mut hit: Vec<u8> = bytes("日本語/café.txt");
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((hit).as_slice()), EntryKind::File),
        Some(true)
    ));
    let mut kept: Vec<u8> = bytes("keep🔥.txt");
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((kept).as_slice()), EntryKind::File),
        Some(false)
    ));
    let mut other: Vec<u8> = bytes("plain.txt");
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((other).as_slice()), EntryKind::File),
        None
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:3231
/// ignore files skip FIFOs, /dev/zero symlinks, and oversized files without hanging or OOM while still following valid symlinks
#[test]
fn test_walk_tests_3231() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemProcess,std.os.Libc,DarwinBulkSys",
        );
        {
            let mut td: std_test_TempDir =
                (std_test_TempDir_with_prefix("walk-ignore-hostile".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            let mut fifo_dir: String = std_path_join(&(root), "fifo_case");
            (std_sys_Fs_make_dir_all(&((fifo_dir).to_owned())))?;
            (std_sys_write_text(&(std_path_join(&(fifo_dir), "keep.c")), "int a;\n"))?;
            for name in ([
                ".gitignore".to_owned(),
                ".ignore".to_owned(),
                ".rgignore".to_owned(),
                ".fdignore".to_owned(),
            ])
            .iter()
            .cloned()
            {
                let mut cmd = std_sys_command("mkfifo");
                std_sys_arg(&mut (cmd), &(std_path_join(&(fifo_dir), &(name))));
                let _ = (std_sys_Process_run(cmd))?;
            }
            let mut wo_fifo: Options = one_root(&((fifo_dir).to_owned()));
            wo_fifo.gitignore = GitIgnorePolicy::Always;
            assert!(same(&(files(&(wo_fifo))), &(vec!["keep.c".to_owned()])));
            let mut rw_fifo: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&((fifo_dir).to_owned()))],
                    gitignore: GitIgnorePolicy::Always,
                    tool: ToolIgnore::Rgignore,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            let mut got_fifo: Vec<String> = vec![];
            {
                loop {
                    match RawWalk_next(&mut (rw_fifo)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got_fifo).push(lossy_path_bytes(&((e.rel).as_slice())));
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!(same(&(got_fifo), &(vec!["keep.c".to_owned()])));
            assert!(matches!(
                read_ignore_file_fs(&(std_path_join(&(fifo_dir), ".gitignore"))),
                IgnoreRead::Skipped
            ));
            assert!(matches!(
                (read_ignore_path_bytes((std_path_join(&(fifo_dir), ".gitignore")).as_bytes()))?,
                None
            ));
            let mut zero_dir: String = std_path_join(&(root), "zero_case");
            (std_sys_Fs_make_dir_all(&((zero_dir).to_owned())))?;
            (std_sys_write_text(&(std_path_join(&(zero_dir), "keep.c")), "int b;\n"))?;
            let mut ln_zero = std_sys_command("ln");
            std_sys_arg(&mut (ln_zero), "-s");
            std_sys_arg(&mut (ln_zero), "/dev/zero");
            std_sys_arg(&mut (ln_zero), &(std_path_join(&(zero_dir), ".gitignore")));
            let _ = (std_sys_Process_run(ln_zero))?;
            let mut wo_zero: Options = one_root(&((zero_dir).to_owned()));
            wo_zero.gitignore = GitIgnorePolicy::Always;
            assert!(same(&(files(&(wo_zero))), &(vec!["keep.c".to_owned()])));
            let mut rw_zero: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&((zero_dir).to_owned()))],
                    gitignore: GitIgnorePolicy::Always,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            let mut got_zero: Vec<String> = vec![];
            {
                loop {
                    match RawWalk_next(&mut (rw_zero)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got_zero).push(lossy_path_bytes(&((e.rel).as_slice())));
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!(same(&(got_zero), &(vec!["keep.c".to_owned()])));
            assert!(matches!(
                read_ignore_file_fs(&(std_path_join(&(zero_dir), ".gitignore"))),
                IgnoreRead::Skipped
            ));
            assert!(matches!(
                (read_ignore_path_bytes((std_path_join(&(zero_dir), ".gitignore")).as_bytes()))?,
                None
            ));
            let mut big_dir: String = std_path_join(&(root), "big_case");
            (std_sys_Fs_make_dir_all(&((big_dir).to_owned())))?;
            (std_sys_write_text(&(std_path_join(&(big_dir), "keep.c")), "int c;\n"))?;
            let mut big_ig: String = std_path_join(&(big_dir), ".gitignore");
            {
                let mut bfd: std_os_Fd =
                    (std_sys_Fs_open(&((big_ig).to_owned()), std_sys_OpenHow::Truncate))?;
                defer!({
                    let _ = std_sys_Fs_close(bfd.clone());
                });
                (std_sys_Fs_truncate(bfd.clone(), (MAX_IGNORE_FILE_BYTES + 4096usize)))?;
            };
            assert!(matches!(
                read_ignore_file_fs(&((big_ig).to_owned())),
                IgnoreRead::Skipped
            ));
            assert!(matches!(
                (read_ignore_path_bytes((big_ig).as_bytes()))?,
                None
            ));
            let mut wo_big: Options = one_root(&(big_dir));
            wo_big.gitignore = GitIgnorePolicy::Always;
            assert!(same(&(files(&(wo_big))), &(vec!["keep.c".to_owned()])));
            let mut sym_dir: String = std_path_join(&(root), "sym_case");
            (std_sys_Fs_make_dir_all(&((sym_dir).to_owned())))?;
            let mut shared_ig: String = std_path_join(&(root), "shared.gitignore");
            (std_sys_write_text(&((shared_ig).to_owned()), "*.log\n"))?;
            (std_sys_write_text(&(std_path_join(&(sym_dir), "keep.c")), "int d;\n"))?;
            (std_sys_write_text(&(std_path_join(&(sym_dir), "drop.log")), "skip\n"))?;
            let mut ln_ok = std_sys_command("ln");
            std_sys_arg(&mut (ln_ok), "-s");
            std_sys_arg(&mut (ln_ok), &(shared_ig));
            std_sys_arg(&mut (ln_ok), &(std_path_join(&(sym_dir), ".gitignore")));
            let _ = (std_sys_Process_run(ln_ok))?;
            let mut wo_sym: Options = one_root(&((sym_dir).to_owned()));
            wo_sym.gitignore = GitIgnorePolicy::Always;
            assert!(same(&(files(&(wo_sym))), &(vec!["keep.c".to_owned()])));
            let mut rw_sym: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(sym_dir))],
                    gitignore: GitIgnorePolicy::Always,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            let mut got_sym: Vec<String> = vec![];
            {
                loop {
                    match RawWalk_next(&mut (rw_sym)) {
                        Some(e) => {
                            if let std_sys_FileKind::File = (e.kind) {
                                (got_sym).push(lossy_path_bytes(&((e.rel).as_slice())));
                            }
                        }
                        None => break,
                    };
                }
            };
            assert!(same(&(got_sym), &(vec!["keep.c".to_owned()])));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3336
/// later UTF-8 rules outrank earlier raw non-UTF-8 rules in the same tier
#[test]
fn test_walk_tests_3336() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    let mut rules: Bytes = Vec::<u8>::new();
    (rules).extend_from_slice(("a").as_bytes());
    (rules).push(0xe9u8);
    (rules).extend_from_slice((".txt\n").as_bytes());
    (rules).extend_from_slice(("caf").as_bytes());
    (rules).push(0xe9u8);
    (rules).extend_from_slice((".txt\n").as_bytes());
    (rules).extend_from_slice(("!*.txt\n").as_bytes());
    Ignore_add_bytes_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        &((rules).as_slice()),
        Tier::Gitignore,
    );
    let mut cafe: Bytes = Vec::<u8>::new();
    (cafe).extend_from_slice(("caf").as_bytes());
    (cafe).push(0xe9u8);
    (cafe).extend_from_slice((".txt").as_bytes());
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((cafe).as_slice()), EntryKind::File),
        Some(false)
    ));
    let mut sc: EntryScratch = EntryScratch_new();
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"", &((cafe).as_slice()), EntryKind::File, &mut (sc)),
        Some(false)
    ));
    let mut mark: (usize, usize) = Ignore_mark(&(ig));
    let mut later_raw: Bytes = Vec::<u8>::new();
    (later_raw).extend_from_slice(("caf").as_bytes());
    (later_raw).push(0xe9u8);
    (later_raw).extend_from_slice((".txt\n").as_bytes());
    Ignore_add_bytes_tiered(
        &mut (ig),
        "",
        BaseKind::UnderRoot,
        &((later_raw).as_slice()),
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((cafe).as_slice()), EntryKind::File),
        Some(true)
    ));
    Ignore_add_tiered(
        &mut (ig),
        "sub",
        BaseKind::UnderRoot,
        "!*\n",
        Tier::Gitignore,
    );
    let mut sub_cafe: Bytes = Vec::<u8>::new();
    (sub_cafe).extend_from_slice(("sub/caf").as_bytes());
    (sub_cafe).push(0xe9u8);
    (sub_cafe).extend_from_slice((".txt").as_bytes());
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((sub_cafe).as_slice()), EntryKind::File),
        Some(false)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"sub",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    Ignore_rewind(&mut (ig), mark);
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((cafe).as_slice()), EntryKind::File),
        Some(false)
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:3370
pub fn collect_raw_files(mut w: &mut RawWalk) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    while let Some(e) = (RawWalk_next(&mut (*w))) {
        if let std_sys_FileKind::File = (e.kind) {
            (out).push(lossy_path_bytes(&((e.rel).as_slice())));
        };
    }
    out.clone()
}

// pkg/walk/walk_tests.blood:3378
/// WalkCfg defaults tool to Rgignore and RawWalk honors RawOptions.tool without sync_tool
#[test]
fn test_walk_tests_3378() -> Result<(), TestError> {
    let mut default_cfg = WalkCfg {
        hidden: false,
        no_ignore: false,
        max_depth: None,
        enter_git: false,
        tool: ToolIgnore::Rgignore,
    };
    assert!(matches!(default_cfg.tool, ToolIgnore::Rgignore));
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,DarwinBulkSys");
        {
            let mut td = (std_test_TempDir_with_prefix("walk-tool-cfg".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root = std_test_TempDir_path(td.clone());
            (std_sys_write_text(&(std_path_join(&(root), ".gitignore")), "*.log\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "a.log")), "x"))?;
            (std_sys_write_text(&(std_path_join(&(root), ".hidden.log")), "x"))?;
            (std_sys_write_text(&(std_path_join(&(root), "keep.txt")), "x"))?;
            let mut rg_opts = RawOptions {
                roots: vec![raw_bytes_from_str(&(root))],
                gitignore: GitIgnorePolicy::Always,
                excludes: vec![Glob_parse("!*.log")],
                sorted: true,
                hidden: false,
                no_ignore: false,
                max_depth: None,
                enter_git: false,
                global_ignore: None,
                tool: ToolIgnore::Rgignore,
                ignore: IgnoreOptions_default(),
                one_file_system: false,
            };
            let mut rw_rg = RawWalk_new(&(rg_opts));
            assert!(same(
                &(collect_raw_files(&mut (rw_rg))),
                &(vec![
                    ".hidden.log".to_owned(),
                    "a.log".to_owned(),
                    "keep.txt".to_owned()
                ])
            ));
            let mut fd_opts = RawOptions {
                roots: vec![raw_bytes_from_str(&(root))],
                gitignore: GitIgnorePolicy::Always,
                excludes: vec![Glob_parse("!*.log")],
                tool: ToolIgnore::FdIgnore,
                sorted: true,
                hidden: false,
                no_ignore: false,
                max_depth: None,
                enter_git: false,
                global_ignore: None,
                ignore: IgnoreOptions_default(),
                one_file_system: false,
            };
            let mut rw_fd = RawWalk_new(&(fd_opts));
            assert!(same(
                &(collect_raw_files(&mut (rw_fd))),
                &(vec!["keep.txt".to_owned()])
            ));
            let mut rw_mut = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(root))],
                    gitignore: GitIgnorePolicy::Always,
                    excludes: vec![Glob_parse("!*.log")],
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            rw_mut.opts.tool = ToolIgnore::FdIgnore;
            assert!(same(
                &(collect_raw_files(&mut (rw_mut))),
                &(vec!["keep.txt".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3424
/// core_entry_verdict skips empty global ignore and applies raw non-UTF-8 rules
#[test]
fn test_walk_tests_3424() -> Result<(), TestError> {
    let mut local_ig: Ignore = Ignore_empty();
    let mut global_ig: Ignore = Ignore_empty();
    let mut cafe: Bytes = Vec::<u8>::new();
    (cafe).extend_from_slice(("caf").as_bytes());
    (cafe).push(0xe9u8);
    (cafe).extend_from_slice((".tmp").as_bytes());
    let mut sc: EntryScratch = EntryScratch_new();
    assert!(!(Ignore_has_any_rules(&(global_ig))));
    assert!(matches!(
        core_entry_verdict(
            &(local_ig),
            &(global_ig),
            true,
            b"",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    let mut raw: Bytes = Vec::<u8>::new();
    (raw).extend_from_slice(("caf").as_bytes());
    (raw).push(0xe9u8);
    (raw).extend_from_slice((".tmp\n").as_bytes());
    Ignore_add_bytes_tiered_raw(
        &mut (global_ig),
        b"",
        BaseKind::UnderRoot,
        &((raw).as_slice()),
        Tier::Global,
    );
    assert!((((global_ig.rules).len() == 0usize) && Ignore_has_any_rules(&(global_ig))));
    assert!(matches!(
        core_entry_verdict(
            &(local_ig),
            &(global_ig),
            false,
            b"",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        core_entry_verdict(
            &(local_ig),
            &(global_ig),
            true,
            b"",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        core_entry_verdict(
            &(local_ig),
            &(global_ig),
            true,
            b"",
            b"other.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    Ignore_add_tiered(
        &mut (local_ig),
        "",
        BaseKind::UnderRoot,
        "!*.tmp\n",
        Tier::Gitignore,
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        core_entry_verdict(
            &(local_ig),
            &(global_ig),
            true,
            b"",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:3451
pub fn raw_byte_name(mut prefix: &str, mut b: u8, mut suffix: &str) -> Bytes {
    let mut out: Bytes = Vec::<u8>::new();
    (out).extend_from_slice((prefix).as_bytes());
    (out).push(b);
    (out).extend_from_slice((suffix).as_bytes());
    out.clone()
}

// pkg/walk/walk_tests.blood:3459
pub fn dig_with_git_rule(mut pat: &str) -> DirIgnore {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add_tiered(&mut (ig), "", BaseKind::UnderRoot, pat, Tier::Gitignore);
    DirIgnore {
        in_repo: true,
        hide_root_git: false,
        ig_slot: vec![ig.clone()],
    }
}

// pkg/walk/walk_tests.blood:3465
pub fn close_active_opt(mut act_opt: Option<ActiveDirJob>) -> Option<DirJob> {
    match act_opt.clone() {
        Some(act) => {
            let ActiveDirJob {
                job: mut job,
                parent_dir: parent_dir,
            } = act.clone();
            if let Some(d) = (parent_dir.clone()) {
                std_os_DirFd_close_quiet(d.clone());
            };
            Some(job.clone())
        }
        None => None,
    }
}

// pkg/walk/walk_tests.blood:3476
/// enter_repo masks raw-only and trailing non-UTF-8 outer git rules across nested repos and rewind
#[test]
fn test_walk_tests_3476() -> Result<(), TestError> {
    let mut sc: EntryScratch = EntryScratch_new();
    let mut cafe: Bytes = raw_byte_name("caf", 0xe9u8, ".tmp");
    let mut sub_cafe: Bytes = raw_byte_name("sub/caf", 0xe9u8, ".tmp");
    let mut inner_leaf: Bytes = raw_byte_name("in", 0xe9u8, ".tmp");
    let mut sub_inner: Bytes = raw_byte_name("sub/in", 0xe9u8, ".tmp");
    let mut ig_only: Ignore = Ignore_empty();
    let mut outer_raw_only: Bytes = raw_byte_name("caf", 0xe9u8, ".tmp\n");
    Ignore_add_bytes_tiered_raw(
        &mut (ig_only),
        b"",
        BaseKind::UnderRoot,
        &((outer_raw_only).as_slice()),
        Tier::Gitignore,
    );
    assert!((((ig_only.rules).len() == 0usize) && ((ig_only.raw_rules).len() == 1usize)));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig_only), &((cafe).as_slice()), EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig_only),
            b"sub",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    let mut m_only: (usize, usize) = Ignore_mark(&(ig_only));
    let mut prev_only: usize = Ignore_enter_repo(&mut (ig_only));
    assert!(((prev_only == 0usize) && (Ignore_peek_repo(&(ig_only)) == 1usize)));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig_only), &((sub_cafe).as_slice()), EntryKind::File),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig_only),
            b"sub",
            &((cafe).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    let mut inner_raw: Bytes = raw_byte_name("in", 0xe9u8, ".tmp\n");
    Ignore_add_bytes_tiered_raw(
        &mut (ig_only),
        b"sub",
        BaseKind::UnderRoot,
        &((inner_raw).as_slice()),
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict_bytes(&(ig_only), &((sub_inner).as_slice()), EntryKind::File),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig_only),
            b"sub",
            &((inner_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig_only), &((sub_cafe).as_slice()), EntryKind::File),
        None
    ));
    Ignore_rewind(&mut (ig_only), m_only);
    Ignore_restore_repo(&mut (ig_only), prev_only);
    assert!(((Ignore_peek_repo(&(ig_only)) == 0usize) && ((ig_only.raw_rules).len() == 1usize)));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig_only), &((cafe).as_slice()), EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig_only), &((sub_inner).as_slice()), EntryKind::File),
        None
    ));
    let mut ig: Ignore = Ignore_empty();
    let mut trail: Bytes = raw_byte_name("trail", 0xe9u8, ".tmp");
    let mut mid_trail: Bytes = raw_byte_name("mid/trail", 0xe9u8, ".tmp");
    let mut mid_leaf: Bytes = raw_byte_name("mid", 0xe9u8, ".tmp");
    let mut mid_path: Bytes = raw_byte_name("mid/mid", 0xe9u8, ".tmp");
    let mut deep_mid_path: Bytes = raw_byte_name("mid/deep/mid", 0xe9u8, ".tmp");
    let mut deep_path: Bytes = raw_byte_name("mid/deep/deep", 0xe9u8, ".tmp");
    let mut excl_leaf: Bytes = raw_byte_name("excl", 0xe9u8, ".tmp");
    let mut glob_leaf: Bytes = raw_byte_name("glob", 0xe9u8, ".tmp");
    let mut dot_leaf: Bytes = raw_byte_name("dot", 0xe9u8, ".tmp");
    let mut rg_leaf: Bytes = raw_byte_name("rg", 0xe9u8, ".tmp");
    let mut fd_leaf: Bytes = raw_byte_name("fd", 0xe9u8, ".tmp");
    let mut outer_mix: Bytes = Vec::<u8>::new();
    (outer_mix).extend_from_slice(("*.outer\ntrail").as_bytes());
    (outer_mix).push(0xe9u8);
    (outer_mix).extend_from_slice((".tmp\n").as_bytes());
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        &((outer_mix).as_slice()),
        Tier::Gitignore,
    );
    let mut excl_raw: Bytes = raw_byte_name("excl", 0xe9u8, ".tmp\n");
    let mut glob_raw: Bytes = raw_byte_name("glob", 0xe9u8, ".tmp\n");
    let mut dot_raw: Bytes = raw_byte_name("dot", 0xe9u8, ".tmp\n");
    let mut rg_raw: Bytes = raw_byte_name("rg", 0xe9u8, ".tmp\n");
    let mut fd_raw: Bytes = raw_byte_name("fd", 0xe9u8, ".tmp\n");
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        &((excl_raw).as_slice()),
        Tier::Exclude,
    );
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        &((glob_raw).as_slice()),
        Tier::Global,
    );
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        &((dot_raw).as_slice()),
        Tier::Ignore,
    );
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        &((rg_raw).as_slice()),
        Tier::Rgignore,
    );
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        &((fd_raw).as_slice()),
        Tier::FdIgnore,
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry(
            &(ig),
            b"",
            &((trail).as_slice()),
            EntryKind::File,
            true,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry(
            &(ig),
            b"",
            &((excl_leaf).as_slice()),
            EntryKind::File,
            true,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry(
            &(ig),
            b"",
            &((dot_leaf).as_slice()),
            EntryKind::File,
            true,
            &mut (sc)
        ),
        Some((3u8, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry(
            &(ig),
            b"",
            &((glob_leaf).as_slice()),
            EntryKind::File,
            true,
            &mut (sc)
        ),
        Some((0u8, true))
    ));
    let mut m_outer: (usize, usize) = Ignore_mark(&(ig));
    let mut prev_mid: usize = Ignore_enter_repo(&mut (ig));
    assert!(((prev_mid == 0usize) && (Ignore_peek_repo(&(ig)) == 7usize)));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"mid/a.outer", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((mid_trail).as_slice()), EntryKind::File),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"mid",
            &((excl_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"mid",
            &((glob_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"mid",
            &((dot_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"mid",
            &((rg_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"mid",
            &((fd_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    let mut mid_mix: Bytes = Vec::<u8>::new();
    (mid_mix).extend_from_slice(("*.mid\nmid").as_bytes());
    (mid_mix).push(0xe9u8);
    (mid_mix).extend_from_slice((".tmp\n").as_bytes());
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"mid",
        BaseKind::UnderRoot,
        &((mid_mix).as_slice()),
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"mid/a.mid", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((mid_path).as_slice()), EntryKind::File),
        Some(true)
    ));
    let mut m_mid: (usize, usize) = Ignore_mark(&(ig));
    let mut prev_deep: usize = Ignore_enter_repo(&mut (ig));
    assert!(((prev_deep == 7usize) && (Ignore_peek_repo(&(ig)) == 9usize)));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"mid/deep/a.mid", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((deep_mid_path).as_slice()), EntryKind::File),
        None
    ));
    let mut deep_raw: Bytes = raw_byte_name("deep", 0xe9u8, ".tmp\n");
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"mid/deep",
        BaseKind::UnderRoot,
        &((deep_raw).as_slice()),
        Tier::Gitignore,
    );
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((deep_path).as_slice()), EntryKind::File),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"mid/deep",
            &((mid_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    Ignore_rewind(&mut (ig), m_mid);
    Ignore_restore_repo(&mut (ig), prev_deep);
    assert!((Ignore_peek_repo(&(ig)) == 7usize));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((deep_path).as_slice()), EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"mid/a.mid", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((mid_path).as_slice()), EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"mid/a.outer", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((mid_trail).as_slice()), EntryKind::File),
        None
    ));
    Ignore_rewind(&mut (ig), m_outer);
    Ignore_restore_repo(&mut (ig), prev_mid);
    assert!((Ignore_peek_repo(&(ig)) == 0usize));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), b"a.outer", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict_bytes(&(ig), &((trail).as_slice()), EntryKind::File),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"",
            &((excl_leaf).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    let _ = Ignore_enter_repo(&mut (ig));
    Ignore_rewind(&mut (ig), (0usize, 0usize));
    assert!(
        (((Ignore_peek_repo(&(ig)) == 0usize) && ((ig.rules).len() == 0usize))
            && ((ig.raw_rules).len() == 0usize))
    );
    Ignore_restore_repo(&mut (ig), 99usize);
    assert!((Ignore_peek_repo(&(ig)) == 0usize));
    Ok(())
}

// pkg/walk/walk_tests.blood:3609
/// extend_dir_ignore_with_tool_options reports change and isolates raw-only outer git rules across rollback
#[test]
fn test_walk_tests_3609() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc");
        {
            let mut td = (std_test_TempDir_with_prefix("walk-raw-floor-dig".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            let mut dir_a: String = std_path_join(&(root), "a");
            let mut dir_sub: String = std_path_join(&(dir_a), "sub");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(dir_sub), ".git"))))?;
            let mut raw_gi: Vec<u8> = ("caf").as_bytes().to_vec();
            (raw_gi).push(0xe9u8);
            for b in ((".tmp\n").as_bytes().to_vec()).iter().cloned() {
                (raw_gi).push(b);
            }
            (std_sys_Fs_write(&(std_path_join(&(dir_a), ".gitignore")), &(raw_gi)))?;
            let mut fd_a: std_os_DirFd = (std_os_DirFd_open_dir(&(dir_a)))?;
            defer!(std_os_DirFd_close_quiet(fd_a.clone()));
            let mut fd_sub: std_os_DirFd = (std_os_DirFd_open_dir(&(dir_sub)))?;
            defer!(std_os_DirFd_close_quiet(fd_sub.clone()));
            let mut root_ig: RootIgnore = RootIgnore_empty();
            let mut dig: DirIgnore = DirIgnore_root(true);
            let mut errs: Vec<String> = vec![];
            let mut dots_a: DirMeta = DirMeta {
                local_git: None,
                has_gitignore: true,
                has_ignore: false,
                has_rgignore: false,
                has_fdignore: false,
            };
            assert!(extend_dir_ignore_with_tool_options(
                &mut (dig),
                &(fd_a),
                (dir_a).as_bytes(),
                b"a",
                dots_a,
                GitIgnorePolicy::RepoOnly,
                ToolIgnore::Rgignore,
                IgnoreOptions_default(),
                &mut (errs)
            ));
            let mut cafe: Bytes = raw_byte_name("caf", 0xe9u8, ".tmp");
            let mut sc: EntryScratch = EntryScratch_new();
            assert!(matches!(
                RootIgnore_entry_verdict(
                    &(root_ig),
                    &(dig),
                    b"a",
                    &((cafe).as_slice()),
                    EntryKind::File,
                    &mut (sc)
                ),
                Some(true)
            ));
            let mut cp: DirIgnoreMark = DirIgnore_checkpoint(&(dig));
            let mut dots_sub: DirMeta = DirMeta {
                local_git: Some(std_sys_FileKind::Dir),
                has_gitignore: false,
                has_ignore: false,
                has_rgignore: false,
                has_fdignore: false,
            };
            assert!(extend_dir_ignore_with_tool_options(
                &mut (dig),
                &(fd_sub),
                (dir_sub).as_bytes(),
                b"a/sub",
                dots_sub,
                GitIgnorePolicy::RepoOnly,
                ToolIgnore::Rgignore,
                IgnoreOptions_default(),
                &mut (errs)
            ));
            EntryScratch_reset(&mut (sc));
            assert!(matches!(
                RootIgnore_entry_verdict(
                    &(root_ig),
                    &(dig),
                    b"a/sub",
                    &((cafe).as_slice()),
                    EntryKind::File,
                    &mut (sc)
                ),
                None
            ));
            DirIgnore_rollback(&mut (dig), cp);
            EntryScratch_reset(&mut (sc));
            assert!(matches!(
                RootIgnore_entry_verdict(
                    &(root_ig),
                    &(dig),
                    b"a",
                    &((cafe).as_slice()),
                    EntryKind::File,
                    &mut (sc)
                ),
                Some(true)
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3658
/// std.tasks.run_workers handles zero, one, concurrent ordering, past-MAX_WORKERS indexing, and error cancellation
#[test]
fn test_walk_tests_3658() -> Result<(), TestError> {
    {
        let _layers = layer("std.tasks.Tasks=std.tasks.PoolTasks");
        {
            let mut calls = std_sync_Atomic_new(0usize);
            let mut empty: Vec<usize> = std_tasks_run_workers(0usize, |wi| {
                let _ = (calls).fetch_add(1usize, std_sync_Ordering::AcqRel);
                wi
            });
            assert!(
                (((empty).len() == 0usize) && ((calls).load(std_sync_Ordering::Acquire) == 0usize))
            );
            let mut one: Vec<usize> = std_tasks_run_workers(1usize, |wi| {
                let _ = (calls).fetch_add(1usize, std_sync_Ordering::AcqRel);
                (wi + 7usize)
            });
            let mut total_calls: usize = std_sync_Atomic_into_inner(calls);
            assert!(
                (((total_calls == 1usize) && ((one).len() == 1usize)) && ((one)[0usize] == 7usize))
            );
            let mut entered = std_sync_Atomic_new(0usize);
            let mut go = std_sync_WaitFlag_new();
            let mut outs: Vec<usize> = std_tasks_run_workers(4usize, |wi| {
                let mut n: usize =
                    ((entered).fetch_add(1usize, std_sync_Ordering::AcqRel) + 1usize);
                if (n == 4usize) {
                    (go).notify_all();
                };
                let _ = (go).wait_timeout(2_000_000_000usize);
                ((wi * 10usize) + 3usize)
            });
            let mut got_entered: usize = std_sync_Atomic_into_inner(entered);
            std_sync_WaitFlag_close(go);
            assert!(((got_entered == 4usize) && ((outs).len() == 4usize)));
            assert!(
                (((((outs)[0usize] == 3usize) && ((outs)[1usize] == 13usize))
                    && ((outs)[2usize] == 23usize))
                    && ((outs)[3usize] == 33usize))
            );
            let mut cancelled = std_sync_Atomic_new(false);
            let mut fail_flag = std_sync_WaitFlag_new();
            let mut results: Vec<Result<usize, usize>> = std_tasks_run_workers(4usize, |wi| {
                if (wi == 2usize) {
                    (cancelled).store(true, std_sync_Ordering::Release);
                    (fail_flag).notify_all();
                    Err(402usize)
                } else if (wi == 3usize) {
                    if !((cancelled).load(std_sync_Ordering::Acquire)) {
                        let _ = (fail_flag).wait_timeout(2_000_000_000usize);
                    };
                    if (cancelled).load(std_sync_Ordering::Acquire) {
                        Err(999usize)
                    } else {
                        Ok(3usize)
                    }
                } else {
                    Ok((wi + 100usize))
                }
            });
            let mut was_cancelled: bool = std_sync_Atomic_into_inner(cancelled);
            std_sync_WaitFlag_close(fail_flag);
            assert!((was_cancelled && ((results).len() == 4usize)));
            assert!(matches!((results)[0usize], Ok(100usize)));
            assert!(matches!((results)[1usize], Ok(101usize)));
            assert!(matches!((results)[2usize], Err(402usize)));
            assert!(matches!((results)[3usize], Err(999usize)));
            let mut want: usize = (MAX_WORKERS + 5usize);
            let mut wide: Vec<usize> = std_tasks_run_workers(want, |wi| ((wi * 2usize) + 1usize));
            assert!(((wide).len() == want));
            for i in 0usize..want {
                assert!(((wide)[i] == ((i * 2usize) + 1usize)));
            }
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3727
pub fn take_active_dir_info(mut act_opt: Option<ActiveDirJob>) -> Option<(DirJob, bool)> {
    match act_opt.clone() {
        Some(act) => {
            let ActiveDirJob {
                job: mut job,
                parent_dir: parent_dir,
            } = act.clone();
            let mut had_dir: bool = match parent_dir.clone() {
                Some(d) => {
                    std_os_DirFd_close_quiet(d.clone());
                    true
                }
                None => false,
            };
            Some((job.clone(), had_dir))
        }
        None => None,
    }
}

// pkg/walk/walk_tests.blood:3741
/// StealWorker handles pin budget, detach on donation, broadcast, and finish_failed_dir
#[test]
fn test_walk_tests_3741() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc");
        {
            let mut td = (std_test_TempDir_with_prefix("walk-steal-unit".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            let mut rjob: DirJob = DirJob_root(&(root), 1usize, 0usize, false);
            let mut fd_a: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            let mut seeds1: Vec<DirJob> = vec![DirJob_root(&(root), 1usize, 0usize, false)];
            let mut sh1 = StealShared_new(&mut (seeds1), 10u32, 1usize, 0usize);
            let mut w1: StealWorker = StealWorker_new(1u32);
            let mut waited1 = std_sync_Atomic_new(0usize);
            let mut j0_opt: Option<DirJob> = close_active_opt(StealWorker_next_job(
                &mut (w1),
                &(sh1),
                None,
                &(|| {
                    let _ = (waited1).fetch_add(1usize, std_sync_Ordering::AcqRel);
                }),
            ));
            assert!(
                (if let Some(_) = (j0_opt.clone())
                    && ((waited1).load(std_sync_Ordering::Acquire) == 1usize)
                {
                    true
                } else {
                    false
                })
            );
            let mut base_tk: u32 = StealShared_alloc_tickets(&(sh1), 3u32);
            assert!((base_tk == 10u32));
            let mut kids_a: Vec<DirJob> = vec![
                DirJob_child(&(rjob), 10u32, 0u32, b"a0", 1usize, 0usize, false),
                DirJob_child(&(rjob), 11u32, 1u32, b"a1", 1usize, 0usize, false),
                DirJob_child(&(rjob), 12u32, 2u32, b"a2", 1usize, 0usize, false),
            ];
            let (stop_a, next_a) =
                StealWorker_dispatch_children(&mut (w1), &(sh1), 2u32, fd_a.clone(), &mut (kids_a));
            assert!(
                ((!(stop_a) && ((w1.pins).pinned_count() == 1u32))
                    && ((sh1.1).load(std_sync_Ordering::Acquire) == 3usize))
            );
            let mut info_a: Option<(DirJob, bool)> = take_active_dir_info(next_a.clone());
            assert!(matches!(info_a, Some(_)));
            if let Some((mut self_a, had_dir_a)) = (info_a.clone()) {
                assert!(
                    (if !(had_dir_a) && let Some(_) = (self_a.parent_pin) {
                        true
                    } else {
                        false
                    })
                );
                detach_job_pin(&mut (self_a), &(w1.pins));
                assert!(
                    (if let None = (self_a.parent_pin)
                        && ((w1.pins).pinned_count() == 1u32)
                    {
                        true
                    } else {
                        false
                    })
                );
            };
            let mut saw_inline: bool = match (std_os_DirFd_open_dir(&(root))) {
                Ok(fd_b) => {
                    let mut kids_b: Vec<DirJob> = vec![
                        DirJob_child(&(rjob), 20u32, 0u32, b"b0", 1usize, 0usize, false),
                        DirJob_child(&(rjob), 21u32, 1u32, b"b1", 1usize, 0usize, false),
                    ];
                    let (stop_b, next_b) =
                        StealWorker_dispatch_children(&mut (w1), &(sh1), 2u32, fd_b, &mut (kids_b));
                    let mut info_b: Option<(DirJob, bool)> = take_active_dir_info(next_b.clone());
                    if !(stop_b) && ((w1.pins).pinned_count() == 1u32) {
                        match info_b.clone() {
                            Some((jb, had_dir_b)) => (had_dir_b && (matches!(jb.parent_pin, None))),
                            None => false,
                        }
                    } else {
                        false
                    }
                }
                Err(_) => false,
            };
            assert!(saw_inline);
            let mut before_one: usize = (sh1.1).load(std_sync_Ordering::Acquire);
            let mut saw_one: bool = match (std_os_DirFd_open_dir(&(root))) {
                Ok(fd_one) => {
                    let mut kids_one: Vec<DirJob> = vec![DirJob_child(
                        &(rjob),
                        22u32,
                        0u32,
                        b"only",
                        1usize,
                        0usize,
                        false,
                    )];
                    let (stop_one, next_one) = StealWorker_dispatch_children(
                        &mut (w1),
                        &(sh1),
                        2u32,
                        fd_one,
                        &mut (kids_one),
                    );
                    let mut info_one: Option<(DirJob, bool)> =
                        take_active_dir_info(next_one.clone());
                    ((!(stop_one) && ((sh1.1).load(std_sync_Ordering::Acquire) == before_one))
                        && (matches!(info_one, Some((_, true)))))
                }
                Err(_) => false,
            };
            assert!(saw_one);
            let mut left1: Vec<DirJob> = StealWorker_close(w1.clone(), None);
            assert!(((left1).len() == 3usize));
            for i in 0usize..(left1).len() {
                assert!(matches!(((left1)[i]).parent_pin, None));
            }
            let _ = std_sync_Atomic_into_inner(waited1);
            let (ftk1, rem1) = StealShared_finish(sh1.clone());
            assert!(((ftk1 == 13u32) && ((rem1).len() == 0usize)));
            let mut fd_top: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            let mut seeds2: Vec<DirJob> = vec![DirJob_root(&(root), 1usize, 0usize, false)];
            let mut sh2 = StealShared_new(&mut (seeds2), 1u32, 4usize, 0usize);
            let mut w2: StealWorker = StealWorker_new(1u32);
            let _ = close_active_opt(StealWorker_next_job(
                &mut (w2),
                &(sh2),
                None,
                &(|| {
                    ();
                }),
            ));
            let mut kids_top: Vec<DirJob> = vec![
                DirJob_child(&(rjob), 1u32, 0u32, b"t0", 1usize, 0usize, false),
                DirJob_child(&(rjob), 2u32, 1u32, b"t1", 1usize, 0usize, false),
                DirJob_child(&(rjob), 3u32, 2u32, b"t2", 1usize, 0usize, false),
            ];
            let (stop_top, next_top) = StealWorker_dispatch_children(
                &mut (w2),
                &(sh2),
                0u32,
                fd_top.clone(),
                &mut (kids_top),
            );
            assert!((!(stop_top) && ((sh2.0).len() == 2usize)));
            let _ = close_active_opt(next_top.clone());
            let mut kept_d: Option<ActiveDirJob> = match (std_os_DirFd_open_dir(&(root))) {
                Ok(fd_deep) => {
                    let mut kids_deep: Vec<DirJob> = vec![
                        DirJob_child(&(rjob), 4u32, 0u32, b"d0", 1usize, 0usize, false),
                        DirJob_child(&(rjob), 5u32, 1u32, b"d1", 1usize, 0usize, false),
                        DirJob_child(&(rjob), 6u32, 2u32, b"d2", 1usize, 0usize, false),
                    ];
                    let (_stop_d, next_d) = StealWorker_dispatch_children(
                        &mut (w2),
                        &(sh2),
                        2u32,
                        fd_deep,
                        &mut (kids_deep),
                    );
                    assert!(((w2.pins).pinned_count() == 1u32));
                    let _ = (sh2.2).fetch_add(1u32, std_sync_Ordering::AcqRel);
                    let mut kept: Option<ActiveDirJob> = StealWorker_next_job(
                        &mut (w2),
                        &(sh2),
                        next_d.clone(),
                        &(|| {
                            ();
                        }),
                    );
                    let _ = (sh2.2).fetch_sub(1u32, std_sync_Ordering::AcqRel);
                    kept.clone()
                }
                Err(_) => None,
            };
            let mut left2: Vec<DirJob> = StealWorker_close(w2.clone(), kept_d.clone());
            let (_ftk2, rem2) = StealShared_finish(sh2.clone());
            assert!((((left2).len() == 2usize) && ((rem2).len() == 3usize)));
            for i in 0usize..(rem2).len() {
                assert!(matches!(((rem2)[i]).parent_pin, None));
            }
            let mut fd_leaf1: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            let mut seeds3: Vec<DirJob> = vec![
                DirJob_root(&(root), 1usize, 0usize, false),
                DirJob_root(&(root), 1usize, 0usize, false),
                DirJob_root(&(root), 1usize, 0usize, false),
            ];
            let mut sh3 = StealShared_new(&mut (seeds3), 1u32, 2usize, 0usize);
            let mut w3: StealWorker = StealWorker_new(0u32);
            assert!(!(StealWorker_finish_failed_dir(&(sh3))));
            assert!(
                (!((sh3.0).is_closed()) && ((sh3.1).load(std_sync_Ordering::Acquire) == 2usize))
            );
            let mut empty_k1: Vec<DirJob> = vec![];
            let (done1, act1) = StealWorker_dispatch_children(
                &mut (w3),
                &(sh3),
                1u32,
                fd_leaf1.clone(),
                &mut (empty_k1),
            );
            let mut act1_none: bool = matches!(close_active_opt(act1.clone()), None);
            assert!(((!(done1) && act1_none) && !((sh3.0).is_closed())));
            assert!(StealWorker_finish_failed_dir(&(sh3)));
            assert!(((sh3.0).is_closed() && ((sh3.1).load(std_sync_Ordering::Acquire) == 0usize)));
            let _ = StealWorker_close(w3.clone(), None);
            let _ = StealShared_finish(sh3.clone());
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3879
/// StealWorker deadline drains active and local pinned jobs and closes shared channel
#[test]
fn test_walk_tests_3879() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc");
        {
            let mut td = (std_test_TempDir_with_prefix("walk-steal-deadline".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            let mut rjob: DirJob = DirJob_root(&(root), 1usize, 0usize, false);
            let mut fd: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            let mut seeds: Vec<DirJob> = vec![
                DirJob_root(&(root), 1usize, 0usize, false),
                DirJob_root(&(root), 1usize, 0usize, false),
            ];
            let mut sh = StealShared_new(&mut (seeds), 1u32, 2usize, 1usize);
            let mut w: StealWorker = StealWorker_new(1u32);
            let mut kids: Vec<DirJob> = vec![
                DirJob_child(&(rjob), 1u32, 0u32, b"k0", 1usize, 0usize, false),
                DirJob_child(&(rjob), 2u32, 1u32, b"k1", 1usize, 0usize, false),
                DirJob_child(&(rjob), 3u32, 2u32, b"k2", 1usize, 0usize, false),
            ];
            let (_stop, active) =
                StealWorker_dispatch_children(&mut (w), &(sh), 2u32, fd.clone(), &mut (kids));
            assert!(
                (((w.pins).pinned_count() == 1u32)
                    && ((sh.1).load(std_sync_Ordering::Acquire) == 4usize))
            );
            let mut waited = std_sync_Atomic_new(0usize);
            let mut got: Option<ActiveDirJob> = StealWorker_next_job(
                &mut (w),
                &(sh),
                active.clone(),
                &(|| {
                    let _ = (waited).fetch_add(1usize, std_sync_Ordering::AcqRel);
                }),
            );
            assert!(matches!(close_active_opt(got.clone()), None));
            assert!((std_sync_Atomic_into_inner(waited) == 0usize));
            assert!(((w.pins).pinned_count() == 0u32));
            assert!((sh.0).is_closed());
            assert!(((sh.1).load(std_sync_Ordering::Acquire) == 1usize));
            let mut saw_late: bool = match (std_os_DirFd_open_dir(&(root))) {
                Ok(fd_late) => {
                    let mut kids_late: Vec<DirJob> = vec![
                        DirJob_child(&(rjob), 4u32, 0u32, b"l0", 1usize, 0usize, false),
                        DirJob_child(&(rjob), 5u32, 1u32, b"l1", 1usize, 0usize, false),
                    ];
                    let (_stop_l, active_l) = StealWorker_dispatch_children(
                        &mut (w),
                        &(sh),
                        0u32,
                        fd_late,
                        &mut (kids_late),
                    );
                    matches!(close_active_opt(active_l.clone()), Some(_))
                }
                Err(_) => false,
            };
            assert!(saw_late);
            let mut leftover: Vec<DirJob> = StealWorker_close(w.clone(), None);
            let (_ftk, chan_rem) = StealShared_finish(sh.clone());
            assert!((((leftover).len() == 4usize) && ((chan_rem).len() == 2usize)));
            for i in 0usize..(leftover).len() {
                assert!(matches!(((leftover)[i]).parent_pin, None));
            }
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:3935
pub fn run_steal_test_worker(
    mut root: &str,
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
    mut mask: &std_sync_Atomic<usize>,
    mut visits: &std_sync_Atomic<usize>,
    mut waits: &std_sync_Atomic<usize>,
) -> usize {
    let mut w: StealWorker = StealWorker_new(2u32);
    let mut cur: Option<ActiveDirJob> = None;
    let mut local_n: usize = 0usize;
    {
        loop {
            match StealWorker_next_job(
                &mut (w),
                &(*sh),
                cur.clone(),
                &(|| {
                    let _ = (*waits).fetch_add(1usize, std_sync_Ordering::AcqRel);
                }),
            ) {
                Some(act) => {
                    let ActiveDirJob {
                        job: mut job,
                        parent_dir: parent_dir,
                    } = act.clone();
                    if let Some(pd) = (parent_dir.clone()) {
                        std_os_DirFd_close_quiet(pd.clone());
                    };
                    detach_job_pin(&mut (job), &(w.pins));
                    let mut bit: usize = (1usize << (job.ticket as usize));
                    let _ = (*mask).fetch_or(bit, std_sync_Ordering::AcqRel);
                    let _ = (*visits).fetch_add(1usize, std_sync_Ordering::AcqRel);
                    local_n += 1usize;
                    let mut opened: Option<std_os_DirFd> = match (|| -> Result<_, Errno> {
                        Ok({ Some((std_os_DirFd_open_dir(root))?) })
                    })() {
                        Ok(value) => value,
                        Err(Errno { .. }) => None,
                    };
                    match opened.clone() {
                        Some(d) => {
                            let mut kids: Vec<DirJob> = vec![];
                            if (job.ticket == 0u32) {
                                let mut bt: u32 = StealShared_alloc_tickets(&(*sh), 6u32);
                                for k in 0u32..6u32 {
                                    (kids).push(DirJob_child(
                                        &(job),
                                        (bt + k),
                                        k,
                                        b"sub",
                                        1usize,
                                        0usize,
                                        false,
                                    ));
                                }
                            };
                            let (done, next_a) = StealWorker_dispatch_children(
                                &mut (w),
                                &(*sh),
                                job.depth,
                                d.clone(),
                                &mut (kids),
                            );
                            cur = next_a.clone();
                            if done {
                                break;
                            };
                        }
                        None => {
                            cur = None;
                            if StealWorker_finish_failed_dir(&(*sh)) {
                                break;
                            };
                        }
                    };
                }
                None => {
                    cur = None;
                    break;
                }
            };
        }
    };
    let _ = StealWorker_close(w.clone(), cur.clone());
    local_n
}

// pkg/walk/walk_tests.blood:3987
/// StealWorker concurrent two-worker steal visits every ticket once
#[test]
fn test_walk_tests_3987() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks=std.tasks.PoolTasks",
        );
        {
            let mut td = (std_test_TempDir_with_prefix("walk-steal-par".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            let mut seeds: Vec<DirJob> = vec![DirJob_root(&(root), 1usize, 0usize, false)];
            let mut sh = StealShared_new(&mut (seeds), 1u32, 2usize, 0usize);
            let mut mask = std_sync_Atomic_new(0usize);
            let mut visits = std_sync_Atomic_new(0usize);
            let mut waits = std_sync_Atomic_new(0usize);
            let mut counts: (usize, usize) = std::thread::scope(|scope| {
                let t1 = scope
                    .spawn(|| run_steal_test_worker(&(root), &(sh), &(mask), &(visits), &(waits)));
                let mut c0: usize =
                    run_steal_test_worker(&(root), &(sh), &(mask), &(visits), &(waits));
                let mut c1: usize = match t1.join() {
                    Ok(v) => v,
                    Err(_) => 0usize,
                };
                (c0, c1)
            });
            let mut got_mask: usize = std_sync_Atomic_into_inner(mask);
            let mut got_visits: usize = std_sync_Atomic_into_inner(visits);
            let mut got_waits: usize = std_sync_Atomic_into_inner(waits);
            let (ftk, rem) = StealShared_finish(sh.clone());
            assert!(
                (((got_mask == 0x7fusize) && (got_visits == 7usize))
                    && ((counts.0 + counts.1) == 7usize))
            );
            assert!((((got_waits >= 2usize) && (ftk == 7u32)) && ((rem).len() == 0usize)));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:4016
/// DigBank enforces generation isolation, malformed handles, wrap, ref lifecycle, and concurrency
#[test]
fn test_walk_tests_4016() -> Result<(), TestError> {
    let mut root_ig: RootIgnore = RootIgnore_empty();
    let mut sc: EntryScratch = EntryScratch_new();
    let mut bank: DigBank = DigBank_new();
    assert!(
        (if let None = (dig_slot(0usize))
            && let None = (dig_slot((1usize << 32usize)))
        {
            true
        } else {
            false
        })
    );
    assert!(!(DirIgnore_has_rules(&(DigBank_snapshot(&(bank), 0usize)))));
    assert!(!(DirIgnore_has_rules(&(DigBank_snapshot(&(bank), (1usize << 32usize))))));
    assert!(!(DirIgnore_has_rules(&(DigBank_snapshot(&(bank), ((1usize << 32usize) | 99usize))))));
    DigBank_release(&mut (bank), 0usize);
    DigBank_release(&mut (bank), (1usize << 32usize));
    DigBank_release(&mut (bank), ((1usize << 32usize) | 99usize));
    assert!((DigBank_live_slots(&(bank)) == 0usize));
    let mut id_a: usize = DigBank_publish(&mut (bank), dig_with_git_rule("*.a\n"), 2usize);
    assert!(
        ((DigBank_live_slots(&(bank)) == 1usize)
            && DigBank_is_live(&(bank), dig_slot_idx(id_a), id_a))
    );
    let mut snap_a: DirIgnore = DigBank_take(&mut (bank), id_a);
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(root_ig),
            &(snap_a),
            b"",
            b"x.a",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    assert!((DigBank_live_slots(&(bank)) == 1usize));
    DigBank_release(&mut (bank), id_a);
    DigBank_release(&mut (bank), id_a);
    assert!((DigBank_live_slots(&(bank)) == 0usize));
    let mut id_b: usize = DigBank_publish(&mut (bank), dig_with_git_rule("*.b\n"), 1usize);
    assert!(((dig_slot_idx(id_b) == dig_slot_idx(id_a)) && (dig_gen(id_b) != dig_gen(id_a))));
    assert!(
        (!(DigBank_is_live(&(bank), dig_slot_idx(id_a), id_a))
            && DigBank_is_live(&(bank), dig_slot_idx(id_b), id_b))
    );
    assert!(!(DirIgnore_has_rules(&(DigBank_snapshot(&(bank), id_a)))));
    bank_dec_one(&mut (bank), id_a);
    assert!((DigBank_live_slots(&(bank)) == 1usize));
    let mut snap_b: DirIgnore = DigBank_snapshot(&(bank), id_b);
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(root_ig),
            &(snap_b),
            b"",
            b"x.b",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(root_ig),
            &(snap_b),
            b"",
            b"x.a",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    bank.next_gen = 0xffff_ffffusize;
    let mut id_max: usize = DigBank_publish(&mut (bank), dig_with_git_rule("*.m\n"), 1usize);
    let mut id_wrap: usize = DigBank_publish(&mut (bank), dig_with_git_rule("*.w\n"), 1usize);
    assert!(((dig_gen(id_max) == 0xffff_ffffusize) && (dig_gen(id_wrap) == 1usize)));
    DigBank_release(&mut (bank), id_b);
    DigBank_release(&mut (bank), id_max);
    DigBank_release(&mut (bank), id_wrap);
    assert!((DigBank_live_slots(&(bank)) == 0usize));
    let mut mx: std_sync_Mutex<DigBank> = std_sync_Mutex_new(DigBank_new());
    let mut h1: usize = publish_dig(&(mx), dig_with_git_rule("*.one\n"), 2usize);
    retain_dig(&(mx), h1, 2usize);
    let mut r1: DirIgnore = resolve_dig(&(mx), h1);
    assert!(DirIgnore_has_rules(&(r1)));
    release_dig(&(mx), h1);
    release_dig(&(mx), h1);
    let mut h2: usize = publish_and_release_dig(&(mx), dig_with_git_rule("*.two\n"), 1usize, h1);
    assert!(((dig_slot_idx(h2) == dig_slot_idx(h1)) && (dig_gen(h2) != dig_gen(h1))));
    retain_dig(&(mx), h1, 10usize);
    assert!((publish_and_release_dig(&(mx), dig_with_git_rule("*.drop\n"), 0usize, h2) == 0usize));
    assert!(!(DirIgnore_has_rules(&(resolve_dig(&(mx), h2)))));
    {
        let _layers = layer("std.tasks.Tasks=std.tasks.PoolTasks");
        {
            let mut shared_id: usize = publish_dig(&(mx), dig_with_git_rule("*.shared\n"), 4usize);
            let mut ok_counts: Vec<usize> = std_tasks_run_workers(4usize, |_wi| {
                let mut lsc: EntryScratch = EntryScratch_new();
                let mut hits: usize = 0usize;
                let mut sd: DirIgnore = resolve_dig(&(mx), shared_id);
                if let Some(true) = (RootIgnore_entry_verdict(
                    &(root_ig),
                    &(sd),
                    b"",
                    b"a.shared",
                    EntryKind::File,
                    &mut (lsc),
                )) {
                    hits += 1usize;
                };
                for _iter in 0usize..32usize {
                    let mut p: usize = publish_dig(&(mx), dig_with_git_rule("*.tmp\n"), 1usize);
                    retain_dig(&(mx), p, 1usize);
                    let mut p2: usize =
                        publish_and_release_dig(&(mx), dig_with_git_rule("*.tmp2\n"), 1usize, p);
                    let mut d1: DirIgnore = resolve_dig(&(mx), p);
                    let mut d2: DirIgnore = resolve_dig(&(mx), p2);
                    EntryScratch_reset(&mut (lsc));
                    let mut m1: bool = matches!(
                        RootIgnore_entry_verdict(
                            &(root_ig),
                            &(d1),
                            b"",
                            b"z.tmp",
                            EntryKind::File,
                            &mut (lsc)
                        ),
                        Some(true)
                    );
                    EntryScratch_reset(&mut (lsc));
                    let mut m2: bool = matches!(
                        RootIgnore_entry_verdict(
                            &(root_ig),
                            &(d2),
                            b"",
                            b"z.tmp2",
                            EntryKind::File,
                            &mut (lsc)
                        ),
                        Some(true)
                    );
                    if m1 && m2 {
                        hits += 1usize;
                    };
                }
                hits
            });
            for i in 0usize..4usize {
                assert!(((ok_counts)[i] == 33usize));
            }
        }
    };
    let mut final_bank: DigBank = std_sync_Mutex_into_inner(mx.clone());
    assert!(
        ((DigBank_live_slots(&(final_bank)) == 0usize)
            && ((final_bank.slots).len() == (final_bank.free_slots).len()))
    );
    Ok(())
}

// pkg/walk/walk_tests.blood:4104
pub fn write_always_anc_fixture(mut root: &str) -> Result<(), IoError> {
    Ok({
        let mut parent: String = std_path_join(root, "parent");
        let mut sub: String = std_path_join(&(parent), "sub");
        (std_sys_Fs_make_dir_all(&(sub)))?;
        (std_sys_write_text(&(std_path_join(root, ".gitignore")), "*.outer\n*.log\n"))?;
        (std_sys_write_text(
            &(std_path_join(&(parent), ".gitignore")),
            "*.tmp\n!keep.log\n",
        ))?;
        (std_sys_write_text(&(std_path_join(&(sub), "x.tmp")), "x"))?;
        (std_sys_write_text(&(std_path_join(&(sub), "keep.log")), "x"))?;
        (std_sys_write_text(&(std_path_join(&(sub), "drop.outer")), "x"))?;
        (std_sys_write_text(&(std_path_join(&(sub), "ok.txt")), "x"))?;
        let mut repo_dir: String = std_path_join(root, "repo");
        let mut repo_sub: String = std_path_join(&(repo_dir), "sub");
        (std_sys_Fs_make_dir_all(&(std_path_join(&(repo_dir), ".git"))))?;
        (std_sys_Fs_make_dir_all(&(repo_sub)))?;
        (std_sys_write_text(&(std_path_join(&(repo_dir), "top.outer")), "x"))?;
        (std_sys_write_text(&(std_path_join(&(repo_sub), "sub.outer")), "x"))?;
    })
}

// pkg/walk/walk_tests.blood:4123
pub fn root_ignore_job_tags(mut jobs: &Vec<RootIgnoreJob>) -> Vec<String> {
    let mut out: Vec<String> = Vec::<String>::new();
    for job in (*jobs).iter().cloned() {
        match job.clone() {
            RootIgnoreJob::File {
                path: path,
                base: base,
                bkind: bkind,
                tier: tier,
            } => {
                if (matches!(bkind, BaseKind::Ancestor)) && (matches!(tier, Tier::Gitignore)) {
                    let mut p: String = lossy_path_bytes(&((path).as_slice()));
                    let mut b: String = lossy_path_bytes(&((base).as_slice()));
                    (out).push(format!("{}|{}", p, b));
                } else {
                    (out).push("other-file".to_owned());
                };
            }
            RootIgnoreJob::GitExclude { .. } => (out).push("git-exclude".to_owned()),
        };
    }
    out.clone()
}

// pkg/walk/walk_tests.blood:4142
/// walking a subdir under Always loads ancestor gitignores without a git repo
#[test]
fn test_walk_tests_4142() -> Result<(), TestError> {
    let mut all_files: Vec<String> = vec![
        "drop.outer".to_owned(),
        "keep.log".to_owned(),
        "ok.txt".to_owned(),
        "x.tmp".to_owned(),
    ];
    let mut kept_files: Vec<String> = vec!["keep.log".to_owned(), "ok.txt".to_owned()];
    let mut empty_ancs: Vec<RawAncestor> = vec![];
    let (root_repo, root_jobs) = plan_root_ignores(
        b"/",
        &(empty_ancs),
        None,
        None,
        GitIgnorePolicy::Always,
        ToolIgnore::Rgignore,
        IgnoreOptions_default(),
    );
    assert!((root_repo && ((root_jobs).len() == 0usize)));
    let mut git_only: IgnoreOptions = IgnoreOptions {
        no_ignore_dot: true,
        no_ignore_exclude: true,
        no_ignore_global: false,
        no_ignore_files: false,
        ignore_file_case_insensitive: false,
        no_ignore_parent: false,
        report_non_utf8: false,
    };
    let mut sub_ancs: Vec<RawAncestor> =
        collect_ancestors_bytes_in(b"/outer/parent/sub", std_path_PathFlavor::Posix);
    assert!(((sub_ancs).len() == 2usize));
    let (always_repo, always_jobs) = plan_root_ignores(
        b"/outer/parent/sub",
        &(sub_ancs),
        None,
        None,
        GitIgnorePolicy::Always,
        ToolIgnore::Rgignore,
        IgnoreOptions {
            no_ignore_dot: true,
            no_ignore_global: false,
            no_ignore_exclude: false,
            no_ignore_files: false,
            ignore_file_case_insensitive: false,
            no_ignore_parent: false,
            report_non_utf8: false,
        },
    );
    assert!(always_repo);
    assert!(same(
        &(root_ignore_job_tags(&(always_jobs))),
        &(vec![
            "/outer/.gitignore|parent/sub".to_owned(),
            "/outer/parent/.gitignore|sub".to_owned()
        ])
    ));
    let (ro_repo, ro_jobs) = plan_root_ignores(
        b"/outer/parent/sub",
        &(sub_ancs),
        None,
        None,
        GitIgnorePolicy::RepoOnly,
        ToolIgnore::Rgignore,
        git_only,
    );
    assert!((!(ro_repo) && ((ro_jobs).len() == 0usize)));
    let (np_repo, np_jobs) = plan_root_ignores(
        b"/outer/parent/sub",
        &(sub_ancs),
        None,
        None,
        GitIgnorePolicy::Always,
        ToolIgnore::Rgignore,
        IgnoreOptions {
            no_ignore_parent: true,
            no_ignore_dot: false,
            no_ignore_global: false,
            no_ignore_exclude: false,
            no_ignore_files: false,
            ignore_file_case_insensitive: false,
            report_non_utf8: false,
        },
    );
    assert!((np_repo && ((np_jobs).len() == 0usize)));
    let (anc_repo, anc_jobs) = plan_root_ignores(
        b"/outer/parent/sub",
        &(sub_ancs),
        None,
        Some((0usize, std_sys_FileKind::Dir)),
        GitIgnorePolicy::Always,
        ToolIgnore::Rgignore,
        git_only,
    );
    assert!(
        (anc_repo
            && same(
                &(root_ignore_job_tags(&(anc_jobs))),
                &(vec!["/outer/parent/.gitignore|sub".to_owned()])
            ))
    );
    let mut ancs: Vec<RawAncestor> =
        collect_ancestors_bytes_in(b"/outer/repo", std_path_PathFlavor::Posix);
    let (local_repo, local_jobs) = plan_root_ignores(
        b"/outer/repo",
        &(ancs),
        Some(std_sys_FileKind::Dir),
        Some((0usize, std_sys_FileKind::Dir)),
        GitIgnorePolicy::Always,
        ToolIgnore::Rgignore,
        git_only,
    );
    assert!((local_repo && ((local_jobs).len() == 0usize)));
    {
        let _layers = layer("std.sys.MemFs");
        {
            let mut root: String = "/walk-always-anc".to_owned();
            (write_always_anc_fixture(&(root)))?;
            let mut sub: String = std_path_join(&(std_path_join(&(root), "parent")), "sub");
            let mut repo_dir: String = std_path_join(&(root), "repo");
            let mut repo_sub: String = std_path_join(&(repo_dir), "sub");
            let mut w_always: Options = one_root(&(sub));
            w_always.gitignore = GitIgnorePolicy::Always;
            assert!(same(&(files(&(w_always))), &(kept_files)));
            assert!(same(&(files(&(one_root(&(sub))))), &(all_files)));
            let mut w_np: Options = one_root(&(sub));
            w_np.gitignore = GitIgnorePolicy::Always;
            w_np.ignore.no_ignore_parent = true;
            assert!(same(&(files(&(w_np))), &(all_files)));
            let mut w_local: Options = one_root(&(repo_dir));
            w_local.gitignore = GitIgnorePolicy::Always;
            assert!(same(
                &(files(&(w_local))),
                &(vec!["sub/sub.outer".to_owned(), "top.outer".to_owned()])
            ));
            let mut w_anc_git: Options = one_root(&(repo_sub));
            w_anc_git.gitignore = GitIgnorePolicy::Always;
            assert!(same(
                &(files(&(w_anc_git))),
                &(vec!["sub.outer".to_owned()])
            ));
        }
    };
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,DarwinBulkSys");
        {
            let mut tmp_base: String = if (std_os_target_os() == 2u8) {
                (std_sys_Fs_make_dir_all("/tmp"))?;
                (std_sys_Fs_resolve("/tmp"))?
            } else {
                "/tmp".to_owned()
            };
            let mut td: std_test_TempDir =
                (std_test_TempDir_new_in(tmp_base.to_owned(), "walk-always-anc".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            (write_always_anc_fixture(&(root)))?;
            let mut sub: String = std_path_join(&(std_path_join(&(root), "parent")), "sub");
            let mut repo_dir: String = std_path_join(&(root), "repo");
            let mut repo_sub: String = std_path_join(&(repo_dir), "sub");
            let mut rw_always: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(sub))],
                    gitignore: GitIgnorePolicy::Always,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            assert!(same(&(collect_raw_files(&mut (rw_always))), &(kept_files)));
            let mut rw_repo: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(sub))],
                    gitignore: GitIgnorePolicy::RepoOnly,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            assert!(same(&(collect_raw_files(&mut (rw_repo))), &(all_files)));
            let mut rw_np: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(sub))],
                    gitignore: GitIgnorePolicy::Always,
                    ignore: IgnoreOptions {
                        no_ignore_parent: true,
                        no_ignore_dot: false,
                        no_ignore_global: false,
                        no_ignore_exclude: false,
                        no_ignore_files: false,
                        ignore_file_case_insensitive: false,
                        report_non_utf8: false,
                    },
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    one_file_system: false,
                }),
            );
            assert!(same(&(collect_raw_files(&mut (rw_np))), &(all_files)));
            let mut rw_local: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(repo_dir))],
                    gitignore: GitIgnorePolicy::Always,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            assert!(same(
                &(collect_raw_files(&mut (rw_local))),
                &(vec!["sub/sub.outer".to_owned(), "top.outer".to_owned()])
            ));
            let mut rw_anc_git: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(repo_sub))],
                    gitignore: GitIgnorePolicy::Always,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            assert!(same(
                &(collect_raw_files(&mut (rw_anc_git))),
                &(vec!["sub.outer".to_owned()])
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:4274
pub fn bad_utf8_ignore(mut rule: &str, mut bad_byte: u8) -> Vec<u8> {
    let mut raw: Vec<u8> = (rule).as_bytes().to_vec();
    (raw).push(10u8);
    (raw).push(bad_byte);
    (raw).push(10u8);
    raw.clone()
}

// pkg/walk/walk_tests.blood:4282
pub fn norm_slash_str(mut s: &str) -> String {
    let mut out: String = String::with_capacity((*s).len());
    let mut run_start: usize = 0usize;
    for i in 0..(*s).len() {
        if ((s).as_bytes()[i] == 92u8) {
            if (i > run_start) {
                (out).push_str(&(&(s)[run_start..i]));
            };
            std_text_push_byte(&mut (out), 47u8);
            run_start = (i + 1usize);
        };
    }
    if (run_start < (*s).len()) {
        (out).push_str(&(&(s)[run_start..(*s).len()]));
    };
    out.to_owned()
}

// pkg/walk/walk_tests.blood:4296
pub fn norm_errs(mut xs: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::<String>::with_capacity(xs.len());
    for i in 0..xs.len() {
        (out).push(norm_slash_str(&((xs)[i])));
    }
    out.clone()
}

// pkg/walk/walk_tests.blood:4302
pub fn write_report_utf8_fixture(
    mut root: &str,
    mut include_fdignore: bool,
) -> Result<(), IoError> {
    Ok({
        let mut parent: String = std_path_join(root, "parent");
        let mut repo: String = std_path_join(&(parent), "repo");
        let mut nested: String = std_path_join(&(repo), "nested");
        let mut sub: String = std_path_join(&(repo), "sub");
        (std_sys_Fs_make_dir_all(&(std_path_join(&(repo), ".git/info"))))?;
        (std_sys_Fs_make_dir_all(&(std_path_join(&(nested), ".git/info"))))?;
        (std_sys_Fs_make_dir_all(&(sub)))?;
        (std_sys_Fs_write(
            &(std_path_join(&(parent), ".ignore")),
            &(bad_utf8_ignore("*.anc", 0xffu8)),
        ))?;
        (std_sys_Fs_write(
            &(std_path_join(&(repo), ".git/info/exclude")),
            &(bad_utf8_ignore("*.excl", 0xfeu8)),
        ))?;
        (std_sys_Fs_write(
            &(std_path_join(&(repo), ".gitignore")),
            &(bad_utf8_ignore("*.gi", 0xffu8)),
        ))?;
        (std_sys_Fs_write(
            &(std_path_join(&(nested), ".git/info/exclude")),
            &(bad_utf8_ignore("*.nexcl", 0xfeu8)),
        ))?;
        (std_sys_Fs_write(
            &(std_path_join(&(sub), ".ignore")),
            &(bad_utf8_ignore("*.ig", 0xfeu8)),
        ))?;
        (std_sys_Fs_write(
            &(std_path_join(&(sub), ".rgignore")),
            &(bad_utf8_ignore("*.rg", 0xffu8)),
        ))?;
        if include_fdignore {
            (std_sys_Fs_write(
                &(std_path_join(&(sub), ".fdignore")),
                &(bad_utf8_ignore("*.fd", 0xffu8)),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(sub), "a.fd")), &(bytes("x"))))?;
        };
        for rel in ([
            "a.anc".to_owned(),
            "a.excl".to_owned(),
            "a.gi".to_owned(),
            "nested/a.nexcl".to_owned(),
            "sub/a.ig".to_owned(),
            "sub/a.rg".to_owned(),
            "keep.txt".to_owned(),
        ])
        .iter()
        .cloned()
        {
            (std_sys_Fs_write(&(std_path_join(&(repo), &(rel))), &(bytes("x"))))?;
        }
    })
}

// pkg/walk/walk_tests.blood:4327
pub fn collect_walk_files(mut w: &mut Walk) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    while let Some(e) = (Walk_next(&mut (*w))) {
        if let std_sys_FileKind::File = (e.kind) {
            (out).push(e.rel.to_owned());
        };
    }
    (out).sort_by(|a, b| (a).cmp(b));
    out.clone()
}

// pkg/walk/walk_tests.blood:4336
pub fn want_report_utf8_paths(
    mut root: &str,
    mut tool_file: &str,
    mut include_nested: bool,
) -> Vec<String> {
    let mut base: String = norm_slash_str(root);
    let mut out: Vec<String> = vec![
        format!("{}/parent/.ignore", base),
        format!("{}/parent/repo/.git/info/exclude", base),
        format!("{}/parent/repo/.gitignore", base),
    ];
    if include_nested {
        (out).push(format!("{}/parent/repo/nested/.git/info/exclude", base));
    };
    (out).push(format!("{}/parent/repo/sub/.ignore", base));
    (out).push(format!("{}/parent/repo/sub/{}", base, tool_file));
    out.clone()
}

// pkg/walk/walk_tests.blood:4349
/// Walk and RawWalk honor IgnoreOptions.report_non_utf8 and ToolIgnore.FdIgnore matching ParWalk
#[test]
fn test_walk_tests_4349() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.MemFs");
        {
            let mut root: String = "/walk-report-utf8".to_owned();
            (write_report_utf8_fixture(&(root), false))?;
            let mut repo: String = format!("{}/parent/repo", root);
            let mut want_rg: Vec<String> = want_report_utf8_paths(&(root), ".rgignore", true);
            let mut opts_q: Options = one_root(&(repo));
            opts_q.sorted = false;
            let mut quiet: Walk = Walk_new(&(opts_q));
            assert!(same(
                &(collect_walk_files(&mut (quiet))),
                &(vec!["keep.txt".to_owned()])
            ));
            assert!(
                (if let None = (quiet.bad.clone())
                    && ((quiet.errors).len() == 0usize)
                    && ((Walk_all_errors(&(quiet))).len() == 0usize)
                {
                    true
                } else {
                    false
                })
            );
            let mut opts_on: Options = one_root(&(repo));
            opts_on.sorted = false;
            opts_on.ignore.report_non_utf8 = true;
            let mut loud: Walk = Walk_new(&(opts_on));
            assert!(same(
                &(collect_walk_files(&mut (loud))),
                &(vec!["keep.txt".to_owned()])
            ));
            let mut le: Vec<String> = norm_errs(&(Walk_all_errors(&(loud))));
            (le).sort_by(|a, b| (a).cmp(b));
            assert!(same(&(le), &(want_rg)));
            assert!(
                (if let Some(first) = (loud.bad.clone())
                    && (first == (loud.errors)[0usize])
                {
                    true
                } else {
                    false
                })
            );
        }
    };
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,DarwinBulkSys");
        {
            if (std_os_target_os() == 2u8) {
                (std_sys_Fs_make_dir_all("/tmp"))?;
            };
            let mut tmp_base: String =
                match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_resolve("/tmp"))? }) })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => "/tmp".to_owned(),
                };
            let mut td: std_test_TempDir =
                (std_test_TempDir_new_in(tmp_base.to_owned(), "walk-report-utf8".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            (write_report_utf8_fixture(&(root), true))?;
            let mut repo: String = std_path_join(&(std_path_join(&(root), "parent")), "repo");
            let mut sub: String = std_path_join(&(repo), "sub");
            let mut want_rg: Vec<String> = want_report_utf8_paths(&(root), ".rgignore", true);
            let mut want_fd: Vec<String> = want_report_utf8_paths(&(root), ".fdignore", true);
            let mut rw_quiet: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(repo))],
                    tool: ToolIgnore::Rgignore,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    gitignore: GitIgnorePolicy::RepoOnly,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            assert!(same(
                &(collect_raw_files(&mut (rw_quiet))),
                &(vec!["keep.txt".to_owned(), "sub/a.fd".to_owned()])
            ));
            assert!(
                (if let None = (rw_quiet.bad.clone())
                    && ((rw_quiet.errors).len() == 0usize)
                    && ((RawWalk_all_errors(&(rw_quiet))).len() == 0usize)
                {
                    true
                } else {
                    false
                })
            );
            let mut rw_loud: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(repo))],
                    tool: ToolIgnore::Rgignore,
                    ignore: IgnoreOptions {
                        report_non_utf8: true,
                        no_ignore_dot: false,
                        no_ignore_global: false,
                        no_ignore_exclude: false,
                        no_ignore_files: false,
                        ignore_file_case_insensitive: false,
                        no_ignore_parent: false,
                    },
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    gitignore: GitIgnorePolicy::RepoOnly,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    one_file_system: false,
                }),
            );
            assert!(same(
                &(collect_raw_files(&mut (rw_loud))),
                &(vec!["keep.txt".to_owned(), "sub/a.fd".to_owned()])
            ));
            assert!(same(
                &(norm_errs(&(RawWalk_all_errors(&(rw_loud))))),
                &(want_rg)
            ));
            assert!(
                (if let Some(first_rg) = (rw_loud.bad.clone())
                    && (first_rg == (rw_loud.errors)[0usize])
                {
                    true
                } else {
                    false
                })
            );
            let mut rw_fd: RawWalk = RawWalk_new(
                &(RawOptions {
                    roots: vec![raw_bytes_from_str(&(repo))],
                    tool: ToolIgnore::FdIgnore,
                    sorted: true,
                    hidden: false,
                    no_ignore: false,
                    gitignore: GitIgnorePolicy::RepoOnly,
                    max_depth: None,
                    excludes: vec![],
                    enter_git: false,
                    global_ignore: None,
                    ignore: IgnoreOptions_default(),
                    one_file_system: false,
                }),
            );
            assert!(same(
                &(collect_raw_files(&mut (rw_fd))),
                &(vec!["keep.txt".to_owned(), "sub/a.rg".to_owned()])
            ));
            assert!(same(
                &(norm_errs(&(RawWalk_all_errors(&(rw_fd))))),
                &(want_fd)
            ));
            assert!(
                (if let Some(first_fd) = (rw_fd.bad.clone())
                    && (first_fd == (rw_fd.errors)[0usize])
                {
                    true
                } else {
                    false
                })
            );
            let mut fd_repo: std_os_DirFd = (std_os_DirFd_open_dir(&(repo)))?;
            defer!(std_os_DirFd_close_quiet(fd_repo.clone()));
            let mut fd_sub: std_os_DirFd = (std_os_DirFd_open_dir(&(sub)))?;
            defer!(std_os_DirFd_close_quiet(fd_sub.clone()));
            let mut dots_repo: DirMeta = DirMeta {
                local_git: Some(std_sys_FileKind::Dir),
                has_gitignore: true,
                has_ignore: false,
                has_rgignore: false,
                has_fdignore: false,
            };
            let mut dots_sub: DirMeta = DirMeta {
                local_git: None,
                has_gitignore: false,
                has_ignore: true,
                has_rgignore: true,
                has_fdignore: true,
            };
            let mut pe_quiet: Vec<String> = vec![];
            let _ = build_root_ignore_with_tool_options(
                (repo).as_bytes(),
                &(fd_repo),
                dots_repo,
                GitIgnorePolicy::RepoOnly,
                &(None),
                ToolIgnore::Rgignore,
                IgnoreOptions_default(),
                &mut (pe_quiet),
            );
            let mut pd_quiet: DirIgnore = DirIgnore_root(true);
            let _ = extend_dir_ignore_with_tool_options(
                &mut (pd_quiet),
                &(fd_sub),
                (sub).as_bytes(),
                b"sub",
                dots_sub,
                GitIgnorePolicy::RepoOnly,
                ToolIgnore::Rgignore,
                IgnoreOptions_default(),
                &mut (pe_quiet),
            );
            assert!(((pe_quiet).len() == 0usize));
            let mut pe_loud: Vec<String> = vec![];
            let _ = build_root_ignore_with_tool_options(
                (repo).as_bytes(),
                &(fd_repo),
                dots_repo,
                GitIgnorePolicy::RepoOnly,
                &(None),
                ToolIgnore::Rgignore,
                IgnoreOptions {
                    report_non_utf8: true,
                    no_ignore_dot: false,
                    no_ignore_global: false,
                    no_ignore_exclude: false,
                    no_ignore_files: false,
                    ignore_file_case_insensitive: false,
                    no_ignore_parent: false,
                },
                &mut (pe_loud),
            );
            let mut pd_loud: DirIgnore = DirIgnore_root(true);
            let _ = extend_dir_ignore_with_tool_options(
                &mut (pd_loud),
                &(fd_sub),
                (sub).as_bytes(),
                b"sub",
                dots_sub,
                GitIgnorePolicy::RepoOnly,
                ToolIgnore::Rgignore,
                IgnoreOptions {
                    report_non_utf8: true,
                    no_ignore_dot: false,
                    no_ignore_global: false,
                    no_ignore_exclude: false,
                    no_ignore_files: false,
                    ignore_file_case_insensitive: false,
                    no_ignore_parent: false,
                },
                &mut (pe_loud),
            );
            assert!(same(
                &(norm_errs(&((pe_loud).as_slice()))),
                &(want_report_utf8_paths(&(root), ".rgignore", false))
            ));
            let mut pe_fd: Vec<String> = vec![];
            let _ = build_root_ignore_with_tool_options(
                (repo).as_bytes(),
                &(fd_repo),
                dots_repo,
                GitIgnorePolicy::RepoOnly,
                &(None),
                ToolIgnore::FdIgnore,
                IgnoreOptions_default(),
                &mut (pe_fd),
            );
            let mut pd_fd: DirIgnore = DirIgnore_root(true);
            let _ = extend_dir_ignore_with_tool_options(
                &mut (pd_fd),
                &(fd_sub),
                (sub).as_bytes(),
                b"sub",
                dots_sub,
                GitIgnorePolicy::RepoOnly,
                ToolIgnore::FdIgnore,
                IgnoreOptions_default(),
                &mut (pe_fd),
            );
            assert!(same(
                &(norm_errs(&((pe_fd).as_slice()))),
                &(want_report_utf8_paths(&(root), ".fdignore", false))
            ));
        }
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:4455
pub fn walk_glob_bytes_with_zero_alloc(
    mut pat: &str,
    mut text: &[u8],
    mut options: GlobOptions,
) -> bool {
    glob_at_bytes_with(pat, text, options)
}

// pkg/walk/walk_tests.blood:4459
/// glob_at_bytes_with default preserves single-segment contract and matches glob_at_bytes
#[test]
fn test_walk_tests_4459() -> Result<(), TestError> {
    let mut def: GlobOptions = GlobOptions {
        case_insensitive: false,
        cross_separator: false,
    };
    assert!((def == GlobOptions_default()));
    assert!(
        (GlobOptions {
            cross_separator: true,
            case_insensitive: false
        } != def)
    );
    assert!(glob_at_bytes("*.blood", b"a.blood", CaseMode::Sensitive));
    assert!(!(glob_at_bytes("*.blood", b"dir/a.blood", CaseMode::Sensitive)));
    assert!(glob_at_bytes_with("*.blood", b"a.blood", def));
    assert!(!(glob_at_bytes_with("*.blood", b"dir/a.blood", def)));
    assert!(glob_at_bytes_with("a?c", b"abc", def));
    assert!(!(glob_at_bytes_with("a?c", b"a/c", def)));
    assert!(!(glob_at_bytes_with("a[/]c", b"a/c", def)));
    assert!(glob_at_bytes(
        "*.min.{js,css}",
        b"app.min.js",
        CaseMode::Sensitive
    ));
    assert!(!(glob_at_bytes("*.min.{js,css}", b"x/app.min.js", CaseMode::Sensitive)));
    assert!(glob_at_bytes_with(
        "*.min.{js,css}",
        b"x/app.min.js",
        GlobOptions {
            case_insensitive: false,
            cross_separator: true
        }
    ));
    assert!(glob_at_bytes(
        "*.min.{js,css}",
        b"APP.MIN.JS",
        CaseMode::Insensitive
    ));
    assert!(glob_at_bytes("*.{,js,}", b"a.js", CaseMode::Sensitive));
    assert!(
        (!(glob_at_bytes("*.{}", b"a.", CaseMode::Sensitive))
            && glob_at_bytes("*.{}", b"a.{}", CaseMode::Sensitive))
    );
    let mut ex: &[Glob] = &([
        Glob_parse("**/mid/**"),
        Glob_parse("a/b/**"),
        Glob_parse("*.min.{js,css}"),
        Glob_parse("dir/"),
    ]);
    let mut sc: EntryScratch = EntryScratch_new();
    assert!(matches!(
        exclude_verdict_entry_in(
            std_path_PathFlavor::Windows,
            &(ex),
            b"x\\mid\\y",
            b"f.txt",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry_in(
            std_path_PathFlavor::Posix,
            &(ex),
            b"x\\mid\\y",
            b"f.txt",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry_in(
            std_path_PathFlavor::Posix,
            &(ex),
            b"a/b",
            b"f.txt",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry_in(
            std_path_PathFlavor::Posix,
            &(ex),
            b"",
            b"dir",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        exclude_verdict_entry_in(
            std_path_PathFlavor::Posix,
            &(ex),
            b"",
            b"dir",
            EntryKind::Dir,
            &mut (sc)
        ),
        Some(true)
    ));
    assert!(!(glob_at_bytes_with("a[!b]c", b"a/c", def)));
    assert!(glob_at_bytes_with("a[!b]c", b"axc", def));
    assert!(!(glob_at_bytes_with("a[^b]c", b"a/c", def)));
    assert!(!(glob_at_bytes_with("a[.-0]c", b"a/c", def)));
    assert!(!(glob_at_bytes_with("a[[:punct:]]c", b"a/c", def)));
    assert!(glob_at_bytes_with("*.{blood,rs}", b"a.blood", def));
    assert!(!(glob_at_bytes_with("*.{blood,rs}", b"dir/a.blood", def)));
    assert!(glob_at_bytes_with("a/**/b", b"a/b", def));
    assert!(glob_at_bytes_with("a/**/b", b"a/x/b", def));
    assert!(glob_at_bytes_with("**/b", b"b", def));
    assert!(glob_at_bytes_with("**/b", b"a/b", def));
    assert!(glob_at_bytes_with("a/**", b"a/b", def));
    assert!(!(glob_at_bytes_with("a/**", b"a", def)));
    let mut ci: GlobOptions = GlobOptions {
        case_insensitive: true,
        cross_separator: false,
    };
    assert!(glob_at_bytes_with("*.BLOOD", b"a.blood", ci));
    assert!(!(glob_at_bytes_with("*.BLOOD", b"dir/a.blood", ci)));
    Ok(())
}

// pkg/walk/walk_tests.blood:4510
/// glob_at_bytes_with cross_separator matches slashes across wildcards, classes, and braces
#[test]
fn test_walk_tests_4510() -> Result<(), TestError> {
    let mut flat: GlobOptions = GlobOptions {
        cross_separator: true,
        case_insensitive: false,
    };
    let mut flat_ci: GlobOptions = GlobOptions {
        case_insensitive: true,
        cross_separator: true,
    };
    assert!(glob_at_bytes_with("", b"", flat));
    assert!(!(glob_at_bytes_with("", b"/", flat)));
    assert!(!(glob_at_bytes_with("", b"a", flat)));
    assert!(glob_at_bytes_with("*", b"", flat));
    assert!(glob_at_bytes_with("*", b"a", flat));
    assert!(glob_at_bytes_with("*", b"a/b/c", flat));
    assert!(glob_at_bytes_with("*", b"/", flat));
    assert!(glob_at_bytes_with("*", b".hidden", flat));
    assert!(glob_at_bytes_with("*.blood", b"a.blood", flat));
    assert!(glob_at_bytes_with("*.blood", b"dir/a.blood", flat));
    assert!(glob_at_bytes_with("*.blood", b"a/b/c.blood", flat));
    assert!(glob_at_bytes_with("*.blood", b".hidden/a.blood", flat));
    assert!(!(glob_at_bytes_with("*.blood", b"a.bloodx", flat)));
    assert!(!(glob_at_bytes_with("*.blood", b"dir/a.rs", flat)));
    assert!(glob_at_bytes_with("a*d", b"a/b/c/d", flat));
    assert!(glob_at_bytes_with("a*d", b"a/d", flat));
    assert!(glob_at_bytes_with("a*d", b"ad", flat));
    assert!(!(glob_at_bytes_with("a*d", b"a/b/c", flat)));
    assert!(glob_at_bytes_with("a*", b"a/", flat));
    assert!(glob_at_bytes_with("a*", b"a/b/c", flat));
    assert!(glob_at_bytes_with("*/", b"/", flat));
    assert!(glob_at_bytes_with("*/", b"a/b/", flat));
    assert!(!(glob_at_bytes_with("*/", b"", flat)));
    assert!(!(glob_at_bytes_with("*/", b"a/b", flat)));
    assert!(glob_at_bytes_with("a?c", b"a/c", flat));
    assert!(glob_at_bytes_with("a?c", b"abc", flat));
    assert!(!(glob_at_bytes_with("a?c", b"ac", flat)));
    assert!(!(glob_at_bytes_with("a?c", b"a//c", flat)));
    assert!(glob_at_bytes_with("?", b"/", flat));
    assert!(!(glob_at_bytes_with("?", b"", flat)));
    assert!(glob_at_bytes_with("a[!x]c", b"a/c", flat));
    assert!(!(glob_at_bytes_with("a[!x]c", b"axc", flat)));
    assert!(glob_at_bytes_with("a[^x]c", b"a/c", flat));
    assert!(!(glob_at_bytes_with("a[^x]c", b"axc", flat)));
    assert!(glob_at_bytes_with("a[/]c", b"a/c", flat));
    assert!(!(glob_at_bytes_with("a[/]c", b"axc", flat)));
    assert!(glob_at_bytes_with("a[\\/]c", b"a/c", flat));
    assert!(!(glob_at_bytes_with("a[\\/]c", b"a\\c", flat)));
    assert!(glob_at_bytes_with("a[b/c]d", b"a/d", flat));
    assert!(glob_at_bytes_with("a[.-0]c", b"a/c", flat));
    assert!(glob_at_bytes_with("a[[:punct:]]c", b"a/c", flat));
    assert!(!(glob_at_bytes_with("a[[:alpha:]]c", b"a/c", flat)));
    assert!(glob_at_bytes_with("a[![:alpha:]]c", b"a/c", flat));
    assert!(glob_at_bytes_with("a[]/]c", b"a]c", flat));
    assert!(glob_at_bytes_with("a[]/]c", b"a/c", flat));
    assert!(!(glob_at_bytes_with("a[z-a]c", b"a/c", flat)));
    assert!(glob_at_bytes_with("*[a/b]c", b"x/y/c", flat));
    assert!(!(glob_at_bytes_with("*[a/b]c", b"x/ydc", flat)));
    assert!(!(glob_at_bytes_with("a/**/b", b"a/b", flat)));
    assert!(glob_at_bytes_with("a/**/b", b"a//b", flat));
    assert!(glob_at_bytes_with("a/**/b", b"a/x/b", flat));
    assert!(glob_at_bytes_with("a/**/b", b"a/x/y/b", flat));
    assert!(!(glob_at_bytes_with("a/**/b", b"ab", flat)));
    assert!(!(glob_at_bytes_with("**/b", b"b", flat)));
    assert!(glob_at_bytes_with("**/b", b"/b", flat));
    assert!(glob_at_bytes_with("**/b", b"a/b", flat));
    assert!(glob_at_bytes_with("**/b", b"a/x/b", flat));
    assert!(!(glob_at_bytes_with("a/**", b"a", flat)));
    assert!(glob_at_bytes_with("a/**", b"a/", flat));
    assert!(glob_at_bytes_with("a/**", b"a/b/c", flat));
    assert!(glob_at_bytes_with("**", b"", flat));
    assert!(glob_at_bytes_with("**", b"a/b/c", flat));
    assert!(glob_at_bytes_with("a\\*b", b"a*b", flat));
    assert!(!(glob_at_bytes_with("a\\*b", b"a/b", flat)));
    assert!(glob_at_bytes_with("a\\?b", b"a?b", flat));
    assert!(!(glob_at_bytes_with("a\\?b", b"a/b", flat)));
    assert!(glob_at_bytes_with("a\\\\b", b"a\\b", flat));
    assert!(!(glob_at_bytes_with("a\\\\b", b"ab", flat)));
    assert!(glob_at_bytes_with("a\\/b", b"a/b", flat));
    assert!(!(glob_at_bytes_with("a\\/b", b"a\\/b", flat)));
    assert!(glob_at_bytes_with("a\\\\", b"a\\", flat));
    assert!(!(glob_at_bytes_with("a\\", b"a\\", flat)));
    assert!(!(glob_at_bytes_with("a\\", b"a", flat)));
    assert!(!(glob_at_bytes_with("*\\", b"a/b\\", flat)));
    assert!(glob_at_bytes_with("*\\a", b"x/y/a", flat));
    assert!(glob_at_bytes_with("*\\a", b"a", flat));
    assert!(glob_at_bytes_with("*\\]b", b"x/y]b", flat));
    assert!(glob_at_bytes_with("a[/c", b"a[/c", flat));
    assert!(!(glob_at_bytes_with("a[/c", b"a/c", flat)));
    assert!(glob_at_bytes_with("a[b\\]", b"a[b]", flat));
    assert!(!(glob_at_bytes_with("a[b\\]", b"ab", flat)));
    assert!(glob_at_bytes_with("a\\[/]c", b"a[/]c", flat));
    assert!(!(glob_at_bytes_with("a\\[/]c", b"a/c", flat)));
    assert!(glob_at_bytes_with("*.{blood,rs}", b"a/b/c.blood", flat));
    assert!(glob_at_bytes_with("*.{blood,rs}", b"dir/x.rs", flat));
    assert!(glob_at_bytes_with("*.{blood,rs}", b"dir/.blood", flat));
    assert!(!(glob_at_bytes_with("*.{blood,rs}", b"a/b/c.txt", flat)));
    assert!(glob_at_bytes_with(
        "{src,pkg}/*.blood",
        b"src/a/b/c.blood",
        flat
    ));
    assert!(glob_at_bytes_with(
        "{src,pkg}/*.blood",
        b"pkg/x.blood",
        flat
    ));
    assert!(!(glob_at_bytes_with("{src,pkg}/*.blood", b"apps/x.blood", flat)));
    assert!(glob_at_bytes_with("a{[/x],y}b", b"a/b", flat));
    assert!(glob_at_bytes_with("a{[/x],y}b", b"axb", flat));
    assert!(glob_at_bytes_with("a{[/x],y}b", b"ayb", flat));
    assert!(glob_at_bytes_with("*.{blood,rs", b"dir/x.{blood,rs", flat));
    assert!(!(glob_at_bytes_with("*.{blood,rs", b"dir/x.blood", flat)));
    assert!(glob_at_bytes_with(
        "*.BLOOD",
        b"Dir/Sub/Main.blood",
        flat_ci
    ));
    assert!(glob_at_bytes_with("SRC/*.[CH]", b"src/a/b/foo.h", flat_ci));
    assert!(glob_at_bytes_with("A?C", b"a/c", flat_ci));
    assert!(glob_at_bytes_with("A[!x]B", b"a/b", flat_ci));
    assert!(!(glob_at_bytes_with("A[!x]B", b"aXb", flat_ci)));
    assert!(glob_at_bytes_with("A[/]B", b"a/b", flat_ci));
    assert!(glob_at_bytes_with("*.{BLOOD,RS}", b"Dir/Main.rs", flat_ci));
    Ok(())
}

// pkg/walk/walk_tests.blood:4633
/// glob_at_bytes_with cross_separator handles raw bytes, offsets, zero-alloc, and multi-star
#[test]
fn test_walk_tests_4633() -> Result<(), TestError> {
    let mut flat: GlobOptions = GlobOptions {
        cross_separator: true,
        case_insensitive: false,
    };
    let mut flat_ci: GlobOptions = GlobOptions {
        case_insensitive: true,
        cross_separator: true,
    };
    let mut raw: Bytes = Vec::<u8>::new();
    (raw).extend_from_slice(("dir/").as_bytes());
    (raw).push(0xffu8);
    (raw).push(b'/');
    (raw).push(0x00u8);
    (raw).extend_from_slice((".blood").as_bytes());
    let mut raw_v: &[u8] = (raw).as_slice();
    assert!(glob_at_bytes_with("*.blood", raw_v, flat));
    assert!(
        !(glob_at_bytes_with(
            "*.blood",
            raw_v,
            GlobOptions {
                case_insensitive: false,
                cross_separator: false
            }
        ))
    );
    assert!(glob_at_bytes_with("dir/?/*.blood", raw_v, flat));
    assert!(glob_at_bytes_with("DIR/?/*.BLOOD", raw_v, flat_ci));
    let mut path: &[u8] = b"pre/src/a/b.blood";
    assert!(glob_at_bytes_with(
        "src/*.blood",
        &(&(path)[4..path.len()]),
        flat
    ));
    assert!(
        !(glob_at_bytes_with(
            "src/*.blood",
            &(&(path)[4..path.len()]),
            GlobOptions {
                case_insensitive: false,
                cross_separator: false
            }
        ))
    );
    assert!(glob_at_flat(
        "xx*.blood",
        2usize,
        b"yy/a/b.blood",
        2usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at_flat(
        "xx*.{blood,rs}",
        2usize,
        b"yy/a/b.rs",
        2usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at_flat("a", 1usize, b"b", 1usize, CaseMode::Sensitive));
    assert!(
        !(glob_at_flat(
            "*.blood",
            99usize,
            b"a/b.blood",
            0usize,
            CaseMode::Sensitive
        ))
    );
    assert!(
        !(glob_at_flat(
            "*.blood",
            0usize,
            b"a/b.blood",
            99usize,
            CaseMode::Sensitive
        ))
    );
    assert!(walk_glob_bytes_with_zero_alloc(
        "*.blood",
        b"a/b/c.blood",
        flat
    ));
    assert!(
        !(walk_glob_bytes_with_zero_alloc(
            "*.blood",
            b"a/b/c.blood",
            GlobOptions {
                case_insensitive: false,
                cross_separator: false
            }
        ))
    );
    assert!(walk_glob_bytes_with_zero_alloc("a[!x]c", b"a/c", flat));
    assert!(walk_glob_bytes_with_zero_alloc(
        "*.{blood,rs}",
        b"a/b/c.blood",
        flat
    ));
    assert!(walk_glob_bytes_with_zero_alloc(
        "*.BLOOD",
        b"A/B/C.blood",
        flat_ci
    ));
    let mut pat: String =
        "*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*a/*b".to_owned();
    let mut hay: Bytes = Vec::<u8>::new();
    for _i in 0..200usize {
        (hay).extend_from_slice(("a/").as_bytes());
    }
    assert!(!(walk_glob_bytes_with_zero_alloc(&(pat), &((hay).as_slice()), flat)));
    (hay).push(b'b');
    assert!(walk_glob_bytes_with_zero_alloc(
        &(pat),
        &((hay).as_slice()),
        flat
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:4679
pub fn lower_ascii_str_sso_budget(mut s: &str) -> String {
    lower_ascii_str(s)
}

// pkg/walk/walk_tests.blood:4681
/// lower_ascii_into SIMD paths and lower_ascii_str SSO across boundaries and reuse
#[test]
fn test_walk_tests_4681() -> Result<(), TestError> {
    assert!((lower_ascii_str_sso_budget("Src/Main/App.Bld") == "src/main/app.bld"));
    assert!((lower_ascii_str_sso_budget("Src/Main/App/Module.Bld") == "src/main/app/module.bld"));
    let mut out: Bytes = Vec::<u8>::new();
    (out).extend_from_slice(("stale_prefix_to_clear").as_bytes());
    lower_ascii_into(&mut (out), ("").as_bytes());
    assert!(((out).len() == 0usize));
    let mut lens: [usize; 12] = [
        1usize, 7usize, 15usize, 16usize, 17usize, 31usize, 32usize, 33usize, 48usize, 63usize,
        64usize, 65usize,
    ];
    for n in (lens).iter().cloned() {
        let mut src: Bytes = Vec::<u8>::with_capacity(n);
        for k in 0usize..n {
            let mut r: usize = (k % 6usize);
            let mut b: u8 = if (r == 0usize) {
                64u8
            } else if (r == 1usize) {
                65u8
            } else if (r == 2usize) {
                90u8
            } else if (r == 3usize) {
                91u8
            } else if (r == 4usize) {
                97u8
            } else {
                0xc3u8
            };
            (src).push(b);
        }
        lower_ascii_into(&mut (out), &((src).as_slice()));
        assert!(((out).len() == n));
        let mut got: &[u8] = (out).as_slice();
        let mut sv: &[u8] = (src).as_slice();
        for k in 0usize..n {
            let mut exp: u8 = if ((sv)[k] >= 65u8) && ((sv)[k] <= 90u8) {
                ((sv)[k] + 32u8)
            } else {
                (sv)[k]
            };
            assert!(((got)[k] == exp));
        }
        let mut low_in: Bytes = Vec::<u8>::with_capacity(n);
        (low_in).extend_from_slice(got);
        lower_ascii_into(&mut (out), &((low_in).as_slice()));
        assert!((((out).len() == n) && std_bytes_eq(&((out).as_slice()), &((low_in).as_slice()))));
    }
    let mut all_b: Bytes = Vec::<u8>::with_capacity(256usize);
    for k in 0usize..256usize {
        (all_b).push((k as u8));
    }
    lower_ascii_into(&mut (out), &((all_b).as_slice()));
    assert!(((out).len() == 256usize));
    let mut ag: &[u8] = (out).as_slice();
    for k in 0usize..256usize {
        let mut exp: u8 = if (k >= 65usize) && (k <= 90usize) {
            ((k + 32usize) as u8)
        } else {
            (k as u8)
        };
        assert!(((ag)[k] == exp));
    }
    Ok(())
}

// pkg/walk/walk_tests.blood:4723
/// pure fast paths: has_seg_seq_in, glob_at_plain, try_ext_brace_match, and sort_raw_items
#[test]
fn test_walk_tests_4723() -> Result<(), TestError> {
    assert!(
        !(has_seg_seq_in(
            std_path_PathFlavor::Posix,
            b"cache",
            0usize,
            0usize,
            b"cache",
            0usize,
            5usize,
            b'e',
            CaseMode::Sensitive
        ))
    );
    assert!(has_seg_seq_in(
        std_path_PathFlavor::Posix,
        b"p/cache",
        0usize,
        7usize,
        b"cache",
        0usize,
        5usize,
        b'e',
        CaseMode::Sensitive
    ));
    assert!(
        !(has_seg_seq_in(
            std_path_PathFlavor::Posix,
            b"p/xcache",
            0usize,
            8usize,
            b"cache",
            0usize,
            5usize,
            b'e',
            CaseMode::Sensitive
        ))
    );
    assert!(
        !(has_seg_seq_in(
            std_path_PathFlavor::Posix,
            b"p/cachex",
            0usize,
            8usize,
            b"cache",
            0usize,
            5usize,
            b'e',
            CaseMode::Sensitive
        ))
    );
    assert!(has_seg_seq_in(
        std_path_PathFlavor::Windows,
        b"p\\a\\b",
        0usize,
        5usize,
        b"a/b",
        0usize,
        3usize,
        b'b',
        CaseMode::Sensitive
    ));
    assert!(
        !(has_seg_seq_in(
            std_path_PathFlavor::Posix,
            b"p\\a\\b",
            0usize,
            5usize,
            b"a/b",
            0usize,
            3usize,
            b'b',
            CaseMode::Sensitive
        ))
    );
    assert!(has_seg_seq_in(
        std_path_PathFlavor::Posix,
        b"X/CACHE",
        0usize,
        7usize,
        b"Cache",
        0usize,
        5usize,
        b'e',
        CaseMode::Insensitive
    ));
    assert!(((classify_rule("**/cache/**", true)).match_kind == MK_PATH_CONTAINS));
    assert!(((classify_rule("**///**", true)).match_kind == MK_GLOB));
    assert!(!(glob_at_plain(b"**///**", 0usize, b"a//b", 0usize, CaseMode::Sensitive)));
    assert!(glob_at_plain(
        b"**///**",
        0usize,
        b"a///b",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(!(glob_at_plain(b"**/a/**", 0usize, b"a", 0usize, CaseMode::Sensitive)));
    assert!(glob_at_plain(
        b"**/a/**",
        0usize,
        b"x/a/y",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.min.{js,css}",
            0usize,
            b"app.min.js",
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.min.{js,css}",
            0usize,
            b"x/app.min.js",
            0usize,
            CaseMode::Sensitive,
            false
        ),
        Some(false)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.min.{js,css}",
            0usize,
            b"x/app.min.js",
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.min.{js,css}",
            0usize,
            b"APP.MIN.CSS",
            0usize,
            CaseMode::Insensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{,js,}",
            0usize,
            b"a.js",
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match("*.{}", 0usize, b"a.", 0usize, CaseMode::Sensitive, true),
        None
    ));
    let mut slab: Bytes = Vec::<u8>::new();
    let mut items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
    let mut names: &[String] = &([
        "samepfx_09".to_owned(),
        "samepfx_02".to_owned(),
        "samepfx_00".to_owned(),
        "samepfx_".to_owned(),
        "samepfx_15".to_owned(),
        "samepfx_03".to_owned(),
        "samepfx_01".to_owned(),
        "samepfx_11".to_owned(),
        "samepfx_04".to_owned(),
        "samepfx_12".to_owned(),
        "samepfx_05".to_owned(),
        "samepfx_06".to_owned(),
        "samepfx_07".to_owned(),
        "samepfx_08".to_owned(),
        "samepfx_10".to_owned(),
        "samepfx_13".to_owned(),
        "samepfx_14".to_owned(),
        "samepfx_16".to_owned(),
        "samepfx_00".to_owned(),
        "a".to_owned(),
        "z".to_owned(),
    ]);
    for i in 0usize..names.len() {
        let mut nm: String = (names)[i].clone();
        let mut off: usize = (slab).len();
        (slab).extend_from_slice((nm).as_bytes());
        (items).push(RawDirItem {
            off: (off as u32),
            len: (nm.len() as u32),
            kind: std_sys_FileKind::File,
            hidden: false,
            ino: i,
            meta: BulkMeta {
                present: false,
                size: 0usize,
                disk: 0usize,
                mtime_ns: 0i64,
                mode: 0u16,
            },
        });
    }
    sort_raw_items(&((slab).as_slice()), &mut (items));
    let mut sv: &[u8] = (slab).as_slice();
    for i in 1usize..(items).len() {
        let mut a: RawDirItem = (items)[(i - 1usize)];
        let mut b: RawDirItem = (items)[i];
        let mut ord: Ordering = std_bytes_cmp(
            &(&(sv)[(a.off as usize)..((a.off as usize) + (a.len as usize))]),
            (&(sv)[(b.off as usize)..((b.off as usize) + (b.len as usize))]),
        );
        assert!(!(matches!(ord, Ordering::Greater)));
        if let Ordering::Equal = (ord) {
            assert!((a.ino < b.ino));
        };
    }
    let mut bx: Vec<Glob> = vec![Glob_parse("a{b,c/d}"), Glob_parse("foo{/,bar}")];
    let mut bsc: EntryScratch = EntryScratch_new();
    assert!(matches!(
        exclude_verdict_entry(
            &((bx).as_slice()),
            b"sub",
            b"ab",
            EntryKind::File,
            &mut (bsc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (bsc));
    assert!(matches!(
        exclude_verdict_entry(
            &((bx).as_slice()),
            b"sub",
            b"foo",
            EntryKind::Dir,
            &mut (bsc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (bsc));
    assert!(matches!(
        exclude_verdict_entry(
            &((bx).as_slice()),
            b"sub",
            b"foobar",
            EntryKind::File,
            &mut (bsc)
        ),
        Some(true)
    ));
    let mut s256: String = "*x{a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a}".to_owned();
    let mut s257: String = "*x{a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a,a}".to_owned();
    assert!(matches!(
        try_ext_brace_match(
            &(s256),
            0usize,
            ("xa").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            &(s257),
            0usize,
            ("xa").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        None
    ));
    assert!(!(Glob_matches(&(Glob_parse(&(s257))), "xa", EntryKind::File)));
    if let std_path_PathFlavor::Posix = (std_path_host_flavor()) {
        let mut ig_sl: Ignore = Ignore_empty();
        Ignore_add(&mut (ig_sl), "", "//*\n");
        assert!(matches!(
            Ignore_verdict(&(ig_sl), "/x", EntryKind::File),
            Some(true)
        ));
    };
    Ok(())
}

// pkg/walk/walk_tests.blood:4782
/// perf_w2: skip_class, posix LUT, bytes_eq_ci, find_byte_ci, seg_end_bytes, try_ext_brace_match
#[test]
fn test_walk_tests_4782() -> Result<(), TestError> {
    assert!((skip_class(b"[0-[:alpha:]]", 0usize, 13usize) == 12usize));
    assert!((skip_class(b"[0-[:alpha:]", 0usize, 12usize) == 12usize));
    assert!((skip_class(b"[0-[:alpha:]/x]", 0usize, 15usize) == 12usize));
    assert!((skip_class(b"[[:alpha:]-0]", 0usize, 13usize) == 13usize));
    assert!((skip_class(b"[a-\\[:alpha:]]", 0usize, 14usize) == 13usize));
    assert!((skip_class(b"[0-]", 0usize, 4usize) == 4usize));
    let mut cls_names: &[String] = &([
        "alnum".to_owned(),
        "alpha".to_owned(),
        "ascii".to_owned(),
        "blank".to_owned(),
        "cntrl".to_owned(),
        "digit".to_owned(),
        "graph".to_owned(),
        "lower".to_owned(),
        "print".to_owned(),
        "punct".to_owned(),
        "space".to_owned(),
        "upper".to_owned(),
        "word".to_owned(),
        "xdigit".to_owned(),
    ]);
    for i in 0usize..cls_names.len() {
        let mut nm: &[u8] = ((cls_names)[i]).as_bytes();
        assert!((posix_class_mask(nm, CaseMode::Sensitive) == (1u16 << (i as u16))));
    }
    assert!((posix_class_mask(b"", CaseMode::Sensitive) == 0u16));
    assert!((posix_class_mask(b"abc", CaseMode::Sensitive) == 0u16));
    assert!((posix_class_mask(b"alnumx", CaseMode::Sensitive) == 0u16));
    assert!((posix_class_mask(b"toolong", CaseMode::Sensitive) == 0u16));
    assert!((posix_class_mask(b"lower", CaseMode::Insensitive) == 0x0880u16));
    assert!((posix_class_mask(b"upper", CaseMode::Insensitive) == 0x0880u16));
    assert!((posix_class_mask(b"digit", CaseMode::Insensitive) == 0x0020u16));
    assert!((((POSIX_LUT)[0x41usize] & posix_class_mask(b"lower", CaseMode::Sensitive)) == 0u16));
    assert!((((POSIX_LUT)[0x41usize] & posix_class_mask(b"lower", CaseMode::Insensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x5fusize] & posix_class_mask(b"word", CaseMode::Sensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x5fusize] & posix_class_mask(b"punct", CaseMode::Sensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x09usize] & posix_class_mask(b"blank", CaseMode::Sensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x0ausize] & posix_class_mask(b"space", CaseMode::Sensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x0ausize] & posix_class_mask(b"blank", CaseMode::Sensitive)) == 0u16));
    assert!((((POSIX_LUT)[0x7fusize] & posix_class_mask(b"cntrl", CaseMode::Sensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x66usize] & posix_class_mask(b"xdigit", CaseMode::Sensitive)) != 0u16));
    assert!((((POSIX_LUT)[0x67usize] & posix_class_mask(b"xdigit", CaseMode::Sensitive)) == 0u16));
    assert!(
        !(glob_at_plain(
            b"[[:ascii:]]",
            0usize,
            &([0x80u8]),
            0usize,
            CaseMode::Sensitive
        ))
    );
    assert!(
        !(glob_at_plain(
            b"[[:print:]]",
            0usize,
            &([0xffu8]),
            0usize,
            CaseMode::Sensitive
        ))
    );
    assert!(glob_at_plain(
        b"[![:ascii:]]",
        0usize,
        &([0x80u8]),
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at_plain(
        b"[[:lower:]]",
        0usize,
        b"A",
        0usize,
        CaseMode::Insensitive
    ));
    assert!(glob_at_plain(
        b"[[:upper:]]",
        0usize,
        b"z",
        0usize,
        CaseMode::Insensitive
    ));
    assert!(glob_at_plain(
        b"[0-[:alpha:]/x]",
        0usize,
        b"5/x]",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(
        !(glob_at_plain(
            b"[0-[:alpha:]/x]",
            0usize,
            b"5",
            0usize,
            CaseMode::Sensitive
        ))
    );
    assert!(glob_at_bytes(
        "a{b,[0-[:alpha:]/x]}c",
        b"abc",
        CaseMode::Sensitive
    ));
    assert!(glob_at_bytes(
        "a{b,[0-[:alpha:]/x]}c",
        b"a5/x]c",
        CaseMode::Sensitive
    ));
    assert!(glob_at_bytes(
        "a{b,[0-[:alpha:]]}c",
        b"a5]c",
        CaseMode::Sensitive
    ));
    assert!(glob_at_plain(
        b"[[:alpha:]-0]",
        0usize,
        b"Z",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at_plain(
        b"[[:alpha:]-0]",
        0usize,
        b"-",
        0usize,
        CaseMode::Sensitive
    ));
    assert!(glob_at_plain(
        b"[[:alpha:]-0]",
        0usize,
        b"0",
        0usize,
        CaseMode::Sensitive
    ));
    let mut lens: &[usize] = &([
        0usize, 1usize, 15usize, 16usize, 17usize, 31usize, 32usize, 33usize, 48usize,
    ]);
    for n in (lens).iter().cloned() {
        let mut a: Bytes = Vec::<u8>::with_capacity(n);
        let mut b: Bytes = Vec::<u8>::with_capacity(n);
        for j in 0usize..n {
            let mut ch: u8 = (97u8 + ((j % 26usize) as u8));
            (a).push(ch);
            (b).push(if ((j & 1usize) == 0usize) {
                (ch - 32u8)
            } else {
                ch
            });
        }
        assert!(bytes_eq_ci(
            &((a).as_slice()),
            0usize,
            &((b).as_slice()),
            0usize,
            n
        ));
        if (n > 0usize) {
            let mut c: Bytes = (b).clone();
            let mut last: u8 = (c).as_bytes()[(n - 1usize)];
            (c).truncate((n - 1usize));
            (c).push(if ((last == 97u8) || (last == 65u8)) {
                98u8
            } else {
                97u8
            });
            assert!(!(bytes_eq_ci(&((a).as_slice()), 0usize, &((c).as_slice()), 0usize, n)));
        };
    }
    assert!(
        !(bytes_eq_ci(
            b"@@@@@@@@@@@@@@@@",
            0usize,
            b"````````````````",
            0usize,
            16usize
        ))
    );
    assert!(!(bytes_eq_ci(&([0xc0u8; 16]), 0usize, &([0xe0u8; 16]), 0usize, 16usize)));
    for n in ([
        15usize, 16usize, 17usize, 31usize, 32usize, 33usize, 65usize,
    ])
    .iter()
    .cloned()
    {
        let mut buf: Bytes = Vec::<u8>::with_capacity(n);
        for _ in 0usize..(n - 1usize) {
            (buf).push(97u8);
        }
        (buf).push(90u8);
        assert!((find_byte_ci(&((buf).as_slice()), 0usize, n, 122u8, true) == (n - 1usize)));
        assert!((find_byte_ci(&((buf).as_slice()), 0usize, n, 122u8, false) == n));
        assert!((find_byte_ci(&((buf).as_slice()), 0usize, n, 90u8, false) == (n - 1usize)));
        assert!((seg_end_bytes(&((buf).as_slice()), 0usize) == n));
        (buf).truncate((n - 1usize));
        (buf).push(47u8);
        assert!((seg_end_bytes(&((buf).as_slice()), 0usize) == (n - 1usize)));
    }
    assert!(matches!(
        try_ext_brace_match(
            "*.{a,,b}",
            0usize,
            b"foo.a,",
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(false)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{,,,}",
            0usize,
            b"foo,",
            0usize,
            CaseMode::Sensitive,
            true
        ),
        None
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{,,,}",
            0usize,
            b"foo.a",
            0usize,
            CaseMode::Sensitive,
            true
        ),
        None
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{caf\u{00e9},rs,go,ts,tsx,js,jsx,blood,md,txt}",
            0usize,
            ("x.caf\u{00e9}").as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match(
            "*.{caf\u{00e9},rs,go,ts,tsx,js,jsx,blood,md,txt}",
            0usize,
            ("x.caf\u{00c9}").as_bytes(),
            0usize,
            CaseMode::Insensitive,
            true
        ),
        Some(false)
    ));
    assert!(matches!(
        try_ext_brace_match("*{x,y}", 0usize, b"abx", 0usize, CaseMode::Sensitive, true),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match("*.{a,b}", 0usize, b"z.a", 0usize, CaseMode::Sensitive, true),
        Some(true)
    ));
    assert!(matches!(
        try_ext_brace_match("*.{a,b}", 0usize, b"za", 0usize, CaseMode::Sensitive, true),
        Some(false)
    ));
    let mut p250: String = String::with_capacity(260usize);
    (p250).push_str("*");
    for _ in 0usize..249usize {
        (p250).push_str("p");
    }
    (p250).push_str("{ok,no}");
    let mut t250: String = String::with_capacity(260usize);
    (t250).push_str("zz");
    for _ in 0usize..249usize {
        (t250).push_str("p");
    }
    (t250).push_str("ok");
    assert!(matches!(
        try_ext_brace_match(
            &(p250),
            0usize,
            (t250).as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    let mut p251: String = format!(
        "{}{}",
        "*p".to_owned(),
        (p250)[1usize..p250.len()].to_owned()
    );
    let mut t251: String = format!(
        "{}{}",
        "zzp".to_owned(),
        (t250)[2usize..t250.len()].to_owned()
    );
    assert!(matches!(
        try_ext_brace_match(
            &(p251),
            0usize,
            (t251).as_bytes(),
            0usize,
            CaseMode::Sensitive,
            true
        ),
        Some(true)
    ));
    Ok(())
}

// pkg/walk/walk_tests.blood:4887
/// perf_w2: partitioned general SIMD buckets, rewind, and raw UTF-8
#[test]
fn test_walk_tests_4887() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    let mut m0: (usize, usize) = Ignore_mark(&(ig));
    let mut body: String = String::with_capacity(4096usize);
    for i in 0usize..35usize {
        (body).push_str(&(format!("p{}_*\n*_s{}\n", i, i)));
    }
    for i in 0usize..10usize {
        (body).push_str(&(format!("*_mid{}_*\n**/dir{}/**\n", i, i)));
    }
    (body).push_str("build/out/**\ndist/rel/**\n[0-9]rest\n");
    Ignore_add_bytes_tiered_raw(
        &mut (ig),
        b"",
        BaseKind::UnderRoot,
        (body).as_bytes(),
        Tier::Gitignore,
    );
    assert!(((ig.gen_fb.idxs).len() == 35usize));
    assert!(((ig.gen_lb.idxs).len() == 35usize));
    assert!(((ig.gen_nc.idxs).len() == 10usize));
    assert!(((ig.gen_pc.idxs).len() == 10usize));
    assert!(((ig.gen_pf.idxs).len() == 2usize));
    assert!(((ig.gen_rest).len() == 1usize));
    let mut sc: EntryScratch = EntryScratch_new();
    for i in ([0usize, 15usize, 16usize, 31usize, 32usize, 34usize])
        .iter()
        .cloned()
    {
        EntryScratch_reset(&mut (sc));
        assert!(matches!(
            ignore_verdict_ranked_entry_in(
                std_path_PathFlavor::Posix,
                &(ig),
                b"src",
                (format!("p{}_hit", i)).as_bytes(),
                EntryKind::File,
                false,
                &mut (sc)
            ),
            Some((_, true))
        ));
        EntryScratch_reset(&mut (sc));
        assert!(matches!(
            ignore_verdict_ranked_entry_in(
                std_path_PathFlavor::Posix,
                &(ig),
                b"src",
                (format!("hit_s{}", i)).as_bytes(),
                EntryKind::File,
                false,
                &mut (sc)
            ),
            Some((_, true))
        ));
    }
    for i in ([0usize, 3usize, 4usize, 7usize, 8usize, 9usize])
        .iter()
        .cloned()
    {
        EntryScratch_reset(&mut (sc));
        assert!(matches!(
            ignore_verdict_ranked_entry_in(
                std_path_PathFlavor::Posix,
                &(ig),
                b"src",
                (format!("x_mid{}_y", i)).as_bytes(),
                EntryKind::File,
                false,
                &mut (sc)
            ),
            Some((_, true))
        ));
        EntryScratch_reset(&mut (sc));
        assert!(matches!(
            ignore_verdict_ranked_entry_in(
                std_path_PathFlavor::Posix,
                &(ig),
                (format!("a/dir{}/b", i)).as_bytes(),
                ("f.txt").as_bytes(),
                EntryKind::File,
                false,
                &mut (sc)
            ),
            Some((_, true))
        ));
    }
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(ig),
            b"src",
            b"7rest",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(ig),
            b"",
            b"build/out/a.o",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(ig),
            b"",
            b"x/dir5/a.o",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(ig),
            b"x/dir5",
            b"a.o",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    let mut igi: Ignore = Ignore_empty();
    Ignore_set_fold(&mut (igi), CaseMode::Insensitive);
    Ignore_add(
        &mut (igi),
        "",
        "p16_*\n*_s16\n*_mid4_*\n**/dir4/**\nbuild/out/**\n",
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(igi),
            b"src",
            b"P16_X",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(igi),
            b"src",
            b"X_S16",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(igi),
            b"src",
            b"X_MID4_Y",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(igi),
            b"A/DIR4",
            b"f",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(igi),
            b"BUILD/OUT",
            b"f",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    let mut m1: (usize, usize) = Ignore_mark(&(ig));
    Ignore_add(
        &mut (ig),
        "sub",
        "extra_*\n*_end\n*_z_*\n**/q/**\n!p0_hit\n",
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(ig),
            b"sub",
            b"p0_hit",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, false))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(ig),
            b"sub",
            b"extra_1",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    Ignore_rewind(&mut (ig), m1);
    assert!(((ig.gen_fb.idxs).len() == 35usize));
    assert!(((ig.gen_lb.idxs).len() == 35usize));
    assert!(((ig.gen_nc.idxs).len() == 10usize));
    assert!(((ig.gen_pc.idxs).len() == 10usize));
    Ignore_rewind(&mut (ig), m0);
    assert!(((ig.gen_fb.idxs).len() == 0usize));
    assert!(((ig.gen_lb.idxs).len() == 0usize));
    assert!(((ig.gen_pf.idxs).len() == 0usize));
    assert!(((ig.gen_nc.idxs).len() == 0usize));
    assert!(((ig.gen_pc.idxs).len() == 0usize));
    assert!(((ig.gen_rest).len() == 0usize));
    assert!((ig.max_tier == 0u8));
    let mut raw_ig: Ignore = Ignore_empty();
    let mut raw_bytes: Bytes = Vec::<u8>::new();
    (raw_bytes).extend_from_slice(&([0xefu8, 0xbbu8, 0xbfu8]));
    (raw_bytes).extend_from_slice(("ok.tmp\n").as_bytes());
    (raw_bytes).extend_from_slice(&([98u8, 97u8, 100u8, 0xffu8, 10u8]));
    Ignore_add_bytes_tiered_raw(
        &mut (raw_ig),
        b"",
        BaseKind::UnderRoot,
        &((raw_bytes).as_slice()),
        Tier::FdIgnore,
    );
    assert!((raw_ig.max_tier == 5u8));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(raw_ig),
            b"",
            b"ok.tmp",
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        ignore_verdict_ranked_entry_in(
            std_path_PathFlavor::Posix,
            &(raw_ig),
            b"",
            &([98u8, 97u8, 100u8, 0xffu8]),
            EntryKind::File,
            false,
            &mut (sc)
        ),
        Some((_, true))
    ));
    Ignore_rewind(&mut (raw_ig), (0usize, 0usize));
    assert!((raw_ig.max_tier == 0u8));
    Ok(())
}

// pkg/walk/walk_tests.blood:4966
/// perf_w2: heapsort fallback and DigBank bank_publish recycling
#[test]
fn test_walk_tests_4966() -> Result<(), TestError> {
    let mut slab: Bytes = Vec::<u8>::new();
    let mut items: Vec<RawDirItem> = vec![];
    let mut vals: &[String] = &([
        "delta".to_owned(),
        "alpha".to_owned(),
        "charlie".to_owned(),
        "alpha".to_owned(),
        "bravo".to_owned(),
        "echo".to_owned(),
        "alpha".to_owned(),
        "foxtrot".to_owned(),
    ]);
    let mut kv_vec: Vec<SortKey> = vec![];
    for i in 0usize..vals.len() {
        let mut s: String = (vals)[i].clone();
        let mut off: usize = (slab).len();
        (slab).extend_from_slice((s).as_bytes());
        (items).push(RawDirItem {
            off: (off as u32),
            len: (s.len() as u32),
            kind: std_sys_FileKind::File,
            hidden: false,
            ino: i,
            meta: BulkMeta {
                present: false,
                size: 0usize,
                disk: 0usize,
                mtime_ns: 0i64,
                mode: 0u16,
            },
        });
        (kv_vec).push(SortKey {
            prefix: prefix_be8(&((slab).as_slice()), off, s.len()),
            idx: (i as u32),
        });
    }
    let mut n: usize = (kv_vec).len();
    let mut kv: &mut [SortKey] = {
        let end = n;
        &mut (kv_vec)[0usize..end]
    };
    let mut iv_ro: &[RawDirItem] = (items).as_slice();
    let mut s: usize = (n >> 1usize);
    while (s > 0usize) {
        s -= 1usize;
        sift_down_keys(&((slab).as_slice()), &(iv_ro), &mut (kv), s, n);
    }
    let mut e: usize = n;
    while (e > 1usize) {
        e -= 1usize;
        swap_key(&mut (kv), 0usize, e);
        sift_down_keys(&((slab).as_slice()), &(iv_ro), &mut (kv), 0usize, e);
    }
    assert!(
        (((((kv)[0usize]).idx == 1u32) && (((kv)[1usize]).idx == 3u32))
            && (((kv)[2usize]).idx == 6u32))
    );
    assert!(
        (((((kv)[3usize]).idx == 4u32) && (((kv)[4usize]).idx == 2u32))
            && (((kv)[5usize]).idx == 0u32))
    );
    assert!(((((kv)[6usize]).idx == 5u32) && (((kv)[7usize]).idx == 7u32)));
    let mut bank: DigBank = DigBank_new();
    let mut id1: usize = bank_publish(&mut (bank), DirIgnore_root(true), 1usize, 0usize);
    assert!((DigBank_live_slots(&(bank)) == 1usize));
    let mut id2: usize = bank_publish(&mut (bank), DirIgnore_root(false), 0usize, id1);
    assert!(((id2 == 0usize) && (DigBank_live_slots(&(bank)) == 0usize)));
    let mut id3: usize = bank_publish(&mut (bank), DirIgnore_root(true), 2usize, 0usize);
    assert!((DigBank_live_slots(&(bank)) == 1usize));
    let mut id4: usize = bank_publish(&mut (bank), DirIgnore_root(false), 1usize, id3);
    assert!((DigBank_live_slots(&(bank)) == 2usize));
    let _ = DigBank_take(&mut (bank), id3);
    let _ = DigBank_take(&mut (bank), id4);
    assert!((DigBank_live_slots(&(bank)) == 0usize));
    Ok(())
}

// pkg/walk/walk_tests.blood:5002
pub fn dig_with_tiered_rule(mut pat: &str, mut tier: Tier) -> DirIgnore {
    let mut ig: Ignore = Ignore_empty();
    Ignore_add_tiered(&mut (ig), "", BaseKind::UnderRoot, pat, tier);
    DirIgnore {
        in_repo: true,
        hide_root_git: false,
        ig_slot: vec![ig.clone()],
    }
}

// pkg/walk/walk_tests.blood:5008
pub fn make_linux_dirent(mut ino_lo: u8, mut rl: u16, mut dtype: u8, mut tail: &[u8]) -> Bytes {
    let mut buf: Bytes = Vec::<u8>::with_capacity((19usize + tail.len()));
    (buf).push(ino_lo);
    (buf).extend_from_slice(&([0u8; 15]));
    (buf).push(((rl & 0xffu16) as u8));
    (buf).push(((rl >> 8u16) as u8));
    (buf).push(dtype);
    (buf).extend_from_slice(tail);
    buf.clone()
}

// pkg/walk/walk_tests.blood:5019
pub fn linux_chunk_rc(
    mut dir: &std_os_DirFd,
    mut cfg: RawListConfig,
    mut buf: &Bytes,
    mut filled: usize,
) -> i32 {
    let mut st: std_sys_CStat = std_sys_zero_stat();
    let mut dm: DirMeta = DirMeta {
        local_git: None,
        has_gitignore: false,
        has_ignore: false,
        has_rgignore: false,
        has_fdignore: false,
    };
    let mut names: Bytes = Vec::<u8>::new();
    let mut items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
    match (|| -> Result<_, Errno> {
        Ok({
            (list_dir_linux_chunk(
                &(*dir),
                cfg,
                &(|_leaf| true),
                &(*buf),
                filled,
                &mut (st),
                &mut (dm),
                &mut (names),
                &mut (items),
            ))?;
            0i32
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => code,
    }
}

// pkg/walk/walk_tests.blood:5032
pub fn check_sift_case(mut vals: &[String], mut want: &[u32]) -> () {
    let mut slab: Bytes = Vec::<u8>::new();
    let mut items: Vec<RawDirItem> = vec![];
    let mut kv_vec: Vec<SortKey> = vec![];
    for i in 0usize..vals.len() {
        let mut s: String = (vals)[i].clone();
        let mut off: usize = (slab).len();
        (slab).extend_from_slice((s).as_bytes());
        (items).push(RawDirItem {
            off: (off as u32),
            len: (s.len() as u32),
            kind: std_sys_FileKind::File,
            hidden: false,
            ino: i,
            meta: BulkMeta {
                present: false,
                size: 0usize,
                disk: 0usize,
                mtime_ns: 0i64,
                mode: 0u16,
            },
        });
        (kv_vec).push(SortKey {
            prefix: prefix_be8(&((slab).as_slice()), off, s.len()),
            idx: (i as u32),
        });
    }
    let mut n: usize = (kv_vec).len();
    let mut kv: &mut [SortKey] = {
        let end = n;
        &mut (kv_vec)[0usize..end]
    };
    let mut iv_ro: &[RawDirItem] = (items).as_slice();
    if (n <= 1usize) {
        sift_down_keys(&((slab).as_slice()), &(iv_ro), &mut (kv), 0usize, n);
    };
    let mut s: usize = (n >> 1usize);
    while (s > 0usize) {
        s -= 1usize;
        sift_down_keys(&((slab).as_slice()), &(iv_ro), &mut (kv), s, n);
    }
    let mut e: usize = n;
    while (e > 1usize) {
        e -= 1usize;
        swap_key(&mut (kv), 0usize, e);
        sift_down_keys(&((slab).as_slice()), &(iv_ro), &mut (kv), 0usize, e);
    }
    for i in 0usize..n {
        assert!((((kv)[i]).idx == (want)[i]));
    }
    sort_raw_items(&((slab).as_slice()), &mut (items));
    for i in 0usize..n {
        assert!((((items)[i]).ino == ((want)[i] as usize)));
    }
}

// pkg/walk/walk_tests.blood:5054
/// perf_w2_r2: RootIgnore.entry_verdict max_tier, update sites, and rewind
#[test]
fn test_walk_tests_5054() -> Result<(), TestError> {
    let mut sc: EntryScratch = EntryScratch_new();
    let mut dig_git: DirIgnore = dig_with_tiered_rule("*.tmp\n", Tier::Gitignore);
    let mut dig_rg: DirIgnore = dig_with_tiered_rule("*.tmp\n", Tier::Rgignore);
    let mut dig_ig_pos: DirIgnore = dig_with_tiered_rule("*.tmp\n", Tier::Ignore);
    let mut dig_ig_neg: DirIgnore = dig_with_tiered_rule("!x.tmp\n", Tier::Ignore);
    let mut dig_other_rg: DirIgnore = dig_with_tiered_rule("*.other\n", Tier::Rgignore);
    let mut dig_empty: DirIgnore = DirIgnore_root(true);
    let mut ig_utf8: Ignore = Ignore_empty();
    assert!((ig_utf8.max_tier == 0u8));
    Ignore_add_tiered(
        &mut (ig_utf8),
        "",
        BaseKind::UnderRoot,
        "!x.tmp\n",
        Tier::Ignore,
    );
    assert!(
        ((((ig_utf8.rules).len() == 1usize) && ((ig_utf8.raw_rules).len() == 0usize))
            && (ig_utf8.max_tier == 3u8))
    );
    let mut ri_utf8: RootIgnore = RootIgnore {
        root: ig_utf8.clone(),
        global: Ignore_empty(),
        custom: Ignore_empty(),
        in_repo: true,
        custom_on: true,
        custom_fold: false,
    };
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_git),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_ig_pos),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    let mut ri_tie: RootIgnore = RootIgnore_empty();
    ri_tie.in_repo = true;
    Ignore_add_tiered(
        &mut (ri_tie.root),
        "",
        BaseKind::UnderRoot,
        "*.tmp\n",
        Tier::Ignore,
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_tie),
            &(dig_ig_neg),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_rg),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    let mut m_before_fd: (usize, usize) = Ignore_mark(&(ri_utf8.root));
    Ignore_add_tiered(
        &mut (ri_utf8.root),
        "",
        BaseKind::UnderRoot,
        "unrelated.fd\n",
        Tier::FdIgnore,
    );
    assert!((ri_utf8.root.max_tier == 5u8));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_rg),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    Ignore_add_tiered(
        &mut (ri_utf8.root),
        "",
        BaseKind::UnderRoot,
        "!x.tmp\n",
        Tier::FdIgnore,
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_rg),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_git),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    Ignore_rewind(&mut (ri_utf8.root), m_before_fd);
    assert!((ri_utf8.root.max_tier == 3u8));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_rg),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_utf8),
            &(dig_other_rg),
            b"sub",
            b"x.tmp",
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    let mut raw_rule3: Bytes = raw_byte_name("!x", 0xffu8, ".tmp\n");
    let mut raw_name3: Bytes = raw_byte_name("x", 0xffu8, ".tmp");
    let mut ig_raw: Ignore = Ignore_empty();
    Ignore_add_bytes_tiered_raw(
        &mut (ig_raw),
        b"",
        BaseKind::UnderRoot,
        &((raw_rule3).as_slice()),
        Tier::Ignore,
    );
    assert!(
        ((((ig_raw.rules).len() == 0usize) && ((ig_raw.raw_rules).len() == 1usize))
            && (ig_raw.max_tier == 3u8))
    );
    let mut ri_raw: RootIgnore = RootIgnore {
        root: ig_raw.clone(),
        global: Ignore_empty(),
        custom: Ignore_empty(),
        in_repo: true,
        custom_on: true,
        custom_fold: false,
    };
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_raw),
            &(dig_git),
            b"sub",
            &((raw_name3).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    let mut raw_rule5: Bytes = raw_byte_name("!y", 0xffu8, ".tmp\n");
    let mut raw_name5: Bytes = raw_byte_name("y", 0xffu8, ".tmp");
    Ignore_add_bytes_tiered_raw(
        &mut (ri_raw.root),
        b"",
        BaseKind::UnderRoot,
        &((raw_rule5).as_slice()),
        Tier::FdIgnore,
    );
    assert!(
        ((((ri_raw.root.rules).len() == 0usize) && ((ri_raw.root.raw_rules).len() == 2usize))
            && (ri_raw.root.max_tier == 5u8))
    );
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_raw),
            &(dig_rg),
            b"sub",
            &((raw_name5).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    let mut keep_rule: Bytes = raw_byte_name("!keep", 0xffu8, ".raw\n");
    let mut keep_name: Bytes = raw_byte_name("keep", 0xffu8, ".raw");
    let mut drop_rule: Bytes = raw_byte_name("drop", 0xffu8, ".raw\n");
    let mut drop_name: Bytes = raw_byte_name("drop", 0xffu8, ".raw");
    let mut ig_rw: Ignore = Ignore_empty();
    Ignore_add_bytes_tiered_raw(
        &mut (ig_rw),
        b"",
        BaseKind::UnderRoot,
        &((keep_rule).as_slice()),
        Tier::Ignore,
    );
    let mut m_raw: (usize, usize) = Ignore_mark(&(ig_rw));
    assert!(
        ((((m_raw.0 == 1usize) && (m_raw.1 == 0usize)) && ((ig_rw.raw_rules).len() == 1usize))
            && (ig_rw.max_tier == 3u8))
    );
    let mut bulk: String = String::with_capacity(2048usize);
    for k in 0usize..30usize {
        (bulk).push_str(&(format!("ex{}\n*.e{}\n", k, k)));
    }
    for k in 0usize..10usize {
        (bulk).push_str(&(format!("gp{}_*\n", k)));
    }
    Ignore_add_tiered(
        &mut (ig_rw),
        "",
        BaseKind::UnderRoot,
        &(bulk),
        Tier::FdIgnore,
    );
    Ignore_add_bytes_tiered_raw(
        &mut (ig_rw),
        b"",
        BaseKind::UnderRoot,
        &((drop_rule).as_slice()),
        Tier::FdIgnore,
    );
    assert!(
        ((((ig_rw.rules).len() == 70usize) && ((ig_rw.raw_rules).len() == 2usize))
            && (ig_rw.max_tier == 5u8))
    );
    assert!(
        ((((ig_rw.exact).len() == 30usize) && ((ig_rw.ext).len() == 30usize))
            && ((ig_rw.gen_fb.idxs).len() == 10usize))
    );
    Ignore_rewind(&mut (ig_rw), m_raw);
    assert!(
        ((((ig_rw.bases).len() == 1usize) && ((ig_rw.rules).len() == 0usize))
            && ((ig_rw.raw_rules).len() == 1usize))
    );
    assert!((ig_rw.max_tier == 3u8));
    assert!(
        (((((ig_rw.exact).len() == 0usize) && ((ig_rw.ext).len() == 0usize))
            && ((ig_rw.general).len() == 0usize))
            && ((ig_rw.gen_fb.idxs).len() == 0usize))
    );
    assert!(
        (((ig_rw.exact_files == 0usize) && (ig_rw.ext_files == 0usize))
            && (ig_rw.general_files == 0usize))
    );
    let mut dig_raw_git: DirIgnore = dig_with_tiered_rule("*.raw\n", Tier::Gitignore);
    let mut ri_rw: RootIgnore = RootIgnore {
        root: ig_rw.clone(),
        global: Ignore_empty(),
        custom: Ignore_empty(),
        in_repo: true,
        custom_on: true,
        custom_fold: false,
    };
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_rw),
            &(dig_raw_git),
            b"sub",
            &((keep_name).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        Some(false)
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_rw),
            &(dig_empty),
            b"",
            b"ex0",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_rw),
            &(dig_empty),
            b"",
            b"a.e0",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_rw),
            &(dig_empty),
            b"",
            b"gp0_x",
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    EntryScratch_reset(&mut (sc));
    assert!(matches!(
        RootIgnore_entry_verdict(
            &(ri_rw),
            &(dig_empty),
            b"",
            &((drop_name).as_slice()),
            EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    let mut mixed0: Bytes = Vec::<u8>::new();
    (mixed0).extend_from_slice(("seed.tmp\n").as_bytes());
    (mixed0).extend_from_slice(&((keep_rule).as_slice()));
    let mut ig_rb: Ignore = Ignore_empty();
    Ignore_add_bytes_tiered_raw(
        &mut (ig_rb),
        b"",
        BaseKind::UnderRoot,
        &((mixed0).as_slice()),
        Tier::Ignore,
    );
    assert!(
        ((((ig_rb.rules).len() == 1usize) && ((ig_rb.raw_rules).len() == 1usize))
            && (ig_rb.max_tier == 3u8))
    );
    Ignore_add_tiered(
        &mut (ig_rb),
        "",
        BaseKind::UnderRoot,
        &(bulk),
        Tier::FdIgnore,
    );
    assert!((((ig_rb.rules).len() == 71usize) && (ig_rb.max_tier == 5u8)));
    Ignore_rewind(&mut (ig_rb), (1usize, 0usize));
    assert!(
        ((((ig_rb.rules).len() == 0usize) && ((ig_rb.raw_rules).len() == 1usize))
            && (ig_rb.max_tier == 3u8))
    );
    let mut ig_rb_u: Ignore = Ignore_empty();
    Ignore_add_tiered(
        &mut (ig_rb_u),
        "",
        BaseKind::UnderRoot,
        "a.tmp\nb.tmp\n",
        Tier::Gitignore,
    );
    Ignore_add_tiered(
        &mut (ig_rb_u),
        "",
        BaseKind::UnderRoot,
        "c.tmp\n",
        Tier::FdIgnore,
    );
    assert!((ig_rb_u.max_tier == 5u8));
    Ignore_rewind(&mut (ig_rb_u), (1usize, 1usize));
    assert!((((ig_rb_u.rules).len() == 1usize) && (ig_rb_u.max_tier == 2u8)));
    Ignore_rewind(&mut (ig_rb_u), (0usize, 0usize));
    assert!((ig_rb_u.max_tier == 0u8));
    Ok(())
}

// pkg/walk/walk_tests.blood:5159
/// perf_w2_r2: sift_down_keys n=0..=3, qsort depth-0 fallback, and sort_raw_items
#[test]
fn test_walk_tests_5159() -> Result<(), TestError> {
    check_sift_case(&([]), &([]));
    check_sift_case(&(["only".to_owned()]), &([0u32]));
    check_sift_case(&(["a".to_owned(), "b".to_owned()]), &([0u32, 1u32]));
    check_sift_case(&(["b".to_owned(), "a".to_owned()]), &([1u32, 0u32]));
    check_sift_case(&(["eq".to_owned(), "eq".to_owned()]), &([0u32, 1u32]));
    check_sift_case(
        &(["a".to_owned(), "b".to_owned(), "c".to_owned()]),
        &([0u32, 1u32, 2u32]),
    );
    check_sift_case(
        &(["a".to_owned(), "c".to_owned(), "b".to_owned()]),
        &([0u32, 2u32, 1u32]),
    );
    check_sift_case(
        &(["b".to_owned(), "a".to_owned(), "c".to_owned()]),
        &([1u32, 0u32, 2u32]),
    );
    check_sift_case(
        &(["b".to_owned(), "c".to_owned(), "a".to_owned()]),
        &([2u32, 0u32, 1u32]),
    );
    check_sift_case(
        &(["c".to_owned(), "a".to_owned(), "b".to_owned()]),
        &([1u32, 2u32, 0u32]),
    );
    check_sift_case(
        &(["c".to_owned(), "b".to_owned(), "a".to_owned()]),
        &([2u32, 1u32, 0u32]),
    );
    check_sift_case(
        &(["b".to_owned(), "a".to_owned(), "a".to_owned()]),
        &([1u32, 2u32, 0u32]),
    );
    check_sift_case(
        &(["a".to_owned(), "b".to_owned(), "a".to_owned()]),
        &([0u32, 2u32, 1u32]),
    );
    check_sift_case(
        &(["a".to_owned(), "a".to_owned(), "a".to_owned()]),
        &([0u32, 1u32, 2u32]),
    );
    let mut slab21: Bytes = Vec::<u8>::new();
    let mut items21: Vec<RawDirItem> = vec![];
    let mut kv21_vec: Vec<SortKey> = vec![];
    for i in 0usize..21usize {
        let mut ch: u8 = (117u8 - ((i / 3usize) as u8));
        let mut off: usize = (slab21).len();
        (slab21).extend_from_slice(("samepfx_").as_bytes());
        (slab21).push(ch);
        (items21).push(RawDirItem {
            off: (off as u32),
            len: 9u32,
            kind: std_sys_FileKind::File,
            hidden: false,
            ino: i,
            meta: BulkMeta {
                present: false,
                size: 0usize,
                disk: 0usize,
                mtime_ns: 0i64,
                mode: 0u16,
            },
        });
        (kv21_vec).push(SortKey {
            prefix: prefix_be8(&((slab21).as_slice()), off, 9usize),
            idx: (i as u32),
        });
    }
    let mut kv21: &mut [SortKey] = {
        let end = 21usize;
        &mut (kv21_vec)[0usize..end]
    };
    let mut iv21: &[RawDirItem] = (items21).as_slice();
    assert!(
        !(qsort_keys(
            &((slab21).as_slice()),
            &(iv21),
            &mut (kv21),
            0usize,
            21usize,
            0usize
        ))
    );
    let mut s21: usize = (21usize >> 1usize);
    while (s21 > 0usize) {
        s21 -= 1usize;
        sift_down_keys(&((slab21).as_slice()), &(iv21), &mut (kv21), s21, 21usize);
    }
    let mut e21: usize = 21usize;
    while (e21 > 1usize) {
        e21 -= 1usize;
        swap_key(&mut (kv21), 0usize, e21);
        sift_down_keys(&((slab21).as_slice()), &(iv21), &mut (kv21), 0usize, e21);
    }
    let mut sv21: &[u8] = (slab21).as_slice();
    for i in 1usize..21usize {
        assert!(key_lt(sv21, &(iv21), (kv21)[(i - 1usize)], (kv21)[i]));
    }
    sort_raw_items(sv21, &mut (items21));
    for i in 0usize..21usize {
        assert!((((items21)[i]).ino == (((kv21)[i]).idx as usize)));
    }
    Ok(())
}

// pkg/walk/walk_tests.blood:5202
pub fn check_skip_closed(mut p: &str, mut probe: u8, mut want: usize) -> () {
    assert!((skip_class((p).as_bytes(), 0usize, (*p).len()) == want));
    assert!(match match_class_impl(
        (p).as_bytes(),
        0usize,
        (*p).len(),
        probe,
        CaseMode::Sensitive,
        false
    ) {
        ClassStep::Matched { next: next } => {
            (next == want)
        }
        _ => {
            false
        }
    });
}

// pkg/walk/walk_tests.blood:5210
/// perf_w2_r2: skip_class parity on dash-bracket and POSIX-class cases
#[test]
fn test_walk_tests_5210() -> Result<(), TestError> {
    let mut pat: String = "**/a/[0-[:alpha:]/b]".to_owned();
    assert!((skip_class((pat).as_bytes(), 5usize, pat.len()) == 17usize));
    assert!((pat_seg_end((pat).as_bytes(), 5usize) == 17usize));
    assert!((pat_leaf_start(&(pat), 0usize) == 18usize));
    assert!(glob_at_bytes(&(pat), b"x/a/5/b]", CaseMode::Sensitive));
    assert!(!(glob_at_bytes(&(pat), b"x/a/5/b", CaseMode::Sensitive)));
    assert!(!(glob_at_bytes(&(pat), b"x/a/5", CaseMode::Sensitive)));
    let mut g: Glob = Glob_parse(&(pat));
    assert!(Glob_matches(&(g), "x/a/5/b]", EntryKind::File));
    assert!(!(Glob_matches(&(g), "x/a/5/b", EntryKind::File)));
    assert!(!(Glob_matches(&(g), "x/a/5", EntryKind::File)));
    let mut ig: Ignore = Ignore_empty();
    Ignore_add(&mut (ig), "", "[0-[:alpha:]/b]\n");
    assert!(matches!(
        Ignore_verdict(&(ig), "5/b]", EntryKind::File),
        Some(true)
    ));
    assert!(matches!(
        Ignore_verdict(&(ig), "sub/5/b]", EntryKind::File),
        None
    ));
    assert!(matches!(
        Ignore_verdict(&(ig), "5/b", EntryKind::File),
        None
    ));
    check_skip_closed("[0-[:alpha:]]", 53u8, 12usize);
    check_skip_closed("[0-[:alpha:]", 53u8, 12usize);
    check_skip_closed("[0-[:alpha:]/x]", 53u8, 12usize);
    check_skip_closed("[0-[:alpha:]/b]", 53u8, 12usize);
    check_skip_closed("[0-[:digit:]/x]", 53u8, 12usize);
    check_skip_closed("[!0-[:digit:]/x]", 122u8, 13usize);
    check_skip_closed("[^0-[:alpha:]]", 122u8, 13usize);
    check_skip_closed("[--[:alpha:]]", 48u8, 12usize);
    check_skip_closed("[--[:alpha:]/b]", 48u8, 12usize);
    check_skip_closed("[0-[::]]", 53u8, 7usize);
    check_skip_closed("[[:alpha:]-z]", 90u8, 13usize);
    check_skip_closed("[]-a]", 95u8, 5usize);
    check_skip_closed("[!-a]", 122u8, 5usize);
    check_skip_closed("[a-b-c]", 99u8, 7usize);
    assert!((skip_class(b"[a-\\]]", 0usize, 6usize) == 6usize));
    assert!(matches!(
        match_class_impl(b"[a-\\]]", 0usize, 6usize, 97u8, CaseMode::Sensitive, false),
        ClassStep::NoMatch
    ));
    assert!((skip_class(b"[a-\\\\]", 0usize, 6usize) == 6usize));
    assert!(matches!(
        match_class_impl(
            b"[a-\\\\]",
            0usize,
            6usize,
            97u8,
            CaseMode::Sensitive,
            false
        ),
        ClassStep::NoMatch
    ));
    let mut unclosed: &[String] = &(["[a-\\".to_owned(), "[a-".to_owned(), "[0-[".to_owned()]);
    for i in 0usize..unclosed.len() {
        let mut u: String = (unclosed)[i].clone();
        assert!((skip_class((u).as_bytes(), 0usize, u.len()) == 1usize));
        assert!(matches!(
            match_class_impl(
                (u).as_bytes(),
                0usize,
                u.len(),
                97u8,
                CaseMode::Sensitive,
                false
            ),
            ClassStep::Literal
        ));
    }
    Ok(())
}

// pkg/walk/walk_tests.blood:5258
/// perf_w2_r2: list_dir_linux_chunk malformed framing and boundary records
#[test]
fn test_walk_tests_5258() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut dir: std_os_DirFd = std_os_DirFd_from_raw(sys::AT_FDCWD);
            defer!({
                let _: i32 = std_os_DirFd_into_raw(dir.clone());
            });
            let mut cfg: RawListConfig = RawListConfig {
                scan_ignore_dots: true,
                sort_entries: false,
                drop_hidden: false,
                files_and_dirs_only: false,
                drop_hidden_dirs: false,
                nul_terminate: false,
                filter_files: false,
                follow: false,
                want_meta: false,
            };
            let mut st: std_sys_CStat = std_sys_zero_stat();
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 21u16, 8u8, &([97u8, 0u8]))),
                    22usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 20u16, 8u8, &([97u8, 0u8]))),
                    20usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 19u16, 8u8, &([97u8, 0u8]))),
                    21usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 20u16, 8u8, &([97u8, 0u8]))),
                    21usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 24u16, 8u8, &([97u8, 0u8, 0u8]))),
                    22usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 21u16, 8u8, &([0u8, 0u8]))),
                    21usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 21u16, 4u8, &([46u8, 46u8]))),
                    21usize
                ) == sys::EINVAL)
            );
            assert!(
                (linux_chunk_rc(
                    &(dir),
                    cfg,
                    &(make_linux_dirent(1u8, 24u16, 8u8, &([97u8, 98u8, 99u8, 100u8, 101u8]))),
                    24usize
                ) == sys::EINVAL)
            );
            assert!((linux_chunk_rc(&(dir), cfg, &(Vec::<u8>::new()), 0usize) == 0i32));
            let mut chunk: Bytes = make_linux_dirent(1u8, 21u16, 4u8, &([46u8, 0u8]));
            let mut rec_dotdot: Bytes = make_linux_dirent(2u8, 22u16, 4u8, &([46u8, 46u8, 0u8]));
            let mut rec_a: Bytes = make_linux_dirent(42u8, 21u16, 8u8, &([97u8, 0u8]));
            let mut rec_ig: Bytes = make_linux_dirent(
                7u8,
                27u16,
                8u8,
                &([46u8, 105u8, 103u8, 110u8, 111u8, 114u8, 101u8, 0u8]),
            );
            (chunk).extend_from_slice(&((rec_dotdot).as_slice()));
            (chunk).extend_from_slice(&((rec_a).as_slice()));
            (chunk).extend_from_slice(&((rec_ig).as_slice()));
            let mut dm1: DirMeta = DirMeta {
                local_git: None,
                has_gitignore: false,
                has_ignore: false,
                has_rgignore: false,
                has_fdignore: false,
            };
            let mut names1: Bytes = Vec::<u8>::new();
            let mut items1: Vec<RawDirItem> = Vec::<RawDirItem>::new();
            let mut cfg_hide: RawListConfig = RawListConfig {
                scan_ignore_dots: true,
                sort_entries: false,
                drop_hidden: true,
                files_and_dirs_only: false,
                drop_hidden_dirs: false,
                nul_terminate: false,
                filter_files: false,
                follow: false,
                want_meta: false,
            };
            (list_dir_linux_chunk(
                &(dir),
                cfg_hide,
                &(|_leaf| true),
                &(chunk),
                (chunk).len(),
                &mut (st),
                &mut (dm1),
                &mut (names1),
                &mut (items1),
            ))?;
            assert!(dm1.has_ignore);
            assert!(((items1).len() == 1usize));
            assert!((((items1)[0usize]).ino == 42usize));
            assert!(matches!(((items1)[0usize]).kind, std_sys_FileKind::File));
            let mut s0: usize = (((items1)[0usize]).off as usize);
            let mut e0: usize = (s0 + (((items1)[0usize]).len as usize));
            assert!(std_bytes_eq(&(&(names1)[s0..e0]), b"a"));
        }
    };
    Ok(())
}
