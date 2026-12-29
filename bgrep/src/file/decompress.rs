// Ported from apps/bgrep/file/decompress.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file/decompress.blood:10
pub const STREAM_CHUNK: usize = 65_536;

// apps/bgrep/file/decompress.blood:18
pub const ZSTD_MAX_WINDOW: usize = 134_217_728;

// apps/bgrep/file/decompress.blood:22
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Compression {
    None,
    Gzip,
    Zstd,
    Bzip2,
    Xz,
    Lz4,
    Compress,
}

// apps/bgrep/file/decompress.blood:35
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum DecompressError {
    BadMagic,
    Corrupt,
    Truncated,
    ChecksumMismatch,
    OutputTooLarge,
    ToolMissing,
    ToolFailed,
    ToolRequired,
}

// apps/bgrep/file/decompress.blood:46
pub const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];

// apps/bgrep/file/decompress.blood:47
pub const BZIP2_MAGIC: [u8; 3] = [0x42, 0x5a, 0x68];

// apps/bgrep/file/decompress.blood:48
pub const XZ_MAGIC: [u8; 6] = [0xfd, 0x37, 0x7a, 0x58, 0x5a, 0x00];

// apps/bgrep/file/decompress.blood:49
pub const LZ4_MAGIC: [u8; 4] = [0x04, 0x22, 0x4d, 0x18];

// apps/bgrep/file/decompress.blood:50
pub const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

// apps/bgrep/file/decompress.blood:51
pub const COMPRESS_MAGIC: [u8; 2] = [0x1f, 0x9d];

// apps/bgrep/file/decompress.blood:53
pub fn starts_with_magic(mut head: &[u8], mut magic: &[u8]) -> bool {
    std_bytes_starts_with(&(head), magic)
}

// apps/bgrep/file/decompress.blood:58
pub fn ends_with(mut path: &[u8], mut suffix: &str) -> bool {
    if (path.len() < (*suffix).len()) {
        return false;
    };
    std_bytes_eq_ignore_ascii_case(
        &(path),
        (path.len() - (*suffix).len()),
        path.len(),
        suffix.to_owned(),
    )
}

// apps/bgrep/file/decompress.blood:65
pub fn detect_compression(mut head: &[u8], mut path: &[u8]) -> Compression {
    if starts_with_magic(head, &(GZIP_MAGIC)) {
        return Compression::Gzip;
    };
    if starts_with_magic(head, &(ZSTD_MAGIC)) {
        return Compression::Zstd;
    };
    if (head.len() >= 4)
        && ((head)[0] >= 0x50)
        && ((head)[0] <= 0x5f)
        && ((head)[1] == 0x2a)
        && ((head)[2] == 0x4d)
        && ((head)[3] == 0x18)
    {
        let mut off: usize = 0usize;
        while ((off + 8usize) <= head.len())
            && ((head)[off] >= 0x50)
            && ((head)[off] <= 0x5f)
            && ((head)[(off + 1usize)] == 0x2a)
            && ((head)[(off + 2usize)] == 0x4d)
            && ((head)[(off + 3usize)] == 0x18)
        {
            let mut sz: usize = (((((head)[(off + 4usize)] as usize)
                | (((head)[(off + 5usize)] as usize) << 8usize))
                | (((head)[(off + 6usize)] as usize) << 16usize))
                | (((head)[(off + 7usize)] as usize) << 24usize));
            let mut rem: usize = ((head.len() - off) - 8usize);
            if (sz > rem) {
                break;
            };
            off = ((off + 8usize) + sz);
        }
        let mut tail: &[u8] = (&(head)[off..head.len()]);
        if starts_with_magic(tail, &(LZ4_MAGIC)) {
            return Compression::Lz4;
        };
        if starts_with_magic(tail, &(ZSTD_MAGIC)) {
            return Compression::Zstd;
        };
        if let Compression::Lz4 = (compression_from_suffix(path)) {
            return Compression::Lz4;
        };
        return Compression::Zstd;
    };
    if starts_with_magic(head, &(BZIP2_MAGIC)) {
        return Compression::Bzip2;
    };
    if starts_with_magic(head, &(XZ_MAGIC)) {
        return Compression::Xz;
    };
    if starts_with_magic(head, &(LZ4_MAGIC)) {
        return Compression::Lz4;
    };
    if starts_with_magic(head, &(COMPRESS_MAGIC)) {
        return Compression::Compress;
    };
    compression_from_suffix(path)
}

// apps/bgrep/file/decompress.blood:99
pub fn compression_from_suffix(mut path: &[u8]) -> Compression {
    if (ends_with(path, ".gz") || ends_with(path, ".tgz")) {
        return Compression::Gzip;
    };
    if (ends_with(path, ".zst") || ends_with(path, ".zstd")) {
        return Compression::Zstd;
    };
    if (ends_with(path, ".bz2") || ends_with(path, ".tbz2")) {
        return Compression::Bzip2;
    };
    if (ends_with(path, ".xz") || ends_with(path, ".txz")) {
        return Compression::Xz;
    };
    if ends_with(path, ".lz4") {
        return Compression::Lz4;
    };
    if (path.len() >= 2usize)
        && ((path)[(path.len() - 2usize)] == b'.')
        && ((path)[(path.len() - 1usize)] == b'Z')
    {
        return Compression::Compress;
    };
    Compression::None
}

// apps/bgrep/file/decompress.blood:110
pub fn tool_name(mut kind: Compression) -> String {
    match kind {
        Compression::Bzip2 => "bzip2".to_owned(),
        Compression::Xz => "xz".to_owned(),
        Compression::Lz4 => "lz4".to_owned(),
        Compression::Compress => "uncompress".to_owned(),
        _ => "".to_owned(),
    }
}

// apps/bgrep/file/decompress.blood:120
pub fn tool_flag(mut kind: Compression) -> String {
    match kind {
        Compression::Compress => "-c".to_owned(),
        _ => "-dc".to_owned(),
    }
}

// apps/bgrep/file/decompress.blood:129
pub fn tool_command(mut kind: Compression, mut path: &str) -> std_sys_Command {
    let mut cmd: std_sys_Command = std_sys_command(&(tool_name(kind)));
    std_sys_arg(&mut (cmd), &(tool_flag(kind)));
    std_sys_arg(&mut (cmd), "--");
    std_sys_arg(&mut (cmd), path);
    cmd.clone()
}

// apps/bgrep/file/decompress.blood:142
pub fn decompress_tool(
    mut kind: Compression,
    mut path: &str,
    mut max_out: usize,
) -> Result<Vec<u8>, DecompressError> {
    Ok({
        let mut cmd: std_sys_Command = tool_command(kind, path);
        cmd.stderr = std_sys_Stream::Null;
        let mut output: std_sys_BytesOutput = match (|| -> Result<_, IoError> {
            Ok({ (std_sys_run_bytes(cmd.clone(), max_out))? })
        })() {
            Ok(value) => value,
            Err(IoError { kind: io_kind, .. }) => match io_kind {
                std_sys_IoKind::NotFound => return Err(DecompressError::ToolMissing),
                _ => return Err(DecompressError::ToolFailed),
            },
        };
        if output.truncated {
            return Err(DecompressError::OutputTooLarge);
        };
        match output.status {
            std_sys_Exit::Code { code: code } => {
                if (code != 0) {
                    return Err(DecompressError::ToolFailed);
                };
            }
            _ => return Err(DecompressError::ToolFailed),
        };
        output.stdout
    })
}

// apps/bgrep/file/decompress.blood:166
pub fn gz_push(
    mut s: &mut DecompressStream,
    mut chunk: &[u8],
    mut budget: usize,
    mut out: &mut Vec<u8>,
) -> Result<(usize, usize), DecompressError> {
    Ok({
        match (|| -> Result<_, std_compress_gzip_Error> {
            Ok({ (((*s).gz).push_bounded(chunk, budget, out))? })
        })() {
            Ok(value) => value,
            Err(std_compress_gzip_Error::BadMagic) => return Err(DecompressError::BadMagic),
            Err(std_compress_gzip_Error::Corrupt) => return Err(DecompressError::Corrupt),
            Err(std_compress_gzip_Error::Truncated) => return Err(DecompressError::Truncated),
            Err(std_compress_gzip_Error::ChecksumMismatch) => {
                return Err(DecompressError::ChecksumMismatch);
            }
            Err(std_compress_gzip_Error::OutputTooLarge) => {
                return Err(DecompressError::OutputTooLarge);
            }
        }
    })
}

// apps/bgrep/file/decompress.blood:178
pub fn gz_finish_bounded(
    mut s: &mut DecompressStream,
    mut budget: usize,
    mut out: &mut Vec<u8>,
) -> Result<usize, DecompressError> {
    Ok({
        match (|| -> Result<_, std_compress_gzip_Error> {
            Ok({ (((*s).gz).finish_bounded(budget, out))? })
        })() {
            Ok(value) => value,
            Err(std_compress_gzip_Error::BadMagic) => return Err(DecompressError::BadMagic),
            Err(std_compress_gzip_Error::Corrupt) => return Err(DecompressError::Corrupt),
            Err(std_compress_gzip_Error::Truncated) => return Err(DecompressError::Truncated),
            Err(std_compress_gzip_Error::ChecksumMismatch) => {
                return Err(DecompressError::ChecksumMismatch);
            }
            Err(std_compress_gzip_Error::OutputTooLarge) => {
                return Err(DecompressError::OutputTooLarge);
            }
        }
    })
}

// apps/bgrep/file/decompress.blood:190
pub fn zstd_to_decompress_err(mut e: &std_compress_zstd_Error) -> DecompressError {
    match (*e).clone() {
        std_compress_zstd_Error::BadMagic => DecompressError::BadMagic,
        std_compress_zstd_Error::Corrupt => DecompressError::Corrupt,
        std_compress_zstd_Error::Truncated => DecompressError::Truncated,
        std_compress_zstd_Error::ChecksumMismatch => DecompressError::ChecksumMismatch,
        std_compress_zstd_Error::OutputTooLarge => DecompressError::OutputTooLarge,
        std_compress_zstd_Error::UnsupportedDict
        | std_compress_zstd_Error::DictMismatch
        | std_compress_zstd_Error::WindowTooLarge => DecompressError::Corrupt,
    }
}

// apps/bgrep/file/decompress.blood:201
pub fn zs_push(
    mut s: &mut DecompressStream,
    mut chunk: &[u8],
    mut budget: usize,
    mut out: &mut Vec<u8>,
) -> Result<(usize, usize), DecompressError> {
    Ok({
        match (|| -> Result<_, _> { Ok({ (((*s).zs).push_bounded(chunk, budget, out))? }) })() {
            Ok(value) => value,
            Err(e) => return Err(zstd_to_decompress_err(&(e))),
        }
    })
}

// apps/bgrep/file/decompress.blood:209
pub fn zs_finish(
    mut s: &mut DecompressStream,
    mut out: &mut Vec<u8>,
) -> Result<usize, DecompressError> {
    Ok({
        let mut decoder: std_compress_zstd_Decoder =
            std::mem::replace(&mut s.zs, std_compress_zstd_Decoder_new());
        match (|| -> Result<_, _> { Ok({ ((decoder).finish(out))? }) })() {
            Ok(value) => value,
            Err(e) => return Err(zstd_to_decompress_err(&(e))),
        }
    })
}

// apps/bgrep/file/decompress.blood:222
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ToolChild {
    pub pipe: i32,
    pub pid: i32,
}

// apps/bgrep/file/decompress.blood:224
pub fn no_tool() -> ToolChild {
    ToolChild { pipe: -(1), pid: 0 }
}

// apps/bgrep/file/decompress.blood:231
pub struct DecompressStream {
    pub kind: Compression,
    pub buffered: bool,
    pub fd: Option<std_os_BorrowedFd>,
    pub mem: Bytes,
    pub mem_at: usize,
    pub mem_src: bool,
    pub src: Bytes,
    pub have: usize,
    pub at: usize,
    pub eof: bool,
    pub done: bool,
    pub tool: ToolChild,
    pub tool_out: usize,
    pub max_out: usize,
    pub gz: std_compress_gzip_Decoder,
    pub zs: std_compress_zstd_Decoder,
}

// apps/bgrep/file/decompress.blood:257
pub fn stream_cap(mut max_out: usize) -> usize {
    if (max_out == 0usize) {
        usize::MAX
    } else {
        max_out
    }
}

// apps/bgrep/file/decompress.blood:261
pub fn zstd_options(mut max_out: usize) -> std_compress_zstd_DecodeOptions {
    std_compress_zstd_DecodeOptions {
        max_out: stream_cap(max_out),
        max_window: ZSTD_MAX_WINDOW,
    }
}

// apps/bgrep/file/decompress.blood:265
pub fn is_tool_kind(mut kind: Compression) -> bool {
    (((matches!(kind, Compression::Bzip2) || matches!(kind, Compression::Xz))
        || matches!(kind, Compression::Lz4))
        || matches!(kind, Compression::Compress))
}

// apps/bgrep/file/decompress.blood:270
pub fn new_stream(
    mut kind: Compression,
    mut fd: Option<std_os_BorrowedFd>,
    mut max_out: usize,
) -> DecompressStream {
    DecompressStream {
        kind: kind,
        buffered: false,
        fd: fd.clone(),
        mem: Vec::<u8>::new(),
        mem_at: 0,
        mem_src: false,
        src: (STREAM_CHUNK).zeroed(),
        have: 0,
        at: 0,
        eof: false,
        done: false,
        tool: no_tool(),
        tool_out: 0,
        max_out: max_out,
        gz: std_compress_gzip_Decoder_with_options(GzipOptions {
            max_out: stream_cap(max_out),
        }),
        zs: std_compress_zstd_Decoder_with_options(zstd_options(max_out)),
    }
}

// apps/bgrep/file/decompress.blood:292
pub fn replay_stream(
    mut kind: Compression,
    mut fd: Option<std_os_BorrowedFd>,
    mut data: Vec<u8>,
    mut max_out: usize,
) -> DecompressStream {
    let mut s: DecompressStream = new_stream(kind, fd.clone(), max_out);
    s.src = (data);
    s.have = (s.src).len();
    s.buffered = true;
    s.eof = true;
    s
}

// apps/bgrep/file/decompress.blood:302
pub fn tool_stream(
    mut kind: Compression,
    mut child: ToolChild,
    mut max_out: usize,
) -> DecompressStream {
    let mut s: DecompressStream = new_stream(kind, None, max_out);
    s.tool = child;
    s
}

// apps/bgrep/file/decompress.blood:311
pub fn stream_from_fd(
    mut fd: std_os_BorrowedFd,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<DecompressStream, DecompressError> {
    Ok({
        let mut path_bytes: Vec<u8> = (path).as_bytes().to_vec();
        let mut kind: Compression = detect_compression(head, &((path_bytes).as_slice()));
        if is_tool_kind(kind) {
            if (std_os_target_os() == 2u8) {
                let mut data: Vec<u8> = (decompress_tool(kind, path, max_out))?;
                return Ok(replay_stream(kind, Some(fd.clone()), data.clone(), max_out));
            };
            let mut child: ToolChild = {
                let _layers = layer("std.sys.ProcSys");
                { (spawn_tool(kind, (fd).raw_fd()))? }
            };
            return Ok(tool_stream(kind, child, max_out));
        };
        new_stream(kind, Some(fd.clone()), max_out)
    })
}

// apps/bgrep/file/decompress.blood:328
pub fn stream_from_bytes(
    mut bytes: Bytes,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<DecompressStream, DecompressError> {
    Ok({
        let mut path_bytes: Vec<u8> = (path).as_bytes().to_vec();
        let mut kind: Compression = detect_compression(head, &((path_bytes).as_slice()));
        if is_tool_kind(kind) {
            if (std_os_target_os() == 2u8) {
                let mut data: Vec<u8> = (stdin_tool_bytes(kind, &((bytes).into_vec()), max_out))?;
                return Ok(replay_stream(kind, None, data.clone(), max_out));
            };
            let mut child: ToolChild = (stdin_tool_child(kind, &((bytes).into_vec())))?;
            return Ok(tool_stream(kind, child, max_out));
        };
        let mut have: usize = (bytes).len();
        let mut s: DecompressStream = new_stream(kind, None, max_out);
        s.mem = bytes.clone();
        s.mem_src = (have > 0);
        s
    })
}

// apps/bgrep/file/decompress.blood:349
pub fn stdin_tool_child(
    mut kind: Compression,
    mut bytes: &Vec<u8>,
) -> Result<ToolChild, DecompressError> {
    Ok({
        let mut dir: String = match (|| -> Result<_, Errno> {
            Ok({ (std_os_temp_dir("/tmp".to_owned(), "bgrep-zip".to_owned()))? })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => return Err(DecompressError::ToolFailed),
        };
        let mut path: String = std_path_join(&((dir).to_owned()), "stdin");
        defer!({
            let mut _removed: bool = match (|| -> Result<_, IoError> {
                Ok({
                    (std_sys_Fs_remove_tree(&((dir).to_owned())))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(IoError { .. }) => false,
            };
        });
        let mut wrote: bool = match (|| -> Result<_, IoError> {
            Ok({
                (std_sys_Fs_write(&(path), &(*bytes)))?;
                true
            })
        })() {
            Ok(value) => value,
            Err(IoError { .. }) => false,
        };
        if !(wrote) {
            return Err(DecompressError::ToolFailed);
        };
        let mut fd: std_os_Fd = match (|| -> Result<_, Errno> {
            Ok({ (std_os_open(path.to_owned(), sys::O_RDONLY, 0))? })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => return Err(DecompressError::ToolFailed),
        };
        defer!(std_os_close_quiet(fd.clone()));
        {
            let _layers = layer("std.sys.ProcSys");
            { (spawn_tool(kind, ((fd).borrow()).raw_fd()))? }
        }
    })
}

// apps/bgrep/file/decompress.blood:365
pub fn stdin_tool_bytes(
    mut kind: Compression,
    mut bytes: &Vec<u8>,
    mut max_out: usize,
) -> Result<Vec<u8>, DecompressError> {
    Ok({
        let mut dir: String = match (|| -> Result<_, Errno> {
            Ok({ (std_os_temp_dir("/tmp".to_owned(), "bgrep-zip".to_owned()))? })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => return Err(DecompressError::ToolFailed),
        };
        let mut path: String = std_path_join(&((dir).to_owned()), "stdin");
        defer!({
            let mut _removed: bool = match (|| -> Result<_, IoError> {
                Ok({
                    (std_sys_Fs_remove_tree(&((dir).to_owned())))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(IoError { .. }) => false,
            };
        });
        let mut wrote: bool = match (|| -> Result<_, IoError> {
            Ok({
                (std_sys_Fs_write(&(path), &(*bytes)))?;
                true
            })
        })() {
            Ok(value) => value,
            Err(IoError { .. }) => false,
        };
        if !(wrote) {
            return Err(DecompressError::ToolFailed);
        };
        (decompress_tool(kind, &(path), max_out))?
    })
}

// apps/bgrep/file/decompress.blood:380
pub fn refill(mut s: &mut DecompressStream) -> Result<usize, Errno> {
    Ok({
        if (*s).mem_src {
            let mut left: usize = (((*s).mem).len() - (*s).mem_at);
            if (left == 0) {
                (*s).have = 0;
                (*s).at = 0;
                return Ok(0);
            };
            let mut n: usize = std::cmp::min(STREAM_CHUNK, left);
            let mut _win: &mut [u8] = {
                let end = STREAM_CHUNK;
                &mut ((*s).src)[0..end]
            };
            let mut from: &[u8] = (&(((*s).mem).as_slice())[(*s).mem_at..((*s).mem_at + n)]);
            for i in 0..n {
                (_win)[i] = (from)[i];
            }
            (*s).mem_at += n;
            (*s).have = n;
            (*s).at = 0;
            return Ok(n);
        };
        match (*s).fd.clone() {
            None => {
                (*s).have = 0;
                (*s).at = 0;
                0
            }
            Some(fd) => {
                let mut win: &mut [u8] = {
                    let end = STREAM_CHUNK;
                    &mut ((*s).src)[0..end]
                };
                let mut got: usize = ((fd).read(win))?;
                (*s).have = got;
                (*s).at = 0;
                got
            }
        }
    })
}

// apps/bgrep/file/decompress.blood:406
pub fn next_plain(
    mut s: &mut DecompressStream,
    mut out: &mut Vec<u8>,
    mut budget: usize,
) -> Result<Option<usize>, Errno> {
    Ok({
        loop {
            if ((*s).at < (*s).have) {
                let mut n: usize = std::cmp::min(budget, ((*s).have - (*s).at));
                (*out).extend_from_slice(&(&(((*s).src).as_slice())[(*s).at..((*s).at + n)]));
                (*s).at += n;
                return Ok(Some(n));
            };
            if (*s).buffered {
                (*s).done = true;
                return Ok(None);
            };
            if !((*s).eof) {
                let mut got: usize = (refill(&mut (*s)))?;
                if (got == 0) {
                    (*s).eof = true;
                    (*s).done = true;
                    return Ok(None);
                };
                continue;
            };
            (*s).done = true;
            return Ok(None);
        }
        None
    })
}

// apps/bgrep/file/decompress.blood:432
pub fn tool_read(mut s: &mut DecompressStream) -> Result<usize, DecompressError> {
    Ok({
        if (std_os_target_os() == 2u8) {
            (*s).done = true;
            return Err(DecompressError::ToolFailed);
        };
        (*s).at = 0;
        (*s).have = 0;
        {
            loop {
                let mut win: &mut [u8] = {
                    let end = STREAM_CHUNK;
                    &mut ((*s).src)[0..end]
                };
                let mut got: Option<i64> = match (|| -> Result<_, Errno> {
                    Ok({ Some((std_os_Libc_read((*s).tool.pipe, &mut (win)))?) })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => {
                        if (code == sys::EINTR) {
                            None
                        } else {
                            Some(-(1i64))
                        }
                    }
                };
                match got {
                    None => continue,
                    Some(value) => {
                        if (value < 0) {
                            (*s).done = true;
                            let _ = tool_end(&mut (*s), true);
                            return Err(DecompressError::ToolFailed);
                        };
                        (*s).have = (value as usize);
                        return Ok((*s).have);
                    }
                };
            }
        };
        0
    })
}

// apps/bgrep/file/decompress.blood:467
pub fn tool_end(mut s: &mut DecompressStream, mut kill: bool) -> bool {
    if (std_os_target_os() == 2u8) {
        return true;
    };
    if ((*s).tool.pipe >= 0) {
        std_sys_close_raw((*s).tool.pipe);
        (*s).tool.pipe = -(1);
    };
    if ((*s).tool.pid == 0) {
        return true;
    };
    let mut pid: i32 = (*s).tool.pid;
    (*s).tool.pid = 0;
    {
        let _layers = layer("std.sys.ProcSys");
        {
            if kill {
                let _ = std_sys_ProcSys_kill(pid, 9);
            };
            let mut status: std_sys_SpawnStatus = std_sys_SpawnStatus { value: 0 };
            {
                loop {
                    let mut reaped: bool = match (|| -> Result<_, Errno> {
                        Ok({
                            let _ = (std_sys_ProcSys_wait(pid, &mut (status), 0))?;
                            true
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => {
                            if (code == sys::EINTR) {
                                false
                            } else {
                                return false;
                            }
                        }
                    };
                    if reaped {
                        break;
                    };
                }
            };
            match std_sys_wait_exit(status.value) {
                std_sys_Exit::Code { code: code } => (code == 0),
                _ => false,
            }
        }
    }
}

// apps/bgrep/file/decompress.blood:498
pub fn next_tool(
    mut s: &mut DecompressStream,
    mut out: &mut Vec<u8>,
    mut budget: usize,
) -> Result<Option<usize>, DecompressError> {
    Ok({
        loop {
            if ((*s).at < (*s).have) {
                let mut n: usize = std::cmp::min(budget, ((*s).have - (*s).at));
                (*out).extend_from_slice(&(&(((*s).src).as_slice())[(*s).at..((*s).at + n)]));
                (*s).at += n;
                return Ok(Some(n));
            };
            let mut got: usize = (tool_read(&mut (*s)))?;
            if (got == 0) {
                (*s).done = true;
                if !(tool_end(&mut (*s), false)) {
                    return Err(DecompressError::ToolFailed);
                };
                return Ok(None);
            };
            (*s).tool_out += got;
            if ((*s).max_out > 0) && ((*s).tool_out > (*s).max_out) {
                (*s).done = true;
                let _ = tool_end(&mut (*s), true);
                return Err(DecompressError::OutputTooLarge);
            };
        }
        None
    })
}

// apps/bgrep/file/decompress.blood:525
pub fn zip_stream_close(mut s: &mut DecompressStream) -> () {
    (*s).done = true;
    let _ = tool_end(&mut (*s), true);
}

// apps/bgrep/file/decompress.blood:534
pub fn next_gzip(
    mut s: &mut DecompressStream,
    mut out: &mut Vec<u8>,
    mut budget: usize,
) -> Result<Option<usize>, Many> {
    Ok({
        loop {
            let (_, staged) = ({
                let a_1 = &[];
                gz_push(&mut (*s), a_1, budget, &mut (*out))
            })?;
            if (staged > 0) {
                return Ok(Some(staged));
            };
            if ((*s).at < (*s).have) {
                let chunk = &s.src[s.at..s.have].to_vec();
                let (used, made) = (gz_push(&mut (*s), chunk, budget, &mut (*out)))?;
                (*s).at += used;
                if (made > 0) {
                    return Ok(Some(made));
                };
                continue;
            };
            if (*s).eof {
                let mut fin: usize = (gz_finish_bounded(&mut (*s), budget, &mut (*out)))?;
                if (fin > 0) {
                    return Ok(Some(fin));
                };
                if !(((*s).gz).is_finished()) {
                    return Err(DecompressError::Truncated.into());
                };
                (*s).done = true;
                return Ok(None);
            };
            let mut got: usize = (refill(&mut (*s)))?;
            if (got == 0) {
                (*s).eof = true;
                (*s).have = 0;
                (*s).at = 0;
            };
        }
        None
    })
}

// apps/bgrep/file/decompress.blood:564
pub fn next_zstd(
    mut s: &mut DecompressStream,
    mut out: &mut Vec<u8>,
    mut budget: usize,
) -> Result<Option<usize>, Many> {
    Ok({
        loop {
            let (_, staged) = ({
                let a_1 = &[];
                zs_push(&mut (*s), a_1, budget, &mut (*out))
            })?;
            if (staged > 0) {
                return Ok(Some(staged));
            };
            if ((*s).at < (*s).have) {
                let chunk = &s.src[s.at..s.have].to_vec();
                let (used, made) = (zs_push(&mut (*s), chunk, budget, &mut (*out)))?;
                (*s).at += used;
                if (made > 0) {
                    return Ok(Some(made));
                };
                continue;
            };
            if (*s).eof {
                let mut _total: usize = (zs_finish(&mut (*s), &mut (*out)))?;
                (*s).done = true;
                return Ok(None);
            };
            let mut got: usize = (refill(&mut (*s)))?;
            if (got == 0) {
                (*s).eof = true;
                (*s).have = 0;
                (*s).at = 0;
            };
        }
        None
    })
}

// apps/bgrep/file/decompress.blood:592
pub fn stream_next(
    mut s: &mut DecompressStream,
    mut out: &mut Vec<u8>,
    mut max_step: usize,
) -> Result<Option<usize>, Many> {
    Ok({
        if (*s).done {
            return Ok(None);
        };
        let mut budget: usize = if (max_step == 0) {
            STREAM_CHUNK
        } else {
            max_step
        };
        if let Compression::Gzip = ((*s).kind) {
            return Ok((next_gzip(&mut (*s), &mut (*out), budget))?);
        };
        if let Compression::Zstd = ((*s).kind) {
            return Ok((next_zstd(&mut (*s), &mut (*out), budget))?);
        };
        if (((*s).tool.pid != 0) || ((*s).tool.pipe >= 0)) {
            return Ok((next_tool(&mut (*s), &mut (*out), budget))?);
        };
        (next_plain(&mut (*s), &mut (*out), budget))?
    })
}

// apps/bgrep/file/decompress.blood:602
pub fn stream_read_all(mut s: &mut DecompressStream, mut out: &mut Vec<u8>) -> Result<usize, Many> {
    Ok({
        let mut total: usize = 0;
        loop {
            match (stream_next(&mut (*s), &mut (*out), STREAM_CHUNK))? {
                Some(n) => {
                    total += n;
                }
                None => break,
            };
        }
        total
    })
}

// apps/bgrep/file/decompress.blood:615
pub fn decompress_bytes(
    mut bytes: Vec<u8>,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<Vec<u8>, DecompressError> {
    Ok({
        let mut path_bytes: Vec<u8> = (path).as_bytes().to_vec();
        let mut kind: Compression = detect_compression(head, &((path_bytes).as_slice()));
        if let Compression::Gzip = (kind) {
            return Ok(
                match (|| -> Result<_, std_compress_gzip_Error> {
                    Ok(
                        {
                            (std_compress_gzip_decompress((bytes).as_slice(), stream_cap(max_out)))?
                        },
                    )
                })() {
                    Ok(value) => value,
                    Err(std_compress_gzip_Error::BadMagic) => {
                        return Err(DecompressError::BadMagic);
                    }
                    Err(std_compress_gzip_Error::Corrupt) => return Err(DecompressError::Corrupt),
                    Err(std_compress_gzip_Error::Truncated) => {
                        return Err(DecompressError::Truncated);
                    }
                    Err(std_compress_gzip_Error::ChecksumMismatch) => {
                        return Err(DecompressError::ChecksumMismatch);
                    }
                    Err(std_compress_gzip_Error::OutputTooLarge) => {
                        return Err(DecompressError::OutputTooLarge);
                    }
                },
            );
        };
        if let Compression::Zstd = (kind) {
            let mut limit: usize = if (max_out == 0) {
                1usize << 30
            } else {
                max_out
            };
            return Ok(
                match (|| -> Result<_, _> {
                    Ok({ (std_compress_zstd_decompress((bytes).as_slice(), limit))? })
                })() {
                    Ok(value) => value,
                    Err(e) => return Err(zstd_to_decompress_err(&(e))),
                },
            );
        };
        if let Compression::None = (kind) {
            return Ok(bytes.clone());
        };
        return Err(DecompressError::ToolRequired);
    })
}

// apps/bgrep/file/decompress.blood:645
pub const ZIP_ERR_BASE: i32 = 7000;

// apps/bgrep/file/decompress.blood:647
pub fn zip_err_code(mut reason: DecompressError) -> i32 {
    match reason {
        DecompressError::BadMagic => ZIP_ERR_BASE,
        DecompressError::Corrupt => (ZIP_ERR_BASE + 1),
        DecompressError::Truncated => (ZIP_ERR_BASE + 2),
        DecompressError::ChecksumMismatch => (ZIP_ERR_BASE + 3),
        DecompressError::OutputTooLarge => (ZIP_ERR_BASE + 4),
        DecompressError::ToolMissing => (ZIP_ERR_BASE + 5),
        DecompressError::ToolFailed => (ZIP_ERR_BASE + 6),
        DecompressError::ToolRequired => (ZIP_ERR_BASE + 7),
    }
}

// apps/bgrep/file/decompress.blood:662
pub const ZIP_ERR_NOT_REGULAR: i32 = (ZIP_ERR_BASE + 8);

// apps/bgrep/file/decompress.blood:665
#[inline]
pub fn is_zip_err(mut code: i32) -> bool {
    ((code >= ZIP_ERR_BASE) && (code <= (ZIP_ERR_BASE + 8)))
}

// apps/bgrep/file/decompress.blood:668
pub fn zip_err_message(mut code: i32) -> String {
    if (code == ZIP_ERR_BASE) {
        "not a valid compressed file".to_owned()
    } else if (code == (ZIP_ERR_BASE + 1)) {
        "invalid compressed data".to_owned()
    } else if (code == (ZIP_ERR_BASE + 2)) {
        "truncated compressed file".to_owned()
    } else if (code == (ZIP_ERR_BASE + 3)) {
        "compressed file checksum mismatch".to_owned()
    } else if (code == (ZIP_ERR_BASE + 4)) {
        "decompressed output exceeds the size cap".to_owned()
    } else if (code == (ZIP_ERR_BASE + 5)) {
        "the decompression tool is not installed".to_owned()
    } else if (code == (ZIP_ERR_BASE + 6)) {
        "the decompression tool failed".to_owned()
    } else if (code == (ZIP_ERR_BASE + 7)) {
        "this compressed input needs a file path".to_owned()
    } else if (code == ZIP_ERR_NOT_REGULAR) {
        "not a regular file".to_owned()
    } else {
        "could not decompress".to_owned()
    }
}

// apps/bgrep/file/decompress.blood:682
pub fn zip_errno(mut reason: DecompressError) -> Errno {
    Errno {
        code: zip_err_code(reason),
    }
}

// apps/bgrep/file/decompress.blood:688
pub fn zip_file_is_compressed(mut path: &[u8]) -> bool {
    if name_is_compressed(path) {
        return true;
    };
    let mut opened: Option<std_os_Fd> = match (|| -> Result<_, Errno> {
        Ok({ Some((open_bytes(path, (sys::O_RDONLY | sys::O_NONBLOCK)))?) })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    };
    match opened.clone() {
        None => false,
        Some(fd) => {
            defer!(std_os_close_quiet(fd.clone()));
            let mut st: std_sys_CStat = match (|| -> Result<_, Errno> { Ok({ ((fd).fstat())? }) })()
            {
                Ok(value) => value,
                Err(Errno { .. }) => return true,
            };
            if ((std_sys_stat_mode(st) & 0xF000u16) != 0x8000u16) {
                return true;
            };
            let mut head: Bytes = Vec::<u8>::with_capacity(8);
            let mut got: usize = match (|| -> Result<_, Errno> {
                Ok({ (read_append(&(fd), &mut (head), 8, 8))? })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => return true,
            };
            !(matches!(
                detect_compression(&(&((head).as_slice())[0..got]), path),
                Compression::None
            ))
        }
    }
}

// apps/bgrep/file/decompress.blood:712
pub fn zip_dir_file_is_compressed(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown: &[u8],
) -> bool {
    if name_is_compressed(shown) {
        return true;
    };
    let mut opened: Option<std_os_Fd> = match (|| -> Result<_, Errno> {
        Ok({ Some(((*dir).open_file_at_in((*names).clone(), off, len))?) })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    };
    match opened.clone() {
        None => false,
        Some(fd) => {
            defer!(std_os_close_quiet(fd.clone()));
            let mut head: Bytes = Vec::<u8>::with_capacity(8);
            let mut got: usize = match (|| -> Result<_, Errno> {
                Ok({ (read_append(&(fd), &mut (head), 8, 8))? })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => return true,
            };
            !(matches!(
                detect_compression(&(&((head).as_slice())[0..got]), shown),
                Compression::None
            ))
        }
    }
}

// apps/bgrep/file/decompress.blood:728
pub const F_DUPFD_CLOEXEC: i32 = if std_os_linux() { 1030 } else { 67 };

// apps/bgrep/file/decompress.blood:735
pub fn dup_above_stdio(mut raw: i32) -> Result<i32, Errno> {
    Ok({
        if (std_os_target_os() == 2u8) {
            return Err(Errno { code: sys::ENOSYS });
        };
        (std_os_Libc_fcntl(raw, F_DUPFD_CLOEXEC, 3))?
    })
}

// apps/bgrep/file/decompress.blood:742
pub fn lift_above_stdio(mut raw: i32) -> Result<i32, Errno> {
    Ok({
        if (raw >= 3) {
            return Ok(raw);
        };
        let mut moved: i32 = (dup_above_stdio(raw))?;
        std_sys_close_raw(raw);
        moved
    })
}

// apps/bgrep/file/decompress.blood:759
pub fn spawn_tool(mut kind: Compression, mut raw: i32) -> Result<ToolChild, DecompressError> {
    Ok({
        if (std_os_target_os() == 2u8) {
            let _ = raw;
            return Err(DecompressError::ToolRequired);
        } else {
            let mut input: i32 =
                match (|| -> Result<_, Errno> { Ok({ (dup_above_stdio(raw))? }) })() {
                    Ok(value) => value,
                    Err(Errno { .. }) => return Err(DecompressError::ToolFailed),
                };
            defer!(std_sys_close_raw(input));
            let mut pair: std_sys_PipePair = std_sys_PipePair {
                read: -(1),
                write: -(1),
            };
            let mut piped: bool = match (|| -> Result<_, Errno> {
                Ok({
                    if std_os_linux() {
                        let mut _rc: i32 = (std_sys_ProcSys_pipe2(&mut (pair), sys::O_CLOEXEC))?;
                    } else {
                        let mut _rc: i32 = (std_sys_ProcSys_pipe(&mut (pair)))?;
                        (std_sys_close_on_exec(pair.read))?;
                        (std_sys_close_on_exec(pair.write))?;
                    };
                    pair.read = (lift_above_stdio(pair.read))?;
                    pair.write = (lift_above_stdio(pair.write))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => false,
            };
            if !(piped) {
                if (pair.read >= 0) {
                    std_sys_close_raw(pair.read);
                };
                if (pair.write >= 0) {
                    std_sys_close_raw(pair.write);
                };
                return Err(DecompressError::ToolFailed);
            };
            let mut actions: std_sys_SpawnActions = std_sys_SpawnActions { words: [0; 12] };
            let mut init: i32 = std_sys_ProcSys_actions_init(&mut (actions));
            if (init != 0) {
                std_sys_close_raw(pair.read);
                std_sys_close_raw(pair.write);
                return Err(DecompressError::ToolFailed);
            };
            let mut in_dup: i32 = std_sys_ProcSys_actions_dup(&mut (actions), input, 0);
            let mut out_dup: i32 = std_sys_ProcSys_actions_dup(&mut (actions), pair.write, 1);
            let mut null_err: i32 = std_sys_ProcSys_actions_open(
                &mut (actions),
                2,
                "/dev/null".to_owned(),
                sys::O_WRONLY,
                0,
            );
            let mut actions_rc: i32 = if (in_dup != 0) {
                in_dup
            } else if (out_dup != 0) {
                out_dup
            } else {
                null_err
            };
            if (actions_rc != 0) {
                let _ = std_sys_ProcSys_actions_destroy(&mut (actions));
                std_sys_close_raw(pair.read);
                std_sys_close_raw(pair.write);
                return Err(DecompressError::ToolFailed);
            };
            let mut argv: Vec<String> = Vec::<String>::with_capacity(2usize);
            (argv).push((tool_name(kind)).to_owned());
            (argv).push((tool_flag(kind)).to_owned());
            let mut envp: Vec<String> = std_sys_inherited_env();
            let mut darwin_attrs: std_sys_SpawnAttrs = std_sys_SpawnAttrs { words: [0; 48] };
            let mut has_attrs: bool = false;
            if (std_os_target_os() == 1u8) {
                if (std_sys_ProcSys_attrs_init(&mut (darwin_attrs)) != 0) {
                    let _ = std_sys_ProcSys_actions_destroy(&mut (actions));
                    std_sys_close_raw(pair.read);
                    std_sys_close_raw(pair.write);
                    return Err(DecompressError::ToolFailed);
                };
                if (std_sys_ProcSys_attrs_flags(&mut (darwin_attrs), 0x4000i16) != 0) {
                    let _ = std_sys_ProcSys_attrs_destroy(&mut (darwin_attrs));
                    let _ = std_sys_ProcSys_actions_destroy(&mut (actions));
                    std_sys_close_raw(pair.read);
                    std_sys_close_raw(pair.write);
                    return Err(DecompressError::ToolFailed);
                };
                has_attrs = true;
            };
            let mut attrs_opt: Option<std_sys_SpawnAttrs> = if has_attrs {
                Some(darwin_attrs.clone())
            } else {
                None
            };
            let mut acts: Option<std_sys_SpawnActions> = Some(actions.clone());
            let mut pid: std_sys_SpawnPid = std_sys_SpawnPid { value: 0 };
            let mut spawned: i32 = match (|| -> Result<_, Errno> {
                Ok({
                    (std_sys_ProcSys_spawn_attrs(
                        &mut (pid),
                        tool_name(kind),
                        acts.clone(),
                        attrs_opt.clone(),
                        argv.clone(),
                        envp.clone(),
                    ))?
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => code,
            };
            if has_attrs {
                let _ = std_sys_ProcSys_attrs_destroy(&mut (darwin_attrs));
            };
            let _ = std_sys_ProcSys_actions_destroy(&mut (actions));
            std_sys_close_raw(pair.write);
            if (spawned != 0) {
                std_sys_close_raw(pair.read);
                if (spawned == sys::ENOENT) {
                    return Err(DecompressError::ToolMissing);
                };
                return Err(DecompressError::ToolFailed);
            };
            ToolChild {
                pipe: pair.read,
                pid: pid.value,
            }
        }
    })
}

// apps/bgrep/file/decompress.blood:853
pub fn open_zip_stream_fd(
    mut fd: std_os_BorrowedFd,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<DecompressStream, Errno> {
    Ok({
        match (|| -> Result<_, DecompressError> {
            Ok({ (stream_from_fd(fd.clone(), head, path, max_out))? })
        })() {
            Ok(value) => value,
            Err(e) => return Err(zip_errno(e.clone())),
        }
    })
}

// apps/bgrep/file/decompress.blood:863
pub fn stream_from_fd_worker(
    mut fd: std_os_BorrowedFd,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<DecompressStream, DecompressError> {
    Ok({
        let mut path_bytes: Vec<u8> = (path).as_bytes().to_vec();
        let mut kind: Compression = detect_compression(head, &((path_bytes).as_slice()));
        if is_tool_kind(kind) {
            let mut child: ToolChild = (spawn_tool(kind, (fd).raw_fd()))?;
            return Ok(tool_stream(kind, child, max_out));
        };
        new_stream(kind, Some(fd.clone()), max_out)
    })
}

// apps/bgrep/file/decompress.blood:875
pub fn open_zip_stream_fd_worker(
    mut fd: std_os_BorrowedFd,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<DecompressStream, Errno> {
    Ok({
        match (|| -> Result<_, DecompressError> {
            Ok({ (stream_from_fd_worker(fd.clone(), head, path, max_out))? })
        })() {
            Ok(value) => value,
            Err(e) => return Err(zip_errno(e.clone())),
        }
    })
}

// apps/bgrep/file/decompress.blood:884
pub fn open_zip_stream_bytes(
    mut bytes: Bytes,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> Result<DecompressStream, Errno> {
    Ok({
        match (|| -> Result<_, DecompressError> {
            Ok({ (stream_from_bytes(bytes.clone(), head, path, max_out))? })
        })() {
            Ok(value) => value,
            Err(e) => return Err(zip_errno(e.clone())),
        }
    })
}

// apps/bgrep/file/decompress.blood:895
pub fn name_is_compressed(mut name: &[u8]) -> bool {
    !(matches!(compression_from_suffix(name), Compression::None))
}
