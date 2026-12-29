// Ported from apps/bgrep/types_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/types_tests.blood:4
pub fn t_types_for(mut argv: &[String]) -> Result<TypeFilter, Fault> {
    Ok({ ((parse_argv(&(argv)))?).types.clone() })
}

// apps/bgrep/types_tests.blood:8
/// type filter applies -t and -T in order so the last matching flag wins
#[test]
fn test_types_tests_8() -> Result<(), TestError> {
    let mut empty: TypeFilter = TypeFilter_empty();
    assert!((!(empty.has_inc) && !(empty.has_exc)));
    assert!(type_filter_allows_bytes(&(empty), ("a.md").as_bytes()));
    assert!(type_filter_allows_bytes(&(empty), ("plain").as_bytes()));
    assert!(type_filter_allows_bytes(&(empty), ("a.").as_bytes()));
    assert!(type_filter_allows_bytes(&(empty), (".rs").as_bytes()));
    let mut attached_order: TypeFilter = (t_types_for(
        &([
            "-l".to_owned(),
            "-Tmd".to_owned(),
            "-tmd".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(
        &(attached_order),
        ("a.md").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(attached_order),
        (".h.md").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(attached_order), ("a.rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(attached_order), ("a.txt").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(attached_order), ("plain").as_bytes())));
    let mut spaced_order: TypeFilter = (t_types_for(
        &([
            "-T".to_owned(),
            "md".to_owned(),
            "-t".to_owned(),
            "md".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(
        &(spaced_order),
        ("a.md").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(spaced_order),
        (".h.md").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(spaced_order), ("a.rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(spaced_order), ("a.txt").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(spaced_order), ("plain").as_bytes())));
    let mut long_order: TypeFilter = (t_types_for(
        &([
            "--type-not=md".to_owned(),
            "--type=md".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(&(long_order), ("a.md").as_bytes()));
    assert!(type_filter_allows_bytes(
        &(long_order),
        (".h.md").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(long_order), ("a.rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(long_order), ("a.txt").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(long_order), ("plain").as_bytes())));
    let mut md_then_not_md: TypeFilter =
        (t_types_for(&(["-tmd".to_owned(), "-Tmd".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(md_then_not_md), ("a.md").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(md_then_not_md), (".h.md").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(md_then_not_md), ("a.rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(md_then_not_md), ("a.txt").as_bytes())));
    let mut not_inc_not: TypeFilter = (t_types_for(
        &([
            "-Tmd".to_owned(),
            "-tmd".to_owned(),
            "-Tmd".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(!(type_filter_allows_bytes(&(not_inc_not), ("a.md").as_bytes())));
    let mut inc_not_inc: TypeFilter = (t_types_for(
        &([
            "-tmd".to_owned(),
            "-Tmd".to_owned(),
            "-tmd".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(
        &(inc_not_inc),
        ("a.md").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(inc_not_inc), ("a.txt").as_bytes())));
    let mut c_then_not_cpp: TypeFilter =
        (t_types_for(&(["-tc".to_owned(), "-Tcpp".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(c_then_not_cpp),
        ("a.c").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(c_then_not_cpp), ("a.h").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(c_then_not_cpp), ("a.cpp").as_bytes())));
    let mut not_cpp_then_c: TypeFilter =
        (t_types_for(&(["-Tcpp".to_owned(), "-tc".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(not_cpp_then_c),
        ("a.c").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_cpp_then_c),
        ("a.h").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(not_cpp_then_c), ("a.cpp").as_bytes())));
    let mut c_not_cpp_c: TypeFilter = (t_types_for(
        &([
            "-tc".to_owned(),
            "-Tcpp".to_owned(),
            "-tc".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(&(c_not_cpp_c), ("a.c").as_bytes()));
    assert!(type_filter_allows_bytes(&(c_not_cpp_c), ("a.h").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(c_not_cpp_c), ("a.cpp").as_bytes())));
    let mut not_md_then_rust: TypeFilter =
        (t_types_for(&(["-Tmd".to_owned(), "-trust".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(not_md_then_rust),
        ("a.rs").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_md_then_rust),
        (".rs").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(not_md_then_rust), ("a.md").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(not_md_then_rust), ("a.txt").as_bytes())));
    let mut rust_then_not_md: TypeFilter =
        (t_types_for(&(["-trust".to_owned(), "-Tmd".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(rust_then_not_md),
        ("a.rs").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(rust_then_not_md),
        (".rs").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(rust_then_not_md), ("a.md").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(rust_then_not_md), ("a.txt").as_bytes())));
    let mut not_make_then_make: TypeFilter =
        (t_types_for(&(["-Tmake".to_owned(), "-tmake".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(not_make_then_make),
        ("Makefile").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_make_then_make),
        ("a.mk").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(not_make_then_make), ("a.rs").as_bytes())));
    let mut make_then_not_make: TypeFilter =
        (t_types_for(&(["-tmake".to_owned(), "-Tmake".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(make_then_not_make), ("Makefile").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(make_then_not_make), ("a.mk").as_bytes())));
    let mut only_not_make: TypeFilter = (t_types_for(&(["-Tmake".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(only_not_make), ("Makefile").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(only_not_make), ("a.mk").as_bytes())));
    assert!(type_filter_allows_bytes(
        &(only_not_make),
        ("a.rs").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(only_not_make),
        ("plain").as_bytes()
    ));
    let mut only_rust: TypeFilter =
        (t_types_for(&(["-t".to_owned(), "rust".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(&(only_rust), (".rs").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(only_rust), ("rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(only_rust), ("a.").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(only_rust), ("plain").as_bytes())));
    Ok(())
}

// apps/bgrep/types_tests.blood:98
/// type filter orders all and keeps clone_type_filter precedence intact
#[test]
fn test_types_tests_98() -> Result<(), TestError> {
    let mut md_then_not_all: TypeFilter =
        (t_types_for(&(["-tmd".to_owned(), "-Tall".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(md_then_not_all), ("a.md").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(md_then_not_all), ("a.rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(md_then_not_all), ("d.unknownext").as_bytes())));
    let mut not_all_then_md: TypeFilter =
        (t_types_for(&(["-Tall".to_owned(), "-tmd".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(not_all_then_md),
        ("a.md").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(not_all_then_md), ("a.rs").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(not_all_then_md), ("d.unknownext").as_bytes())));
    let mut not_md_then_all: TypeFilter =
        (t_types_for(&(["-Tmd".to_owned(), "-tall".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(
        &(not_md_then_all),
        ("a.md").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_md_then_all),
        ("a.rs").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(not_md_then_all), ("d.unknownext").as_bytes())));
    let mut all_then_not_md: TypeFilter =
        (t_types_for(&(["-tall".to_owned(), "-Tmd".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(all_then_not_md), ("a.md").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(all_then_not_md), ("d.unknownext").as_bytes())));
    assert!(type_filter_allows_bytes(
        &(all_then_not_md),
        ("a.rs").as_bytes()
    ));
    let mut only_not_all: TypeFilter = (t_types_for(&(["-Tall".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(only_not_all), ("a.md").as_bytes())));
    assert!(type_filter_allows_bytes(
        &(only_not_all),
        ("d.unknownext").as_bytes()
    ));
    let mut base: Options =
        (parse_argv(&(["-Tcpp".to_owned(), "-tc".to_owned(), "hit".to_owned()])))?;
    let mut original: TypeFilter = base.types.clone();
    let mut copy: TypeFilter = clone_type_filter(&(original));
    assert!((original.has_inc && original.has_exc));
    assert!((copy.has_inc && copy.has_exc));
    assert!(type_filter_allows_bytes(&(copy), ("a.c").as_bytes()));
    assert!(type_filter_allows_bytes(&(copy), ("a.h").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(copy), ("a.cpp").as_bytes())));
    let mut defs: Vec<TypeDef> = type_defs_builtin();
    (type_filter_add_from(&((defs).as_slice()), &mut (copy), "h", false))?;
    assert!(!(type_filter_allows_bytes(&(copy), ("a.h").as_bytes())));
    assert!(type_filter_allows_bytes(&(copy), ("a.c").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(copy), ("a.cpp").as_bytes())));
    assert!(type_filter_allows_bytes(&(original), ("a.h").as_bytes()));
    assert!(type_filter_allows_bytes(&(original), ("a.c").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(original), ("a.cpp").as_bytes())));
    Ok(())
}

// apps/bgrep/types_tests.blood:141
/// type filter scopes negated type-add globs per rule and leaves state unchanged on error
#[test]
fn test_types_tests_141() -> Result<(), TestError> {
    let mut foo_include: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "foo:*.c".to_owned(),
            "--type-add".to_owned(),
            "foo:!a.c".to_owned(),
            "-tfoo".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(&(foo_include), ("b.c").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(foo_include), ("a.c").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(foo_include), ("c.rs").as_bytes())));
    let mut foo_exclude: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "foo:*.c".to_owned(),
            "--type-add".to_owned(),
            "foo:!a.c".to_owned(),
            "-Tfoo".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(!(type_filter_allows_bytes(&(foo_exclude), ("b.c").as_bytes())));
    assert!(type_filter_allows_bytes(&(foo_exclude), ("a.c").as_bytes()));
    assert!(type_filter_allows_bytes(
        &(foo_exclude),
        ("c.rs").as_bytes()
    ));
    let mut foo_then_c: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "foo:*.c".to_owned(),
            "--type-add".to_owned(),
            "foo:!a.c".to_owned(),
            "-tfoo".to_owned(),
            "-tc".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(&(foo_then_c), ("a.c").as_bytes()));
    assert!(type_filter_allows_bytes(&(foo_then_c), ("b.c").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(foo_then_c), ("c.rs").as_bytes())));
    let mut c_then_not_foo: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "foo:*.c".to_owned(),
            "--type-add".to_owned(),
            "foo:!a.c".to_owned(),
            "-tc".to_owned(),
            "-Tfoo".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(
        &(c_then_not_foo),
        ("a.c").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(c_then_not_foo), ("b.c").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(c_then_not_foo), ("c.rs").as_bytes())));
    let mut rust_only: TypeFilter = (t_types_for(&(["-trust".to_owned(), "hit".to_owned()])))?;
    assert!(!(type_filter_allows_bytes(&(rust_only), ("").as_bytes())));
    let mut not_rust: TypeFilter = (t_types_for(&(["-Trust".to_owned(), "hit".to_owned()])))?;
    assert!(type_filter_allows_bytes(&(not_rust), ("").as_bytes()));
    let mut neg_only: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "negonly:!a.c".to_owned(),
            "-tnegonly".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(neg_only.has_inc);
    assert!(!(type_filter_allows_bytes(&(neg_only), ("a.c").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(neg_only), ("b.c").as_bytes())));
    let mut not_neg_only: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "negonly:!a.c".to_owned(),
            "-Tnegonly".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(not_neg_only.has_exc);
    assert!(type_filter_allows_bytes(
        &(not_neg_only),
        ("a.c").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_neg_only),
        ("b.c").as_bytes()
    ));
    let mut not_c_then_all: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "foo:*.c".to_owned(),
            "--type-add".to_owned(),
            "foo:!a.c".to_owned(),
            "-Tc".to_owned(),
            "-tall".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(type_filter_allows_bytes(
        &(not_c_then_all),
        ("a.c").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_c_then_all),
        ("b.c").as_bytes()
    ));
    assert!(type_filter_allows_bytes(
        &(not_c_then_all),
        ("c.rs").as_bytes()
    ));
    assert!(!(type_filter_allows_bytes(&(not_c_then_all), ("d.unknownext").as_bytes())));
    let mut only_not_all_custom: TypeFilter = (t_types_for(
        &([
            "--type-add".to_owned(),
            "foo:*.c".to_owned(),
            "--type-add".to_owned(),
            "foo:!a.c".to_owned(),
            "-Tall".to_owned(),
            "hit".to_owned(),
        ]),
    ))?;
    assert!(!(type_filter_allows_bytes(&(only_not_all_custom), ("a.c").as_bytes())));
    assert!(!(type_filter_allows_bytes(&(only_not_all_custom), ("b.c").as_bytes())));
    assert!(type_filter_allows_bytes(
        &(only_not_all_custom),
        ("d.unknownext").as_bytes()
    ));
    let mut defs: Vec<TypeDef> = type_defs_builtin();
    let mut tf: TypeFilter = TypeFilter_empty();
    let mut failed: bool = match (|| -> Result<_, Fault> {
        Ok({
            (type_filter_add_from(&((defs).as_slice()), &mut (tf), "no_such_type_xyz", true))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(failed);
    assert!((!(tf.has_inc) && !(tf.has_exc)));
    assert!(type_filter_allows_bytes(&(tf), ("a.rs").as_bytes()));
    let mut tf_md: TypeFilter = TypeFilter_empty();
    (type_filter_add_from(&((defs).as_slice()), &mut (tf_md), "md", true))?;
    let mut md_failed: bool = match (|| -> Result<_, Fault> {
        Ok({
            (type_filter_add_from(
                &((defs).as_slice()),
                &mut (tf_md),
                "no_such_type_xyz",
                false,
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(md_failed);
    assert!((tf_md.has_inc && !(tf_md.has_exc)));
    assert!(type_filter_allows_bytes(&(tf_md), ("a.md").as_bytes()));
    assert!(!(type_filter_allows_bytes(&(tf_md), ("a.rs").as_bytes())));
    Ok(())
}
