// Ported from pkg/walk/ignore_leaf_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/ignore_leaf_tests.blood:4
/// leaf_of_bytes_in collapses POSIX multi-slash roots to a single slash
#[test]
fn test_ignore_leaf_tests_4() -> Result<(), TestError> {
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"/", std_path_PathFlavor::Posix)),
        b"/"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"//", std_path_PathFlavor::Posix)),
        b"/"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"///", std_path_PathFlavor::Posix)),
        b"/"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"/dir/file///", std_path_PathFlavor::Posix)),
        b"file"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"file/", std_path_PathFlavor::Posix)),
        b"file"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"", std_path_PathFlavor::Posix)),
        b""
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:\\\\", std_path_PathFlavor::Windows)),
        b"C:\\"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"\\\\server\\share\\", std_path_PathFlavor::Windows)),
        b"\\\\server\\share"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:\\dir\\", std_path_PathFlavor::Windows)),
        b"dir"
    ));
    Ok(())
}

// pkg/walk/ignore_leaf_tests.blood:17
/// leaf_of_bytes_in handles Windows DriveRel paths with and without separators
#[test]
fn test_ignore_leaf_tests_17() -> Result<(), TestError> {
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:", std_path_PathFlavor::Windows)),
        b"C:"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"c:", std_path_PathFlavor::Windows)),
        b"c:"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo", std_path_PathFlavor::Windows)),
        b"foo"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"c:foo", std_path_PathFlavor::Windows)),
        b"foo"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:.hidden", std_path_PathFlavor::Windows)),
        b".hidden"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo\\", std_path_PathFlavor::Windows)),
        b"foo"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo\\\\", std_path_PathFlavor::Windows)),
        b"foo"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo/", std_path_PathFlavor::Windows)),
        b"foo"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo\\bar", std_path_PathFlavor::Windows)),
        b"bar"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo\\bar\\\\", std_path_PathFlavor::Windows)),
        b"bar"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo/bar/", std_path_PathFlavor::Windows)),
        b"bar"
    ));
    assert!(std_bytes_eq(
        &(leaf_of_bytes_in(b"C:foo", std_path_PathFlavor::Posix)),
        b"C:foo"
    ));
    Ok(())
}

// pkg/walk/ignore_leaf_tests.blood:33
/// Ignore and EntryScratch keep rules and scratch buffers aligned across rewind and reuse
#[test]
fn test_ignore_leaf_tests_33() -> Result<(), TestError> {
    let mut ig: Ignore = Ignore_empty();
    assert!((!(Ignore_has_any_rules(&(ig))) && ((ig.rules).len() == 0usize)));
    Ignore_add(&mut (ig), "", "*.log\n!keep.log\n");
    let mut snap = Ignore_mark(&(ig));
    Ignore_add(&mut (ig), "sub", "secret.txt\n");
    assert!(
        ((Ignore_has_any_rules(&(ig)) && ((ig.bases).len() == 2usize))
            && ((ig.rules).len() == 3usize))
    );
    let mut scratch: EntryScratch = EntryScratch_new();
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"sub",
            b"secret.txt",
            EntryKind::File,
            &mut (scratch)
        ),
        Some(true)
    ));
    EntryScratch_reset(&mut (scratch));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"sub", b"keep.log", EntryKind::File, &mut (scratch)),
        Some(false)
    ));
    EntryScratch_reset(&mut (scratch));
    assert!(matches!(
        ignore_verdict_entry(&(ig), b"sub", b"drop.log", EntryKind::File, &mut (scratch)),
        Some(true)
    ));
    Ignore_rewind(&mut (ig), snap);
    assert!((((ig.bases).len() == 1usize) && ((ig.rules).len() == 2usize)));
    EntryScratch_reset(&mut (scratch));
    assert!(matches!(
        ignore_verdict_entry(
            &(ig),
            b"sub",
            b"secret.txt",
            EntryKind::File,
            &mut (scratch)
        ),
        None
    ));
    Ok(())
}
