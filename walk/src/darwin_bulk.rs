// Ported from pkg/walk/darwin_bulk.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/darwin_bulk.blood:12
pub const DARWIN_ATTR_BIT_MAP_COUNT: u16 = 5u16;

// pkg/walk/darwin_bulk.blood:15
pub const DARWIN_FSOPT_NOFOLLOW: usize = 0x0000_0001usize;

// pkg/walk/darwin_bulk.blood:17
pub const DARWIN_FSOPT_RETURN_REALDEV: usize = 0x0000_0200usize;

// pkg/walk/darwin_bulk.blood:19
pub const DARWIN_BULK_OPTS: usize = (DARWIN_FSOPT_NOFOLLOW | DARWIN_FSOPT_RETURN_REALDEV);

// pkg/walk/darwin_bulk.blood:22
pub const DARWIN_ENOTSUP: i32 = 45;

// pkg/walk/darwin_bulk.blood:24
pub const DARWIN_ATTR_CMN_NAME: u32 = 0x0000_0001u32;

// pkg/walk/darwin_bulk.blood:25
pub const DARWIN_ATTR_CMN_DEVID: u32 = 0x0000_0002u32;

// pkg/walk/darwin_bulk.blood:26
pub const DARWIN_ATTR_CMN_OBJTYPE: u32 = 0x0000_0008u32;

// pkg/walk/darwin_bulk.blood:27
pub const DARWIN_ATTR_CMN_MODTIME: u32 = 0x0000_0400u32;

// pkg/walk/darwin_bulk.blood:31
pub const DARWIN_ATTR_CMN_ACCESSMASK: u32 = 0x0002_0000u32;

// pkg/walk/darwin_bulk.blood:32
pub const DARWIN_ATTR_CMN_FLAGS: u32 = 0x0004_0000u32;

// pkg/walk/darwin_bulk.blood:33
pub const DARWIN_ATTR_CMN_FILEID: u32 = 0x0200_0000u32;

// pkg/walk/darwin_bulk.blood:36
pub const DARWIN_ATTR_CMN_ERROR: u32 = 0x2000_0000u32;

// pkg/walk/darwin_bulk.blood:37
pub const DARWIN_ATTR_CMN_RETURNED_ATTRS: u32 = 0x8000_0000u32;

// pkg/walk/darwin_bulk.blood:38
pub const DARWIN_ATTR_DIR_MOUNTSTATUS: u32 = 0x0000_0004u32;

// pkg/walk/darwin_bulk.blood:39
pub const DARWIN_ATTR_DIR_ALLOCSIZE: u32 = 0x0000_0008u32;

// pkg/walk/darwin_bulk.blood:40
pub const DARWIN_ATTR_FILE_LINKCOUNT: u32 = 0x0000_0001u32;

// pkg/walk/darwin_bulk.blood:41
pub const DARWIN_ATTR_FILE_ALLOCSIZE: u32 = 0x0000_0004u32;

// pkg/walk/darwin_bulk.blood:42
pub const DARWIN_ATTR_FILE_DATALENGTH: u32 = 0x0000_0200u32;

// pkg/walk/darwin_bulk.blood:47
pub const DARWIN_FILE_ATTRS_REQUIRED: u32 =
    ((DARWIN_ATTR_FILE_LINKCOUNT | DARWIN_ATTR_FILE_ALLOCSIZE) | DARWIN_ATTR_FILE_DATALENGTH);

// pkg/walk/darwin_bulk.blood:52
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct DarwinAttrList {
    pub bitmapcount: u16,
    pub reserved: u16,
    pub commonattr: u32,
    pub volattr: u32,
    pub dirattr: u32,
    pub fileattr: u32,
    pub forkattr: u32,
}

// pkg/walk/darwin_bulk.blood:75
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BulkWant {
    Identity,
    Metadata,
}

// pkg/walk/darwin_bulk.blood:82
pub fn bulk_attr_list(mut want: BulkWant) -> DarwinAttrList {
    let mut cmn: u32 = ((((((((DARWIN_ATTR_CMN_RETURNED_ATTRS | DARWIN_ATTR_CMN_NAME)
        | DARWIN_ATTR_CMN_DEVID)
        | DARWIN_ATTR_CMN_OBJTYPE)
        | (if let BulkWant::Metadata = (want) {
            DARWIN_ATTR_CMN_MODTIME
        } else {
            0u32
        }))
        | (if let BulkWant::Metadata = (want) {
            DARWIN_ATTR_CMN_ACCESSMASK
        } else {
            0u32
        }))
        | DARWIN_ATTR_CMN_FLAGS)
        | DARWIN_ATTR_CMN_FILEID)
        | DARWIN_ATTR_CMN_ERROR);
    DarwinAttrList {
        bitmapcount: DARWIN_ATTR_BIT_MAP_COUNT,
        reserved: 0u16,
        commonattr: cmn,
        volattr: 0u32,
        dirattr: (DARWIN_ATTR_DIR_MOUNTSTATUS | DARWIN_ATTR_DIR_ALLOCSIZE),
        fileattr: DARWIN_FILE_ATTRS_REQUIRED,
        forkattr: 0u32,
    }
}

// pkg/walk/darwin_bulk.blood:105
pub fn darwin_objtype_kind(mut objtype: u32) -> std_sys_FileKind {
    if (objtype == 1u32) {
        std_sys_FileKind::File
    } else if (objtype == 2u32) {
        std_sys_FileKind::Dir
    } else if (objtype == 5u32) {
        std_sys_FileKind::Symlink
    } else {
        std_sys_FileKind::Other
    }
}

// pkg/walk/darwin_bulk.blood:118
pub fn darwin_objtype_ifmt(mut objtype: u32) -> u16 {
    if (objtype == 1u32) {
        0x8000u16
    } else if (objtype == 2u32) {
        0x4000u16
    } else if (objtype == 3u32) {
        0x6000u16
    } else if (objtype == 4u32) {
        0x2000u16
    } else if (objtype == 5u32) {
        0xA000u16
    } else if (objtype == 6u32) {
        0xC000u16
    } else if (objtype == 7u32) {
        0x1000u16
    } else {
        0u16
    }
}

// pkg/walk/darwin_bulk.blood:133
pub fn darwin_mode_with_ifmt(mut mode: u16, mut objtype: u32) -> u16 {
    let mut ifmt: u16 = darwin_objtype_ifmt(objtype);
    if (ifmt != 0u16) {
        ((mode & 0x0FFFu16) | ifmt)
    } else {
        mode
    }
}

// pkg/walk/darwin_bulk.blood:140
pub fn darwin_mode_kind(mut mode: u16) -> std_sys_FileKind {
    let mut ft: u16 = (mode & 0xF000u16);
    if (ft == 0x8000u16) {
        std_sys_FileKind::File
    } else if (ft == 0x4000u16) {
        std_sys_FileKind::Dir
    } else if (ft == 0xA000u16) {
        std_sys_FileKind::Symlink
    } else {
        std_sys_FileKind::Other
    }
}

// pkg/walk/darwin_bulk.blood:149
pub fn is_cachedir_tag_bytes(mut raw: &[u8]) -> bool {
    if (raw.len() != 12usize) {
        return false;
    };
    for i in 0..12usize {
        if ((raw)[i] != ("CACHEDIR.TAG").as_bytes()[i]) {
            return false;
        };
    }
    true
}

// pkg/walk/darwin_bulk.blood:157
pub fn bulk_read_dir_chunk(
    mut dir: &std_os_DirFd,
    mut want: BulkWant,
    mut buf: &mut Bytes,
    mut chunk_bytes: usize,
) -> Result<i32, Errno> {
    Ok({
        if ((*buf).len() < chunk_bytes) {
            (*buf) = (chunk_bytes).zeroed();
        };
        let mut raw_fd: i32 = ((*dir).borrow()).raw_fd();
        let mut al: DarwinAttrList = bulk_attr_list(want);
        {
            loop {
                let mut attempt: Result<i32, i32> = match (|| -> Result<_, Errno> {
                    Ok({
                        let mut n: i32 = if (std_os_target_os() == 1u8) {
                            let mut slice: &mut [u8] = {
                                let end = chunk_bytes;
                                &mut (*buf)[0usize..end]
                            };
                            (DarwinBulkSys_getattrlistbulk(raw_fd, al, slice, DARWIN_BULK_OPTS))?
                        } else {
                            return Err(Errno { code: sys::ENOSYS });
                        };
                        Ok(n)
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => Err(code),
                };
                match attempt.clone() {
                    Ok(n) => return Ok(n),
                    Err(code) => {
                        if (code == sys::EINTR) {
                            continue;
                        } else {
                            return Err(Errno { code: code });
                        }
                    }
                };
            }
        }
    })
}

// pkg/walk/darwin_bulk.blood:185
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BulkFirst {
    Unsupported,
    Count { value: i32 },
}

// pkg/walk/darwin_bulk.blood:192
pub fn bulk_try_first_chunk(
    mut dir: &std_os_DirFd,
    mut want: BulkWant,
    mut buf: &mut Bytes,
    mut chunk_bytes: usize,
) -> Result<BulkFirst, Errno> {
    Ok({
        match (|| -> Result<_, Errno> {
            Ok({
                BulkFirst::Count {
                    value: (bulk_read_dir_chunk(&(*dir), want, &mut (*buf), chunk_bytes))?,
                }
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => {
                if (((code == sys::ENOSYS) || (code == sys::EINVAL)) || (code == DARWIN_ENOTSUP)) {
                    BulkFirst::Unsupported
                } else {
                    return Err(Errno { code: code });
                }
            }
        }
    })
}

// pkg/walk/darwin_bulk.blood:210
pub fn bulk_decode_name(
    mut raw: &[u8],
    mut rec_at: usize,
    mut rec_end: usize,
    mut q: usize,
) -> Result<(usize, usize), Errno> {
    Ok({
        if ((q + 8usize) > rec_end) {
            return Err(Errno { code: sys::EINVAL });
        };
        let mut off_i32: i32 = (std_bytes_load_u32_le(raw, q) as i32);
        let mut attr_len: usize = (std_bytes_load_u32_le(raw, (q + 4usize)) as usize);
        if ((off_i32 < 0) || (attr_len == 0usize)) {
            return Err(Errno { code: sys::EINVAL });
        };
        let mut off_u64: usize = (off_i32 as usize);
        if (off_u64 > (rec_end - q)) {
            return Err(Errno { code: sys::EINVAL });
        };
        let mut noff: usize = (q + off_u64);
        if ((noff < rec_at) || (attr_len > (rec_end - noff))) {
            return Err(Errno { code: sys::EINVAL });
        };
        let mut nul_at: usize = std_bytes_find_byte(&(raw), noff, (noff + attr_len), 0u8);
        if ((nul_at >= (noff + attr_len)) || (nul_at == noff)) {
            return Err(Errno { code: sys::EINVAL });
        };
        (noff, (nul_at - noff))
    })
}

// pkg/walk/darwin_bulk.blood:226
pub fn bulk_chunk_has_cachedir_tag(mut buf: &Bytes, mut count: i32) -> bool {
    if (count <= 0) {
        return false;
    };
    let mut raw: &[u8] = (*buf).as_slice();
    let mut rec_at: usize = 0usize;
    for _idx in 0..(count as usize) {
        if ((rec_at + 24usize) > raw.len()) {
            return false;
        };
        let mut rec_len: usize = (std_bytes_load_u32_le(raw, rec_at) as usize);
        if ((rec_len < 24usize) || (rec_len > (raw.len() - rec_at))) {
            return false;
        };
        let mut rec_end: usize = (rec_at + rec_len);
        let mut ret_cmn: u32 = std_bytes_load_u32_le(raw, (rec_at + 4usize));
        let mut q: usize = (rec_at + 24usize);
        if ((ret_cmn & DARWIN_ATTR_CMN_ERROR) != 0u32) {
            if ((q + 4usize) > rec_end) {
                return false;
            };
            q += 4usize;
        };
        if ((ret_cmn & DARWIN_ATTR_CMN_NAME) != 0u32) {
            let mut name_res: Option<(usize, usize)> = match (|| -> Result<_, Errno> {
                Ok({ Some((bulk_decode_name(raw, rec_at, rec_end, q))?) })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => None,
            };
            if let Some(pair) = (name_res) {
                if (pair.1 == 12usize)
                    && is_cachedir_tag_bytes(&(&(raw)[pair.0..(pair.0 + 12usize)]))
                {
                    return true;
                };
            };
        };
        rec_at = rec_end;
    }
    false
}

// pkg/walk/darwin_bulk.blood:256
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct BulkMeta {
    pub present: bool,
    pub size: usize,
    pub disk: usize,
    pub mtime_ns: i64,
    pub mode: u16,
}

// pkg/walk/darwin_bulk.blood:266
pub fn BulkMeta_none() -> BulkMeta {
    BulkMeta {
        present: false,
        size: 0usize,
        disk: 0usize,
        mtime_ns: 0i64,
        mode: 0u16,
    }
}

// pkg/walk/darwin_bulk.blood:270
pub fn bulk_mtime_ns(mut sec: i64, mut nsec: i64) -> i64 {
    let Some(base) = sec.checked_mul(1_000_000_000) else {
        return if sec > 0 { i64::MAX } else { i64::MIN };
    };
    base.saturating_add(nsec)
}

// pkg/walk/darwin_bulk.blood:285
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BulkRec {
    DotSkip {
        rec_end: usize,
    },
    Malformed {
        rec_end: usize,
    },
    Truncated,
    Entry {
        rec_end: usize,
        noff: usize,
        raw_len: usize,
        entry_err: i32,
        ret_cmn: u32,
        has_objtype: bool,
        objtype: u32,
        has_fileid: bool,
        ret_file: u32,
        dev: usize,
        ino: usize,
        nlink: u32,
        mtime_sec: i64,
        mtime_ns: i64,
        st_fl: u32,
        mnt_status: u32,
        dsize: usize,
        asize: usize,
        mode: u16,
        has_mode: bool,
    },
}

// pkg/walk/darwin_bulk.blood:322
pub fn bulk_decode_rec(mut raw: &[u8], mut rec_at: usize, mut cur_dev: usize) -> BulkRec {
    if ((rec_at + 24usize) > raw.len()) {
        return BulkRec::Truncated;
    };
    let mut rec_len: usize = (std_bytes_load_u32_le(raw, rec_at) as usize);
    if ((rec_len < 24usize) || (rec_len > (raw.len() - rec_at))) {
        return BulkRec::Truncated;
    };
    let mut r_end: usize = (rec_at + rec_len);
    let mut ret_cmn: u32 = std_bytes_load_u32_le(raw, (rec_at + 4usize));
    let mut ret_dir: u32 = std_bytes_load_u32_le(raw, (rec_at + 12usize));
    let mut ret_file: u32 = std_bytes_load_u32_le(raw, (rec_at + 16usize));
    let mut q: usize = (rec_at + 24usize);
    let mut e_err: i32 = 0;
    if ((ret_cmn & DARWIN_ATTR_CMN_ERROR) != 0u32) {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        e_err = (std_bytes_load_u32_le(raw, q) as i32);
        q += 4usize;
    };
    if ((ret_cmn & DARWIN_ATTR_CMN_NAME) == 0u32) {
        return BulkRec::Malformed { rec_end: r_end };
    };
    let (n_off, r_len) =
        match (|| -> Result<_, Errno> { Ok({ (bulk_decode_name(raw, rec_at, r_end, q))? }) })() {
            Ok(value) => value,
            Err(Errno { .. }) => return BulkRec::Malformed { rec_end: r_end },
        };
    q += 8usize;
    if ((raw)[n_off] == b'.')
        && ((r_len == 1usize) || ((r_len == 2usize) && ((raw)[(n_off + 1usize)] == b'.')))
    {
        return BulkRec::DotSkip { rec_end: r_end };
    };
    let mut e_dev: usize = cur_dev;
    if ((ret_cmn & DARWIN_ATTR_CMN_DEVID) != 0u32) {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        e_dev = (std_bytes_load_u32_le(raw, q) as usize);
        q += 4usize;
    };
    let mut has_ot: bool = ((ret_cmn & DARWIN_ATTR_CMN_OBJTYPE) != 0u32);
    let mut ot: u32 = 0u32;
    if has_ot {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        ot = std_bytes_load_u32_le(raw, q);
        q += 4usize;
    };
    let mut e_mtime_sec: i64 = 0i64;
    let mut e_mtime_ns: i64 = 0i64;
    if ((ret_cmn & DARWIN_ATTR_CMN_MODTIME) != 0u32) {
        if ((q + 16usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        let mut sec: i64 = (std_bytes_load_u64_le(raw, q) as i64);
        let mut nsec: i64 = (std_bytes_load_u64_le(raw, (q + 8usize)) as i64);
        e_mtime_sec = sec;
        e_mtime_ns = bulk_mtime_ns(sec, nsec);
        q += 16usize;
    };
    let mut has_mode: bool = ((ret_cmn & DARWIN_ATTR_CMN_ACCESSMASK) != 0u32);
    let mut e_mode: u16 = 0u16;
    if has_mode {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        e_mode = (std_bytes_load_u32_le(raw, q) as u16);
        q += 4usize;
    };
    let mut e_fl: u32 = 0u32;
    if ((ret_cmn & DARWIN_ATTR_CMN_FLAGS) != 0u32) {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        e_fl = std_bytes_load_u32_le(raw, q);
        q += 4usize;
    };
    let mut has_fid: bool = ((ret_cmn & DARWIN_ATTR_CMN_FILEID) != 0u32);
    let mut e_ino: usize = 0usize;
    if has_fid {
        if ((q + 8usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        e_ino = std_bytes_load_u64_le(raw, q);
        q += 8usize;
    };
    let mut mnt_st: u32 = 0u32;
    if ((ret_dir & DARWIN_ATTR_DIR_MOUNTSTATUS) != 0u32) {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        mnt_st = std_bytes_load_u32_le(raw, q);
        q += 4usize;
    };
    let mut e_dsize: usize = 0usize;
    if ((ret_dir & DARWIN_ATTR_DIR_ALLOCSIZE) != 0u32) {
        if ((q + 8usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        let mut da: i64 = (std_bytes_load_u64_le(raw, q) as i64);
        if (da > 0i64) {
            e_dsize = (da as usize);
        };
        q += 8usize;
    };
    let mut e_nlink: u32 = 1u32;
    if ((ret_file & DARWIN_ATTR_FILE_LINKCOUNT) != 0u32) {
        if ((q + 4usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        e_nlink = std_bytes_load_u32_le(raw, q);
        if (e_nlink == 0u32) {
            e_nlink = 1u32;
        };
        q += 4usize;
    };
    if ((ret_file & DARWIN_ATTR_FILE_ALLOCSIZE) != 0u32) {
        if ((q + 8usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        let mut fa: i64 = (std_bytes_load_u64_le(raw, q) as i64);
        if (fa > 0i64) {
            e_dsize = (fa as usize);
        };
        q += 8usize;
    };
    let mut e_asize: usize = 0usize;
    if ((ret_file & DARWIN_ATTR_FILE_DATALENGTH) != 0u32) {
        if ((q + 8usize) > r_end) {
            return BulkRec::Malformed { rec_end: r_end };
        };
        let mut fd_len: i64 = (std_bytes_load_u64_le(raw, q) as i64);
        if (fd_len > 0i64) {
            e_asize = (fd_len as usize);
        };
    };
    BulkRec::Entry {
        rec_end: r_end,
        noff: n_off,
        raw_len: r_len,
        entry_err: e_err,
        ret_cmn: ret_cmn,
        has_objtype: has_ot,
        objtype: ot,
        has_fileid: has_fid,
        ret_file: ret_file,
        dev: e_dev,
        ino: e_ino,
        nlink: e_nlink,
        mtime_sec: e_mtime_sec,
        mtime_ns: e_mtime_ns,
        st_fl: e_fl,
        mnt_status: mnt_st,
        dsize: e_dsize,
        asize: e_asize,
        mode: e_mode,
        has_mode: has_mode,
    }
}
