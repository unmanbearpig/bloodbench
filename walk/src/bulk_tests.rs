// Ported from pkg/walk/bulk_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/bulk_tests.blood:8
pub fn mock_begin(mut buf: &mut Bytes) -> usize {
    let mut at: usize = (*buf).len();
    for _i in 0..6usize {
        (*buf).push_u32_le(0u32);
    }
    at
}

// pkg/walk/bulk_tests.blood:16
pub fn mock_name_ref(mut buf: &mut Bytes) -> usize {
    let mut at: usize = (*buf).len();
    (*buf).push_u32_le(0u32);
    (*buf).push_u32_le(0u32);
    at
}

// pkg/walk/bulk_tests.blood:26
pub fn mock_finish(
    mut buf: &mut Bytes,
    mut start: usize,
    mut name_ref_at: usize,
    mut ret_cmn: u32,
    mut ret_dir: u32,
    mut ret_file: u32,
    mut name: &str,
) -> () {
    let mut name_at: usize = (*buf).len();
    (*buf).extend_from_slice((name).as_bytes());
    (*buf).push(0u8);
    while (((*buf).len() & 3usize) != 0usize) {
        (*buf).push(0u8);
    }
    let mut rec_len: u32 = (((*buf).len() - start) as u32);
    let mut name_off_rel: u32 = ((name_at - name_ref_at) as u32);
    let mut name_len_nul: u32 = (((*name).len() + 1usize) as u32);
    (*buf).put_u32_le(start, rec_len);
    (*buf).put_u32_le((start + 4usize), ret_cmn);
    (*buf).put_u32_le((start + 12usize), ret_dir);
    (*buf).put_u32_le((start + 16usize), ret_file);
    (*buf).put_u32_le(name_ref_at, name_off_rel);
    (*buf).put_u32_le((name_ref_at + 4usize), name_len_nul);
}

// pkg/walk/bulk_tests.blood:45
pub const MOCK_CMN: u32 = ((((((((DARWIN_ATTR_CMN_RETURNED_ATTRS | DARWIN_ATTR_CMN_ERROR)
    | DARWIN_ATTR_CMN_NAME)
    | DARWIN_ATTR_CMN_DEVID)
    | DARWIN_ATTR_CMN_OBJTYPE)
    | DARWIN_ATTR_CMN_MODTIME)
    | DARWIN_ATTR_CMN_ACCESSMASK)
    | DARWIN_ATTR_CMN_FLAGS)
    | DARWIN_ATTR_CMN_FILEID);

// pkg/walk/bulk_tests.blood:48
pub const MOCK_DIR: u32 = (DARWIN_ATTR_DIR_MOUNTSTATUS | DARWIN_ATTR_DIR_ALLOCSIZE);

// pkg/walk/bulk_tests.blood:49
pub const MOCK_FILE: u32 =
    ((DARWIN_ATTR_FILE_LINKCOUNT | DARWIN_ATTR_FILE_ALLOCSIZE) | DARWIN_ATTR_FILE_DATALENGTH);

// pkg/walk/bulk_tests.blood:54
pub fn mock_rec(
    mut buf: &mut Bytes,
    mut name: &str,
    mut ret_cmn: u32,
    mut ret_dir: u32,
    mut ret_file: u32,
    mut err: u32,
    mut devid: u32,
    mut objtype: u32,
    mut mtime_sec: i64,
    mut mtime_nsec: i64,
    mut mode: u32,
    mut flags: u32,
    mut ino: usize,
    mut mnt_status: u32,
    mut dir_alloc: usize,
    mut nlink: u32,
    mut alloc: usize,
    mut dlen: usize,
) -> () {
    let mut start: usize = mock_begin(&mut (*buf));
    if ((ret_cmn & DARWIN_ATTR_CMN_ERROR) != 0u32) {
        (*buf).push_u32_le(err);
    };
    let mut ref_at: usize = mock_name_ref(&mut (*buf));
    if ((ret_cmn & DARWIN_ATTR_CMN_DEVID) != 0u32) {
        (*buf).push_u32_le(devid);
    };
    if ((ret_cmn & DARWIN_ATTR_CMN_OBJTYPE) != 0u32) {
        (*buf).push_u32_le(objtype);
    };
    if ((ret_cmn & DARWIN_ATTR_CMN_MODTIME) != 0u32) {
        (*buf).push_u64_le((mtime_sec as usize));
        (*buf).push_u64_le((mtime_nsec as usize));
    };
    if ((ret_cmn & DARWIN_ATTR_CMN_ACCESSMASK) != 0u32) {
        (*buf).push_u32_le(mode);
    };
    if ((ret_cmn & DARWIN_ATTR_CMN_FLAGS) != 0u32) {
        (*buf).push_u32_le(flags);
    };
    if ((ret_cmn & DARWIN_ATTR_CMN_FILEID) != 0u32) {
        (*buf).push_u64_le(ino);
    };
    if ((ret_dir & DARWIN_ATTR_DIR_MOUNTSTATUS) != 0u32) {
        (*buf).push_u32_le(mnt_status);
    };
    if ((ret_dir & DARWIN_ATTR_DIR_ALLOCSIZE) != 0u32) {
        (*buf).push_u64_le(dir_alloc);
    };
    if ((ret_file & DARWIN_ATTR_FILE_LINKCOUNT) != 0u32) {
        (*buf).push_u32_le(nlink);
    };
    if ((ret_file & DARWIN_ATTR_FILE_ALLOCSIZE) != 0u32) {
        (*buf).push_u64_le(alloc);
    };
    if ((ret_file & DARWIN_ATTR_FILE_DATALENGTH) != 0u32) {
        (*buf).push_u64_le(dlen);
    };
    mock_finish(&mut (*buf), start, ref_at, ret_cmn, ret_dir, ret_file, name);
}

// pkg/walk/bulk_tests.blood:80
pub fn mock_file_rec(mut buf: &mut Bytes, mut name: &str) -> () {
    mock_rec(
        &mut (*buf),
        name,
        MOCK_CMN,
        MOCK_DIR,
        MOCK_FILE,
        0u32,
        16777230u32,
        1u32,
        1_700_000_000i64,
        500_000_000i64,
        0x0000_81A4u32,
        0u32,
        424242usize,
        0u32,
        0usize,
        1u32,
        8192usize,
        4096usize,
    );
}

// pkg/walk/bulk_tests.blood:89
pub fn mock_dir_rec(
    mut buf: &mut Bytes,
    mut name: &str,
    mut dir_alloc: usize,
    mut mount: u32,
) -> () {
    mock_rec(
        &mut (*buf),
        name,
        MOCK_CMN,
        MOCK_DIR,
        MOCK_FILE,
        0u32,
        16777230u32,
        2u32,
        1_700_000_100i64,
        0i64,
        0x0000_41EDu32,
        0u32,
        7usize,
        mount,
        dir_alloc,
        1u32,
        dir_alloc,
        96usize,
    );
}

// pkg/walk/bulk_tests.blood:98
pub fn mock_symlink_rec(mut buf: &mut Bytes, mut name: &str, mut target_len: usize) -> () {
    mock_rec(
        &mut (*buf),
        name,
        MOCK_CMN,
        MOCK_DIR,
        MOCK_FILE,
        0u32,
        16777230u32,
        5u32,
        1_700_000_200i64,
        0i64,
        0x0000_A1FFu32,
        0u32,
        9usize,
        0u32,
        0usize,
        1u32,
        0usize,
        target_len,
    );
}

// pkg/walk/bulk_tests.blood:107
pub fn mock_error_rec(mut buf: &mut Bytes, mut name: &str, mut err: u32) -> () {
    mock_rec(
        &mut (*buf),
        name,
        ((DARWIN_ATTR_CMN_RETURNED_ATTRS | DARWIN_ATTR_CMN_ERROR) | DARWIN_ATTR_CMN_NAME),
        0u32,
        0u32,
        err,
        0u32,
        0u32,
        0i64,
        0i64,
        0u32,
        0u32,
        0usize,
        0u32,
        0usize,
        0u32,
        0usize,
        0usize,
    );
}

// pkg/walk/bulk_tests.blood:114
/// bulk_attr_list asks for identity always and metadata on request
#[test]
fn test_bulk_tests_114() -> Result<(), TestError> {
    let mut plain: DarwinAttrList = bulk_attr_list(BulkWant::Identity);
    assert!((plain.bitmapcount == DARWIN_ATTR_BIT_MAP_COUNT));
    assert!(((plain.commonattr & DARWIN_ATTR_CMN_NAME) != 0u32));
    assert!(((plain.commonattr & DARWIN_ATTR_CMN_RETURNED_ATTRS) != 0u32));
    assert!(((plain.commonattr & DARWIN_ATTR_CMN_ERROR) != 0u32));
    assert!(((plain.commonattr & DARWIN_ATTR_CMN_MODTIME) == 0u32));
    assert!(((plain.commonattr & DARWIN_ATTR_CMN_ACCESSMASK) == 0u32));
    let mut full: DarwinAttrList = bulk_attr_list(BulkWant::Metadata);
    assert!(((full.commonattr & DARWIN_ATTR_CMN_MODTIME) != 0u32));
    assert!(((full.commonattr & DARWIN_ATTR_CMN_ACCESSMASK) != 0u32));
    assert!((full.fileattr == DARWIN_FILE_ATTRS_REQUIRED));
    Ok(())
}

// pkg/walk/bulk_tests.blood:128
/// a regular file record decodes to its name, kind, size, mode and mtime
#[test]
fn test_bulk_tests_128() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    mock_file_rec(&mut (buf), "a.bin");
    match bulk_decode_rec(&((buf).as_slice()), 0usize, 99usize) {
        BulkRec::Entry {
            noff: noff,
            raw_len: raw_len,
            entry_err: entry_err,
            ret_cmn: ret_cmn,
            objtype: objtype,
            dev: dev,
            ino: ino,
            nlink: nlink,
            mtime_sec: mtime_sec,
            mtime_ns: mtime_ns,
            dsize: dsize,
            asize: asize,
            mode: mode,
            has_mode: has_mode,
            ret_file: ret_file,
            ..
        } => {
            assert!(((entry_err == 0) && (ret_cmn == MOCK_CMN)));
            assert!(std_bytes_eq(&(&(buf)[noff..(noff + raw_len)]), b"a.bin"));
            assert!(matches!(
                darwin_objtype_kind(objtype),
                std_sys_FileKind::File
            ));
            assert!((((dev == 16777230usize) && (ino == 424242usize)) && (nlink == 1u32)));
            assert!((mtime_sec == 1_700_000_000i64));
            assert!((mtime_ns == 1_700_000_000_500_000_000i64));
            assert!(((dsize == 8192usize) && (asize == 4096usize)));
            assert!(
                (if has_mode
                    && (mode == 0x81A4u16)
                    && let std_sys_FileKind::File = (darwin_mode_kind(mode))
                {
                    true
                } else {
                    false
                })
            );
            assert!((ret_file == DARWIN_FILE_ATTRS_REQUIRED));
        }
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:147
/// a symlink record keeps the link's own kind and target-path size
#[test]
fn test_bulk_tests_147() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    mock_symlink_rec(&mut (buf), "link", 11usize);
    match bulk_decode_rec(&((buf).as_slice()), 0usize, 0usize) {
        BulkRec::Entry {
            objtype: objtype,
            mode: mode,
            asize: asize,
            ..
        } => {
            assert!(matches!(
                darwin_objtype_kind(objtype),
                std_sys_FileKind::Symlink
            ));
            assert!(matches!(darwin_mode_kind(mode), std_sys_FileKind::Symlink));
            assert!((asize == 11usize));
        }
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:160
/// a directory record carries its allocation size and mount status
#[test]
fn test_bulk_tests_160() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    mock_dir_rec(&mut (buf), "sub", 512usize, 0u32);
    match bulk_decode_rec(&((buf).as_slice()), 0usize, 0usize) {
        BulkRec::Entry {
            objtype: objtype,
            dsize: dsize,
            asize: asize,
            mnt_status: mnt_status,
            mode: mode,
            ..
        } => {
            assert!(matches!(
                darwin_objtype_kind(objtype),
                std_sys_FileKind::Dir
            ));
            assert!(matches!(darwin_mode_kind(mode), std_sys_FileKind::Dir));
            assert!((dsize == 512usize));
            assert!((asize == 96usize));
            assert!((mnt_status == 0u32));
        }
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:175
/// the listing's own dot entries are skipped, not yielded
#[test]
fn test_bulk_tests_175() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    mock_file_rec(&mut (buf), ".");
    mock_file_rec(&mut (buf), "..");
    let mut first: usize = match bulk_decode_rec(&((buf).as_slice()), 0usize, 0usize) {
        BulkRec::DotSkip { rec_end: rec_end } => rec_end,
        _ => {
            assert!(false);
            0usize
        }
    };
    assert!(((first > 0usize) && (first < (buf).len())));
    match bulk_decode_rec(&((buf).as_slice()), first, 0usize) {
        BulkRec::DotSkip { .. } => (),
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:190
/// a record that runs past the buffer is truncation, not an entry
#[test]
fn test_bulk_tests_190() -> Result<(), TestError> {
    let mut bare: Bytes = Vec::<u8>::new();
    for _i in 0..6usize {
        (bare).push_u32_le(0u32);
    }
    (bare).put_u32_le(0usize, 24u32);
    assert!(matches!(
        bulk_decode_rec(&((bare).as_slice()), 0usize, 0usize),
        BulkRec::Malformed { .. }
    ));
    let mut tiny: Bytes = Vec::<u8>::new();
    (tiny).push_u32_le(24u32);
    assert!(matches!(
        bulk_decode_rec(&((tiny).as_slice()), 0usize, 0usize),
        BulkRec::Truncated
    ));
    let mut claim: Bytes = Vec::<u8>::new();
    for _i in 0..6usize {
        (claim).push_u32_le(0u32);
    }
    (claim).put_u32_le(0usize, 4096u32);
    assert!(matches!(
        bulk_decode_rec(&((claim).as_slice()), 0usize, 0usize),
        BulkRec::Truncated
    ));
    Ok(())
}

// pkg/walk/bulk_tests.blood:207
/// a record missing its name is malformed and still bounds the next record
#[test]
fn test_bulk_tests_207() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    let mut start: usize = mock_begin(&mut (buf));
    (buf).push_u32_le(0u32);
    (buf).push_u32_le(1u32);
    (buf).put_u32_le(
        (start + 4usize),
        ((DARWIN_ATTR_CMN_RETURNED_ATTRS | DARWIN_ATTR_CMN_ERROR) | DARWIN_ATTR_CMN_OBJTYPE),
    );
    (buf).put_u32_le(start, (((buf).len() - start) as u32));
    let mut want_end: usize = (buf).len();
    match bulk_decode_rec(&((buf).as_slice()), 0usize, 0usize) {
        BulkRec::Malformed { rec_end: rec_end } => {
            assert!((rec_end == want_end))
        }
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:221
/// an entry the volume could not describe keeps its errno and no metadata
#[test]
fn test_bulk_tests_221() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    mock_error_rec(&mut (buf), "gone", 2u32);
    match bulk_decode_rec(&((buf).as_slice()), 0usize, 0usize) {
        BulkRec::Entry {
            noff: noff,
            raw_len: raw_len,
            entry_err: entry_err,
            has_objtype: has_objtype,
            has_mode: has_mode,
            ..
        } => {
            assert!((entry_err == 2i32));
            assert!((!(has_objtype) && !(has_mode)));
            assert!(std_bytes_eq(&(&(buf)[noff..(noff + raw_len)]), b"gone"));
        }
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:234
/// a name reference that overruns its record is malformed, never a read past the record
#[test]
fn test_bulk_tests_234() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::new();
    let mut start: usize = mock_begin(&mut (buf));
    let mut ref_at: usize = mock_name_ref(&mut (buf));
    (buf).put_u32_le(ref_at, 8u32);
    (buf).put_u32_le((ref_at + 4usize), 4096u32);
    (buf).put_u32_le(
        (start + 4usize),
        (DARWIN_ATTR_CMN_RETURNED_ATTRS | DARWIN_ATTR_CMN_NAME),
    );
    (buf).put_u32_le(start, (((buf).len() - start) as u32));
    match bulk_decode_rec(&((buf).as_slice()), 0usize, 0usize) {
        BulkRec::Malformed { rec_end: rec_end } => {
            assert!((rec_end == (buf).len()))
        }
        _ => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:248
/// a chunk names CACHEDIR.TAG before any second read
#[test]
fn test_bulk_tests_248() -> Result<(), TestError> {
    let mut tagged: Bytes = Vec::<u8>::new();
    mock_file_rec(&mut (tagged), "CACHEDIR.TAG");
    assert!(bulk_chunk_has_cachedir_tag(&(tagged), 1));
    assert!(is_cachedir_tag_bytes(b"CACHEDIR.TAG"));
    assert!(!(is_cachedir_tag_bytes(b"CACHEDIR.TA")));
    let mut plain: Bytes = Vec::<u8>::new();
    mock_file_rec(&mut (plain), "cache.db");
    assert!(!(bulk_chunk_has_cachedir_tag(&(plain), 1)));
    assert!(!(bulk_chunk_has_cachedir_tag(&(tagged), 0)));
    Ok(())
}

// pkg/walk/bulk_tests.blood:260
/// a bulk mtime clamps exactly as a stat mtime does
#[test]
fn test_bulk_tests_260() -> Result<(), TestError> {
    assert!((bulk_mtime_ns(1_700_000_000i64, 500_000_000i64) == 1_700_000_000_500_000_000i64));
    assert!((bulk_mtime_ns(0i64, 0i64) == 0i64));
    assert!((bulk_mtime_ns(i64::MAX, 0i64) == i64::MAX));
    assert!((bulk_mtime_ns(i64::MIN, 0i64) == i64::MIN));
    Ok(())
}

// pkg/walk/bulk_tests.blood:267
/// every non-darwin listing leaves a bulk meta empty
#[test]
fn test_bulk_tests_267() -> Result<(), TestError> {
    let mut none: BulkMeta = BulkMeta_none();
    assert!(
        ((((!(none.present) && (none.size == 0usize)) && (none.disk == 0usize))
            && (none.mtime_ns == 0i64))
            && (none.mode == 0u16))
    );
    Ok(())
}

// pkg/walk/bulk_tests.blood:272
/// every Darwin vtype maps to its S_IFMT nibble and a permission-only mode gains it
#[test]
fn test_bulk_tests_272() -> Result<(), TestError> {
    assert!((darwin_objtype_ifmt(1u32) == 0x8000u16));
    assert!((darwin_objtype_ifmt(2u32) == 0x4000u16));
    assert!((darwin_objtype_ifmt(3u32) == 0x6000u16));
    assert!((darwin_objtype_ifmt(4u32) == 0x2000u16));
    assert!((darwin_objtype_ifmt(5u32) == 0xA000u16));
    assert!((darwin_objtype_ifmt(6u32) == 0xC000u16));
    assert!((darwin_objtype_ifmt(7u32) == 0x1000u16));
    assert!((darwin_objtype_ifmt(0u32) == 0u16));
    assert!(((darwin_objtype_ifmt(8u32) == 0u16) && (darwin_objtype_ifmt(9u32) == 0u16)));
    assert!((darwin_mode_with_ifmt(0x01A4u16, 1u32) == 0x81A4u16));
    assert!((darwin_mode_with_ifmt(0x01EDu16, 2u32) == 0x41EDu16));
    assert!((darwin_mode_with_ifmt(0x01A4u16, 3u32) == 0x61A4u16));
    assert!((darwin_mode_with_ifmt(0x01A4u16, 4u32) == 0x21A4u16));
    assert!((darwin_mode_with_ifmt(0x01FFu16, 5u32) == 0xA1FFu16));
    assert!((darwin_mode_with_ifmt(0x01FFu16, 6u32) == 0xC1FFu16));
    assert!((darwin_mode_with_ifmt(0x01FFu16, 7u32) == 0x11FFu16));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01A4u16, 1u32)),
        std_sys_FileKind::File
    ));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01EDu16, 2u32)),
        std_sys_FileKind::Dir
    ));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01A4u16, 3u32)),
        std_sys_FileKind::Other
    ));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01A4u16, 4u32)),
        std_sys_FileKind::Other
    ));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01FFu16, 5u32)),
        std_sys_FileKind::Symlink
    ));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01FFu16, 6u32)),
        std_sys_FileKind::Other
    ));
    assert!(matches!(
        darwin_mode_kind(darwin_mode_with_ifmt(0x01FFu16, 7u32)),
        std_sys_FileKind::Other
    ));
    assert!((darwin_mode_with_ifmt(0xE1A4u16, 1u32) == 0x81A4u16));
    assert!((darwin_mode_with_ifmt(0x81A4u16, 2u32) == 0x41A4u16));
    assert!((darwin_mode_with_ifmt(0x21A4u16, 6u32) == 0xC1A4u16));
    assert!((darwin_mode_with_ifmt(0x81A4u16, 0u32) == 0x81A4u16));
    assert!((darwin_mode_with_ifmt(0x01A4u16, 0u32) == 0x01A4u16));
    assert!((darwin_mode_with_ifmt(0x01A4u16, 9u32) == 0x01A4u16));
    Ok(())
}

// pkg/walk/bulk_tests.blood:310
/// objtype and mode agree on the kinds a walker names
#[test]
fn test_bulk_tests_310() -> Result<(), TestError> {
    assert!(matches!(darwin_objtype_kind(1u32), std_sys_FileKind::File));
    assert!(matches!(darwin_objtype_kind(2u32), std_sys_FileKind::Dir));
    assert!(matches!(
        darwin_objtype_kind(5u32),
        std_sys_FileKind::Symlink
    ));
    assert!(matches!(darwin_objtype_kind(6u32), std_sys_FileKind::Other));
    assert!(matches!(
        darwin_mode_kind(0x81A4u16),
        std_sys_FileKind::File
    ));
    assert!(matches!(darwin_mode_kind(0x41EDu16), std_sys_FileKind::Dir));
    assert!(matches!(
        darwin_mode_kind(0xA1FFu16),
        std_sys_FileKind::Symlink
    ));
    assert!(matches!(
        darwin_mode_kind(0xC1FFu16),
        std_sys_FileKind::Other
    ));
    Ok(())
}

// pkg/walk/bulk_tests.blood:321
/// list_dir_bulk preserves decoded inode numbers matching the cursor path
#[test]
fn test_bulk_tests_321() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.FdAtSys,walk.DarwinBulkSys,std.os.Libc");
        {
            let mut root: String = (fresh("bulk-ino"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_write(&(std_path_join(&(root), "a.bin")), &(bytes("hello"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "empty"))))?;
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut cfg: RawListConfig = RawListConfig {
                sort_entries: true,
                want_meta: false,
                scan_ignore_dots: true,
                files_and_dirs_only: false,
                drop_hidden: false,
                drop_hidden_dirs: false,
                nul_terminate: false,
                filter_files: false,
                follow: false,
            };
            let mut c_dent: Bytes = (RAW_DIRENT_CHUNK).zeroed();
            let mut c_names: Bytes = Vec::<u8>::new();
            let mut c_items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
            let _ = (list_dir_cursor(
                &(dir),
                cfg,
                &(|_leaf| true),
                &mut (c_dent),
                &mut (c_names),
                &mut (c_items),
            ))?;
            let mut cursor_ino: usize = 0usize;
            for i in 0..(c_items).len() {
                let mut it: RawDirItem = (c_items)[i];
                if std_bytes_eq(
                    &(&(c_names)[(it.off as usize)..((it.off as usize) + (it.len as usize))]),
                    b"a.bin",
                ) {
                    cursor_ino = it.ino;
                };
            }
            let mut st_ino: usize =
                std_sys_stat_ino(((dir).fstatat_bytes(b"a.bin", sys::AT_SYMLINK_NOFOLLOW))?);
            let mut want_ino: usize = if std_os_linux() {
                assert!(((cursor_ino != 0usize) && (cursor_ino == st_ino)));
                cursor_ino
            } else if (st_ino != 0usize) {
                st_ino
            } else {
                424242usize
            };
            let mut empty_dir: std_os_DirFd =
                (std_os_DirFd_open_dir(&(std_path_join(&(root), "empty"))))?;
            defer!(std_os_DirFd_close_quiet(empty_dir.clone()));
            let mut b_dent: Bytes = Vec::<u8>::new();
            mock_rec(
                &mut (b_dent),
                "a.bin",
                MOCK_CMN,
                MOCK_DIR,
                MOCK_FILE,
                0u32,
                16777230u32,
                1u32,
                1_700_000_000i64,
                0i64,
                0x0000_81A4u32,
                0u32,
                want_ino,
                0u32,
                0usize,
                1u32,
                4096usize,
                5usize,
            );
            let mut b_names: Bytes = Vec::<u8>::new();
            let mut b_items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
            let mut bulk_err: Option<i32> = match (|| -> Result<_, Errno> {
                Ok({
                    let _ = (list_dir_bulk(
                        &(empty_dir),
                        cfg,
                        &(|_leaf| true),
                        1i32,
                        &mut (b_dent),
                        &mut (b_names),
                        &mut (b_items),
                    ))?;
                    None
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Some(code),
            };
            if (std_os_target_os() == 1u8) {
                assert!(matches!(bulk_err, None));
            } else {
                assert!(
                    (if let Some(code) = (bulk_err)
                        && (code == sys::ENOSYS)
                    {
                        true
                    } else {
                        false
                    })
                );
            };
            assert!(((b_items).len() == 1usize));
            let mut got: RawDirItem = (b_items)[0];
            assert!(std_bytes_eq(
                &(&(b_names)[(got.off as usize)..((got.off as usize) + (got.len as usize))]),
                b"a.bin"
            ));
            assert!(((got.ino == want_ino) && (got.ino != 0usize)));
        }
    };
    Ok(())
}

// pkg/walk/bulk_tests.blood:383
pub fn assert_bulk_result(mut res: &Result<DirMeta, Errno>) -> () {
    if (std_os_target_os() == 1u8) {
        assert!(matches!((*res), Ok(_)));
    } else {
        assert!(
            (if let Err(e) = ((*res).clone())
                && (e.code == sys::ENOSYS)
            {
                true
            } else {
                false
            })
        );
    };
}

// pkg/walk/bulk_tests.blood:391
/// list_dir_bulk falls back to fstatat when any DARWIN_FILE_ATTRS_REQUIRED bit is missing
#[test]
fn test_bulk_tests_391() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.FdAtSys,walk.DarwinBulkSys,std.os.Libc");
        {
            let mut root: String = (fresh("bulk-req-file"))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_write(&(std_path_join(&(root), "a.bin")), &(bytes("hello"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "empty"))))?;
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut empty_dir: std_os_DirFd =
                (std_os_DirFd_open_dir(&(std_path_join(&(root), "empty"))))?;
            defer!(std_os_DirFd_close_quiet(empty_dir.clone()));
            let mut st: std_sys_CStat = ((dir).fstatat_bytes(b"a.bin", sys::AT_SYMLINK_NOFOLLOW))?;
            let mut sm: std_sys_Stat = std_sys_stat_meta(st);
            let mut blocks: i64 = std_sys_stat_blocks(st);
            let mut want_disk: usize = if (blocks > 0i64) {
                ((blocks as usize) * 512usize)
            } else {
                0usize
            };
            let mut cfg: RawListConfig = RawListConfig {
                sort_entries: false,
                want_meta: true,
                scan_ignore_dots: true,
                files_and_dirs_only: false,
                drop_hidden: false,
                drop_hidden_dirs: false,
                nul_terminate: false,
                filter_files: false,
                follow: false,
            };
            let mut no_alloc: u32 = (DARWIN_ATTR_FILE_LINKCOUNT | DARWIN_ATTR_FILE_DATALENGTH);
            let mut no_nlink: u32 = (DARWIN_ATTR_FILE_ALLOCSIZE | DARWIN_ATTR_FILE_DATALENGTH);
            let mut no_dlen: u32 = (DARWIN_ATTR_FILE_LINKCOUNT | DARWIN_ATTR_FILE_ALLOCSIZE);
            for mask in ([no_alloc, no_nlink, no_dlen]).iter().cloned() {
                let mut e_dent: Bytes = Vec::<u8>::new();
                mock_rec(
                    &mut (e_dent),
                    "a.bin",
                    MOCK_CMN,
                    MOCK_DIR,
                    mask,
                    0u32,
                    1u32,
                    1u32,
                    1_700_000_000i64,
                    0i64,
                    0x0000_81A4u32,
                    0u32,
                    77usize,
                    0u32,
                    0usize,
                    1u32,
                    4096usize,
                    999usize,
                );
                let mut e_names: Bytes = Vec::<u8>::new();
                let mut e_items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
                assert_bulk_result(
                    &(list_dir_bulk(
                        &(empty_dir),
                        cfg,
                        &(|_leaf| true),
                        1i32,
                        &mut (e_dent),
                        &mut (e_names),
                        &mut (e_items),
                    )),
                );
                assert!(((e_items).len() == 1usize));
                assert!(!((((e_items)[0]).meta).present));
                let mut d_dent: Bytes = Vec::<u8>::new();
                mock_rec(
                    &mut (d_dent),
                    "a.bin",
                    MOCK_CMN,
                    MOCK_DIR,
                    mask,
                    0u32,
                    1u32,
                    1u32,
                    1_700_000_000i64,
                    0i64,
                    0x0000_81A4u32,
                    0u32,
                    77usize,
                    0u32,
                    0usize,
                    1u32,
                    4096usize,
                    999usize,
                );
                let mut d_names: Bytes = Vec::<u8>::new();
                let mut d_items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
                assert_bulk_result(
                    &(list_dir_bulk(
                        &(dir),
                        cfg,
                        &(|_leaf| true),
                        1i32,
                        &mut (d_dent),
                        &mut (d_names),
                        &mut (d_items),
                    )),
                );
                assert!(((d_items).len() >= 1usize));
                assert!((((d_items)[0]).meta).present);
                assert!(((((d_items)[0]).meta).size == sm.len));
                assert!(((((d_items)[0]).meta).disk == want_disk));
            }
            let mut ok_dent: Bytes = Vec::<u8>::new();
            mock_rec(
                &mut (ok_dent),
                "a.bin",
                MOCK_CMN,
                MOCK_DIR,
                DARWIN_FILE_ATTRS_REQUIRED,
                0u32,
                1u32,
                1u32,
                1_700_000_000i64,
                0i64,
                0x0000_81A4u32,
                0u32,
                77usize,
                0u32,
                0usize,
                1u32,
                4096usize,
                999usize,
            );
            let mut ok_names: Bytes = Vec::<u8>::new();
            let mut ok_items: Vec<RawDirItem> = Vec::<RawDirItem>::new();
            assert_bulk_result(
                &(list_dir_bulk(
                    &(empty_dir),
                    cfg,
                    &(|_leaf| true),
                    1i32,
                    &mut (ok_dent),
                    &mut (ok_names),
                    &mut (ok_items),
                )),
            );
            assert!(((ok_items).len() == 1usize));
            assert!(
                (((((ok_items)[0]).meta).present && ((((ok_items)[0]).meta).size == 999usize))
                    && ((((ok_items)[0]).meta).disk == 4096usize))
            );
        }
    };
    Ok(())
}
