use super::*;
pub use std::sync::atomic::Ordering as std_sync_Ordering;
use std::{
    cell::RefCell,
    ffi::OsStr,
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
pub mod sys {
    pub const O_CREAT: i32 = 64;
    pub const O_TRUNC: i32 = 512;
    pub const O_RDWR: i32 = 2;
    pub const ENOSPC: i32 = 28;
    pub const SEEK_END: i32 = 2;
    pub const NULL_DEVICE: &str = "/dev/null";
    pub const EPIPE: i32 = 32;
    pub const O_CLOEXEC: i32 = 524288;
    pub const O_WRONLY: i32 = 1;
    pub const ESPIPE: i32 = 29;
    pub const EMFILE: i32 = 24;
    pub const SEEK_SET: i32 = 0;
    pub const SEEK_CUR: i32 = 1;
    pub const EACCES: i32 = 13;
    pub const EINVAL: i32 = 22;
    pub const ENOMEM: i32 = 12;
    pub const ENOSYS: i32 = 38;
    pub const EISDIR: i32 = 21;
    pub const ENOENT: i32 = 2;
    pub const ENOTDIR: i32 = 20;
    pub const EINTR: i32 = 4;
    pub const AT_FDCWD: i32 = -100;
    pub const AT_SYMLINK_NOFOLLOW: i32 = 256;
    pub const O_NONBLOCK: i32 = 2048;
    pub const O_RDONLY: i32 = 0;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum std_path_PathFlavor {
    Posix,
    Windows,
}
pub fn std_path_host_flavor() -> std_path_PathFlavor {
    if cfg!(windows) {
        std_path_PathFlavor::Windows
    } else {
        std_path_PathFlavor::Posix
    }
}
pub fn std_path_is_sep_in(f: std_path_PathFlavor, c: u8) -> bool {
    c == 47 || c == 92 && matches!(f, std_path_PathFlavor::Windows)
}
pub fn std_path_join(a: &str, b: &str) -> String {
    if a.is_empty() || b.starts_with('/') {
        b.into()
    } else if b.is_empty() {
        a.into()
    } else {
        format!("{}/{}", a.trim_end_matches('/'), b)
    }
}
pub fn std_path_normalize(p: &str) -> String {
    let mut out = PathBuf::new();
    for c in Path::new(p).components() {
        if c == std::path::Component::ParentDir {
            out.pop();
        } else {
            out.push(c)
        }
    }
    out.to_string_lossy().into_owned()
}
pub const fn std_os_linux() -> bool {
    cfg!(target_os = "linux")
}
pub fn std_os_target_os() -> u8 {
    if cfg!(target_os = "macos") {
        1
    } else if cfg!(windows) {
        2
    } else {
        0
    }
}
pub fn std_os_cpu_count() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}
pub fn std_os_nofile_soft_limit() -> usize {
    rustix::process::getrlimit(rustix::process::Resource::Nofile)
        .current
        .unwrap_or(u64::MAX) as usize
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum std_sys_FileKind {
    File,
    Dir,
    Symlink,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum std_sys_IoKind {
    Invalid,
    NotFound,
    NotDir,
    IsDir,
    Denied,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Errno {
    pub code: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct IoError {
    pub kind: std_sys_IoKind,
    pub path: String,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ReadError {
    Io(IoError),
    Bad(Malformed),
}
impl From<IoError> for ReadError {
    fn from(e: IoError) -> Self {
        Self::Io(e)
    }
}
impl From<Malformed> for ReadError {
    fn from(e: Malformed) -> Self {
        Self::Bad(e)
    }
}
impl From<io::Error> for Errno {
    fn from(e: io::Error) -> Self {
        Self {
            code: e.raw_os_error().unwrap_or(5),
        }
    }
}
impl From<rustix::io::Errno> for Errno {
    fn from(e: rustix::io::Errno) -> Self {
        Self {
            code: e.raw_os_error(),
        }
    }
}
macro_rules! errors {($($t:ty),*)=>{$(impl std::fmt::Display for $t{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{:?}",self)}}impl std::error::Error for $t{})*}}
errors!(Errno, IoError, ReadError);
pub fn std_sys_io_of(code: i32, path: &str) -> IoError {
    use std_sys_IoKind::*;
    IoError {
        kind: match code {
            2 => NotFound,
            13 | 1 => Denied,
            20 => NotDir,
            21 => IsDir,
            22 => Invalid,
            _ => Other,
        },
        path: path.into(),
    }
}
fn ioe(p: &str) -> impl Fn(io::Error) -> IoError + '_ {
    move |e| std_sys_io_of(e.raw_os_error().unwrap_or(22), p)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp {
    pub ns: i64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct std_sys_Stat {
    pub words: [i64; 6],
    pub len: usize,
    pub kind: std_sys_FileKind,
    pub modified: Stamp,
    pub mode: u16,
    pub ino: usize,
    pub dev: usize,
    pub blocks: i64,
}
pub type std_sys_CStat = std_sys_Stat;
pub fn std_sys_zero_stat() -> std_sys_Stat {
    std_sys_Stat {
        words: [0; 6],
        kind: std_sys_FileKind::Other,
        mode: 0,
        len: 0,
        modified: Stamp { ns: 0 },
        dev: 0,
        ino: 0,
        blocks: 0,
    }
}
pub fn std_sys_stat_meta(s: std_sys_CStat) -> std_sys_Stat {
    s
}
pub fn std_sys_stat_blocks(s: std_sys_CStat) -> i64 {
    s.blocks
}
pub fn std_sys_stat_ino(s: std_sys_CStat) -> usize {
    s.ino
}
pub fn std_sys_stat_dev(s: std_sys_CStat) -> usize {
    s.dev
}
fn kind(t: fs::FileType) -> std_sys_FileKind {
    use std_sys_FileKind::*;
    if t.is_file() {
        File
    } else if t.is_dir() {
        Dir
    } else if t.is_symlink() {
        Symlink
    } else {
        Other
    }
}
pub fn metadata(m: fs::Metadata) -> std_sys_Stat {
    std_sys_Stat {
        words: [
            m.atime(),
            m.atime_nsec(),
            m.mtime(),
            m.mtime_nsec(),
            m.ctime(),
            m.ctime_nsec(),
        ],
        len: m.size() as usize,
        kind: kind(m.file_type()),
        mode: m.mode() as u16,
        modified: Stamp {
            ns: m.mtime() * 1_000_000_000 + m.mtime_nsec(),
        },
        dev: m.dev() as usize,
        ino: m.ino() as usize,
        blocks: m.blocks() as i64,
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct std_sys_DirEntry {
    pub name: String,
    pub kind: std_sys_FileKind,
    pub hidden: bool,
}
#[derive(Clone, Debug)]
pub struct std_os_Fd(pub Arc<File>);
impl PartialEq for std_os_Fd {
    fn eq(&self, r: &Self) -> bool {
        Arc::ptr_eq(&self.0, &r.0)
    }
}
impl std_os_Fd {
    pub fn fstat(&self) -> Result<std_sys_CStat, Errno> {
        Ok(metadata(self.0.metadata()?))
    }
    pub fn raw_fd(&self) -> i32 {
        use std::os::fd::AsRawFd;
        self.0.as_raw_fd()
    }
    pub fn borrow(&self) -> Self {
        self.clone()
    }
}
pub fn std_os_close_quiet(_: std_os_Fd) {}
#[derive(Debug, Clone, PartialEq)]
pub struct std_os_DirFd(pub Option<std_os_Fd>);
pub fn std_os_DirFd_from_raw(fd: i32) -> std_os_DirFd {
    assert_eq!(fd, sys::AT_FDCWD);
    std_os_DirFd(None)
}
pub fn std_os_DirFd_into_raw(fd: std_os_DirFd) -> i32 {
    fd.0.as_ref().map_or(sys::AT_FDCWD, |f| f.raw_fd())
}
pub fn std_os_DirFd_close_quiet(_: std_os_DirFd) {}
pub fn std_os_DirFd_open_path_bytes(p: &[u8], follow: bool) -> Result<std_os_DirFd, Errno> {
    std_os_DirFd(None).child(p, follow)
}
pub fn std_os_DirFd_open_dir(path: &str) -> Result<std_os_DirFd, Errno> {
    std_os_DirFd_open_path_bytes(path.as_bytes(), true)
}
impl std_os_DirFd {
    fn path(&self) -> PathBuf {
        match &self.0 {
            Some(x) => PathBuf::from(format!("/proc/self/fd/{}", x.raw_fd())),
            None => PathBuf::from("."),
        }
    }
    pub fn borrow(&self) -> std_os_Fd {
        self.0.as_ref().unwrap().clone()
    }
    fn child(&self, p: &[u8], follow: bool) -> Result<Self, Errno> {
        use rustix::fs::{CWD, Mode, OFlags, openat};
        use std::os::fd::AsFd;
        let flags = OFlags::RDONLY
            | OFlags::DIRECTORY
            | OFlags::CLOEXEC
            | if follow {
                OFlags::empty()
            } else {
                OFlags::NOFOLLOW
            };
        let raw = openat(
            self.0.as_ref().map_or(CWD, |d| d.0.as_fd()),
            p,
            flags,
            Mode::empty(),
        )?;
        Ok(Self(Some(std_os_Fd(Arc::new(raw.into())))))
    }
    pub fn open_dir_at(&self, p: String) -> Result<Self, Errno> {
        self.child(p.as_bytes(), true)
    }
    pub fn open_dir_at_in(&self, p: &[u8], i: usize, n: usize) -> Result<Self, Errno> {
        self.child(&p[i..i + n], true)
    }
    pub fn open_dir_at_nofollow_in(&self, p: &[u8], i: usize, n: usize) -> Result<Self, Errno> {
        self.child(&p[i..i + n], false)
    }
    pub fn open_at_bytes(&self, p: &[u8], flags: i32, mode: u32) -> Result<std_os_Fd, Errno> {
        use rustix::fs::{CWD, Mode, OFlags, openat};
        use std::os::fd::AsFd;
        Ok(std_os_Fd(Arc::new(
            openat(
                self.0.as_ref().map_or(CWD, |d| d.0.as_fd()),
                p,
                OFlags::from_bits_retain(flags as _) | OFlags::CLOEXEC,
                Mode::from_bits_retain(mode),
            )?
            .into(),
        )))
    }
    pub fn fstatat_bytes(&self, p: &[u8], flags: i32) -> Result<std_sys_CStat, Errno> {
        let q = self.path().join(OsStr::from_bytes(p));
        Ok(metadata(if flags & sys::AT_SYMLINK_NOFOLLOW != 0 {
            q.symlink_metadata()?
        } else {
            q.metadata()?
        }))
    }
    pub fn fstatat_in(
        &self,
        p: &[u8],
        i: usize,
        n: usize,
        s: &mut std_sys_CStat,
        flags: i32,
    ) -> Result<(), Errno> {
        *s = self.fstatat_bytes(&p[i..i + n], flags)?;
        Ok(())
    }
}
pub enum std_sys_OpenHow {
    Read,
    ReadNonBlock,
    Truncate,
}
pub fn std_sys_Fs_open(p: &str, how: std_sys_OpenHow) -> Result<std_os_Fd, IoError> {
    if SPY.get().is_some() {
        return Err(std_sys_io_of(22, p));
    }
    let mut o = File::options();
    match how {
        std_sys_OpenHow::Read => o.read(true),
        std_sys_OpenHow::ReadNonBlock => o.read(true).custom_flags(sys::O_NONBLOCK),
        std_sys_OpenHow::Truncate => o.write(true).create(true).truncate(true),
    };
    o.open(path(p))
        .map(|f| std_os_Fd(Arc::new(f)))
        .map_err(ioe(p))
}
pub fn std_sys_Fs_close(_fd: std_os_Fd) -> Result<(), IoError> {
    Ok(())
}
pub fn std_sys_Fs_read_some(fd: std_os_Fd, b: &mut Bytes) -> Result<usize, IoError> {
    b.read_from_fd(fd, 8192)
        .map_err(|e| std_sys_io_of(e.code, ""))
}
pub fn std_sys_Fs_stat_fd(fd: std_os_Fd) -> Result<std_sys_Stat, IoError> {
    fd.fstat().map_err(|e| std_sys_io_of(e.code, ""))
}
pub fn std_sys_Fs_truncate(fd: std_os_Fd, n: usize) -> Result<(), IoError> {
    fd.0.set_len(n as u64).map_err(ioe(""))
}
pub fn std_sys_Fs_read_text(p: &str) -> Result<String, ReadError> {
    note_spy(3);
    let b = fs::read(path(p)).map_err(ioe(p))?;
    Ok(utf8(&b)?)
}
pub fn std_sys_Fs_read_into(p: &str, b: &mut Bytes) -> Result<(), IoError> {
    *b = fs::read(path(p)).map_err(ioe(p))?;
    Ok(())
}
pub fn std_sys_Fs_make_dir_all(p: &str) -> Result<(), IoError> {
    note_creation(p);
    fs::create_dir_all(path(p)).map_err(ioe(p))
}
pub fn std_sys_Fs_create_dir(p: String) -> Result<(), IoError> {
    fs::create_dir(path(&p)).map_err(ioe(&p))
}
pub fn std_sys_Fs_remove_tree(p: &str) -> Result<(), IoError> {
    let q = path(p);
    if !q.exists() {
        return Ok(());
    }
    if q.is_dir() {
        fs::remove_dir_all(q)
    } else {
        fs::remove_file(q)
    }
    .map_err(ioe(p))
}
pub fn std_sys_Fs_remove(p: &str) -> Result<(), IoError> {
    fs::remove_file(path(p)).map_err(ioe(p))
}
pub fn std_sys_Fs_write(p: &str, b: &[u8]) -> Result<(), IoError> {
    note_creation(p);
    fs::write(path(p), b).map_err(ioe(p))
}
pub fn std_sys_write_text(p: &str, b: &str) -> Result<(), IoError> {
    std_sys_Fs_write(p, b.as_bytes())
}
pub fn std_sys_Fs_exists(p: &str) -> Result<bool, IoError> {
    note_spy(2);
    path(p).try_exists().map_err(ioe(p))
}
pub fn std_sys_Fs_stat(p: &str) -> Result<std_sys_Stat, IoError> {
    note_spy(1);
    path(p).symlink_metadata().map(metadata).map_err(ioe(p))
}
pub fn std_sys_Fs_resolve(p: &str) -> Result<String, IoError> {
    let q = path(p).canonicalize().map_err(ioe(p))?;
    Ok(virtual_name(&q))
}
pub fn std_sys_Fs_list(p: &str) -> Result<Vec<std_sys_DirEntry>, IoError> {
    note_spy(0);
    let mut result = vec![];
    for e in fs::read_dir(path(p)).map_err(ioe(p))? {
        let e = e.map_err(ioe(p))?;
        let name = e.file_name().to_string_lossy().into_owned();
        let hidden =
            HIDDEN.get() && matches!(name.as_str(), "hdir" | "secret.txt" | "ign_secret.log");
        result.push(std_sys_DirEntry {
            name,
            kind: kind(e.file_type().map_err(ioe(p))?),
            hidden,
        });
    }
    if SPY.get().is_some() || ROOT.with_borrow(|r| r.is_none()) {
        result.sort_by(|a, b| a.name.cmp(&b.name))
    } else {
        CREATED.with_borrow(|order| {
            result.sort_by_key(|e| order.iter().position(|item| *item == path(p).join(&e.name)))
        });
    }
    Ok(result)
}
thread_local! {
 static CREATED:RefCell<Vec<PathBuf>>=const{RefCell::new(Vec::new())};
 static ROOT:RefCell<Option<Arc<tempfile::TempDir>>>=const{RefCell::new(None)};
 static HIDDEN:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
 static ENV:RefCell<Option<std_sys_EnvMap>>=const{RefCell::new(None)};
}
fn note_creation(p: &str) {
    if ROOT.with_borrow(|r| r.is_some()) {
        let p = path(p);
        CREATED.with_borrow_mut(|v| v.push(p))
    }
}
fn path(p: &str) -> PathBuf {
    ROOT.with_borrow(|d| {
        d.as_ref()
            .map_or_else(|| p.into(), |d| d.path().join(p.trim_start_matches('/')))
    })
}
fn virtual_name(p: &Path) -> String {
    ROOT.with_borrow(|d| {
        d.as_ref()
            .and_then(|d| p.strip_prefix(d.path()).ok())
            .map_or_else(
                || p.to_string_lossy().into_owned(),
                |x| format!("/{}", x.display()),
            )
    })
}
pub fn std_sys_Env_var(k: &str) -> Option<String> {
    ENV.with_borrow(|m| match m {
        Some(m) => m.get(k).cloned(),
        None => std::env::var(k).ok(),
    })
}
pub type std_sys_EnvMap = HashMap<String, String>;
pub fn std_sys_EnvMap_from_in<T>(
    _: T,
    pairs: &[(String, String)],
) -> Result<std_sys_EnvMap, IoError> {
    Ok(pairs.iter().cloned().collect())
}
pub fn std_sys_EnvMap_empty_in<T>(_: T) -> std_sys_EnvMap {
    HashMap::new()
}
pub type std_test_TempDir = Arc<tempfile::TempDir>;
pub fn std_test_TempDir_path(td: std_test_TempDir) -> String {
    td.path().to_string_lossy().into_owned()
}
pub fn std_test_TempDir_new_in(base: String, pre: String) -> Result<std_test_TempDir, IoError> {
    tempfile::Builder::new()
        .prefix(&pre)
        .tempdir_in(base)
        .map(Arc::new)
        .map_err(ioe(""))
}
pub fn std_test_TempDir_with_prefix(pre: String) -> Result<std_test_TempDir, IoError> {
    tempfile::Builder::new()
        .prefix(&pre)
        .tempdir()
        .map(Arc::new)
        .map_err(ioe(""))
}
pub fn std_test_TempDir_close_quiet(_td: std_test_TempDir) {}
pub type std_test_MemFs = std_test_TempDir;
pub fn std_test_MemFs_new() -> std_test_MemFs {
    Arc::new(tempfile::tempdir().unwrap())
}
fn mempath(d: &std_test_MemFs, p: &str) -> PathBuf {
    d.path().join(p.trim_start_matches('/'))
}
pub fn std_test_MemFs_write(
    d: &mut std_test_MemFs,
    p: String,
    data: impl AsRef<[u8]>,
) -> Result<(), IoError> {
    fs::write(mempath(d, &p), data).map_err(ioe(&p))
}
pub fn std_test_MemFs_make_dir_all(d: &mut std_test_MemFs, p: String) -> Result<(), IoError> {
    fs::create_dir_all(mempath(d, &p)).map_err(ioe(&p))
}
pub fn std_test_MemFs_symlink(
    d: &mut std_test_MemFs,
    p: String,
    target: String,
) -> Result<(), IoError> {
    std::os::unix::fs::symlink(
        if target.starts_with("/") {
            mempath(d, &target)
        } else {
            PathBuf::from(target)
        },
        mempath(d, &p),
    )
    .map_err(ioe(&p))
}
#[cfg(test)]
pub fn layer(name: &str) -> impl Drop {
    let prev = (
        ROOT.with_borrow(Clone::clone),
        HIDDEN.get(),
        ENV.with_borrow(Clone::clone),
    );
    match name {
        "SymlinkLoopFs" => {
            ROOT.replace(Some(build_symlink_loop_memfs()));
        }
        "HiddenTagFs" => {
            ROOT.replace(Some(build_hidden_tag_memfs()));
            HIDDEN.set(true);
        }
        "WalkUserProfileEnv" => {
            ENV.replace(Some(walk_test_env_map_userprofile()));
        }
        "WalkHomeBeatsProfileEnv" => {
            ENV.replace(Some(walk_test_env_map_homebeats()));
        }
        "std.sys.MemFs" => {
            ROOT.replace(Some(std_test_MemFs_new()));
        }
        _ => (),
    }
    scopeguard::guard(prev, |(r, h, e)| {
        ROOT.replace(r);
        HIDDEN.set(h);
        ENV.replace(e);
    })
}
pub fn std_sys_command(p: &str) -> std::process::Command {
    std::process::Command::new(p)
}
pub fn std_sys_arg(c: &mut std::process::Command, s: &str) {
    c.arg(s);
}
pub fn std_sys_Process_run(
    mut cmd: std::process::Command,
) -> Result<std::process::Output, IoError> {
    cmd.output().map_err(ioe(""))
}

pub fn std_bytes_cmp(a: &[u8], b: &[u8]) -> Ordering {
    a.cmp(b)
}
pub fn std_bytes_validate_utf8(a: &[u8]) -> Result<(), Malformed> {
    std::str::from_utf8(a).map(|_| ()).map_err(|e| Malformed {
        at: e.valid_up_to(),
    })
}
pub fn std_bytes_load_u64_be(a: &[u8], i: usize) -> usize {
    usize::from_be_bytes(a[i..i + 8].try_into().unwrap())
}
pub fn std_bytes_find_stop_nibble(
    a: &[u8],
    lo: usize,
    hi: usize,
    l: [u8; 16],
    h: [u8; 16],
) -> usize {
    (lo..hi)
        .find(|&i| l[(a[i] & 15) as usize] & h[(a[i] >> 4) as usize] != 0)
        .unwrap_or(hi)
}
pub fn std_text_push_byte(s: &mut String, b: u8) {
    s.push(b as char)
}
pub fn std_text_ascii_lower_str(s: &str) -> String {
    s.to_ascii_lowercase()
}
pub fn std_text_eq_ignore_ascii_case(s: &str, t: &str) -> bool {
    s.eq_ignore_ascii_case(t)
}
pub fn std_text_split(s: &str, sep: String) -> Vec<String> {
    s.split(&sep).map(str::to_owned).collect()
}
pub trait ByteOps {
    fn push_u32_le(&mut self, b: u32);
    fn put_u32_le(&mut self, at: usize, b: u32);
    fn push_u64_le(&mut self, b: usize);
    fn read_from_fd(&mut self, f: std_os_Fd, n: usize) -> Result<usize, Errno>;
    fn into_str_lossy(self) -> String;
}
impl ByteOps for Bytes {
    fn push_u32_le(&mut self, b: u32) {
        self.extend(b.to_le_bytes())
    }
    fn put_u32_le(&mut self, at: usize, b: u32) {
        self[at..at + 4].copy_from_slice(&b.to_le_bytes())
    }
    fn push_u64_le(&mut self, b: usize) {
        self.extend(b.to_le_bytes())
    }
    fn read_from_fd(&mut self, f: std_os_Fd, n: usize) -> Result<usize, Errno> {
        self.reserve(n.max(1));
        Ok(rustix::io::retry_on_intr(|| {
            rustix::io::read(&*f.0, rustix::buffer::spare_capacity(self))
        })
        .map_err(std::io::Error::from)?)
    }
    fn into_str_lossy(self) -> String {
        String::from_utf8_lossy(&self).into_owned()
    }
}
pub trait Zeroed {
    fn zeroed(self) -> Bytes;
}
impl Zeroed for usize {
    fn zeroed(self) -> Bytes {
        vec![0; self]
    }
}
pub fn std_simd_u8x32_store(v: Lane<32>, dst: &mut [u8], i: usize) {
    dst[i..i + 32].copy_from_slice(&v.0)
}
pub fn std_simd_u8x16_store(v: Lane<16>, dst: &mut [u8], i: usize) {
    dst[i..i + 16].copy_from_slice(&v.0)
}
#[derive(Clone, Copy)]
pub struct U32x4([u32; 4]);
impl U32x4 {
    pub fn splat(v: u32) -> Self {
        Self([v; 4])
    }
    pub fn eqv(self, b: Self) -> Lane<4> {
        Lane(std::array::from_fn(|i| {
            if self.0[i] == b.0[i] { 255 } else { 0 }
        }))
    }
}
impl std::ops::BitAnd for U32x4 {
    type Output = Self;
    fn bitand(self, r: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] & r.0[i]))
    }
}
pub fn std_simd_u32x4_load_slice(s: &[u32], i: usize) -> U32x4 {
    U32x4(s[i..i + 4].try_into().unwrap())
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RawDirent {
    pub name_off: usize,
    pub name_len: usize,
    pub dtype: u8,
    pub hidden: bool,
    pub ino: usize,
}
pub struct std_os_DirCursor {
    at: usize,
    filled: usize,
}
pub fn std_os_DirCursor_new() -> std_os_DirCursor {
    std_os_DirCursor { at: 0, filled: 0 }
}
thread_local! {
    /// Kernel records for one getdents64 call, reused across directories.
    static DIRENTS: std::cell::RefCell<Bytes> = const { std::cell::RefCell::new(Vec::new()) };
}
impl std_os_DirCursor {
    pub fn chunk_bytes(&self) -> usize {
        self.filled
    }
    /// Makes one getdents64 call on `fd` and repacks its records into `b`.
    pub fn read_chunk(&mut self, fd: std_os_DirFd, b: &mut Bytes, n: usize) -> Result<bool, Errno> {
        use rustix::fs::{FileType, RawDir};
        b.clear();
        b.reserve(n);
        self.at = 0;
        let fd = fd.borrow();
        DIRENTS.with_borrow_mut(|kernel| -> Result<(), Errno> {
            // RawDir skips up to seven bytes to align its records.
            kernel.reserve(n + 8);
            let mut dir = RawDir::new(&*fd.0, &mut kernel.spare_capacity_mut()[..n + 8]);
            while let Some(ent) = dir.next() {
                let ent = ent?;
                let name = ent.file_name().to_bytes();
                let size = (20 + name.len()).next_multiple_of(8);
                let start = b.len();
                b.extend(ent.ino().to_ne_bytes());
                b.extend([0; 8]);
                b.extend((size as u16).to_ne_bytes());
                b.push(match ent.file_type() {
                    FileType::Directory => 4,
                    FileType::RegularFile => 8,
                    FileType::Symlink => 10,
                    FileType::Unknown => 0,
                    _ => 1,
                });
                b.extend_from_slice(name);
                b.resize(start + size, 0);
                if dir.is_buffer_empty() {
                    break;
                }
            }
            Ok(())
        })?;
        self.filled = b.len();
        Ok(self.filled != 0)
    }
    pub fn next_in_chunk(&mut self, b: &[u8]) -> Result<Option<RawDirent>, Errno> {
        while self.at < self.filled {
            let a = self.at;
            self.at += std_bytes_load_u16_le(b, a + 16) as usize;
            let from = a + 19;
            let end = std_bytes_find_byte(b, from, self.at, 0);
            if matches!(&b[from..end], b"." | b"..") {
                continue;
            }
            return Ok(Some(RawDirent {
                name_off: from,
                name_len: end - from,
                dtype: b[a + 18],
                hidden: false,
                ino: std_bytes_load_u64_le(b, a),
            }));
        }
        Ok(None)
    }
}
pub fn DarwinBulkSys_getattrlistbulk<A, B>(_: i32, _: A, _: &mut [u8], _: B) -> Result<i32, Errno> {
    Err(Errno { code: sys::ENOSYS })
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct std_os_DirPin(usize);
#[derive(Clone, Debug)]
pub struct std_os_DirPinPool {
    cap: u32,
    pool: Arc<Mutex<(usize, HashMap<usize, (std_os_DirFd, u32)>)>>,
}
impl PartialEq for std_os_DirPinPool {
    fn eq(&self, r: &Self) -> bool {
        Arc::ptr_eq(&self.pool, &r.pool)
    }
}
pub fn std_os_DirPinPool_new(cap: u32) -> std_os_DirPinPool {
    std_os_DirPinPool {
        cap,
        pool: Default::default(),
    }
}
pub fn std_os_DirPinPool_close(p: std_os_DirPinPool) {
    p.pool.lock().unwrap().1.clear()
}
impl std_os_DirPinPool {
    pub fn pin_or_close(&self, d: std_os_DirFd, n: u32) -> Option<std_os_DirPin> {
        let mut p = self.pool.lock().unwrap();
        if n == 0 || p.1.len() >= self.cap as usize {
            return None;
        }
        p.0 += 1;
        let id = p.0;
        p.1.insert(id, (d, n));
        Some(std_os_DirPin(id))
    }
    pub fn release(&self, pin: std_os_DirPin) {
        let mut p = self.pool.lock().unwrap();
        if let Some((_, n)) = p.1.get_mut(&pin.0) {
            *n -= 1;
            if *n == 0 {
                p.1.remove(&pin.0);
            }
        }
    }
    pub fn pinned_count(&self) -> u32 {
        self.pool.lock().unwrap().1.len() as u32
    }
}

#[derive(Clone, Debug)]
pub struct std_sync_Atomic<T>(Arc<Mutex<T>>);
pub fn std_sync_Atomic_new<T>(v: T) -> std_sync_Atomic<T> {
    std_sync_Atomic(Arc::new(Mutex::new(v)))
}
pub fn std_sync_Atomic_into_inner<T: Copy>(v: std_sync_Atomic<T>) -> T {
    *v.0.lock().unwrap()
}
impl<T: Copy> std_sync_Atomic<T> {
    pub fn load(&self, _: std_sync_Ordering) -> T {
        *self.0.lock().unwrap()
    }
    pub fn store(&self, v: T, _: std_sync_Ordering) {
        *self.0.lock().unwrap() = v
    }
    pub fn fetch_add(&self, v: T, _: std_sync_Ordering) -> T
    where
        T: std::ops::AddAssign,
    {
        let mut a = self.0.lock().unwrap();
        let prev = *a;
        *a += v;
        prev
    }
    pub fn fetch_sub(&self, v: T, _: std_sync_Ordering) -> T
    where
        T: std::ops::SubAssign,
    {
        let mut a = self.0.lock().unwrap();
        let prev = *a;
        *a -= v;
        prev
    }
    pub fn fetch_or(&self, v: T, _: std_sync_Ordering) -> T
    where
        T: std::ops::BitOrAssign,
    {
        let mut a = self.0.lock().unwrap();
        let prev = *a;
        *a |= v;
        prev
    }
}
#[derive(Clone, Debug)]
pub struct std_sync_Mutex<T>(Arc<Mutex<T>>);
pub fn std_sync_Mutex_new<T>(v: T) -> std_sync_Mutex<T> {
    std_sync_Mutex(Arc::new(Mutex::new(v)))
}
pub fn std_sync_Mutex_into_inner<T: Clone>(v: std_sync_Mutex<T>) -> T {
    v.0.lock().unwrap().clone()
}
impl<T> std_sync_Mutex<T> {
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        f(&mut *self.0.lock().unwrap())
    }
}
#[derive(Clone, Debug)]
pub struct std_sync_Channel<T> {
    tx: Arc<Mutex<Option<crossbeam_channel::Sender<T>>>>,
    rx: crossbeam_channel::Receiver<T>,
}
#[derive(Debug, Clone)]
pub enum std_sync_SendError<T> {
    Closed { item: T },
    Full { item: T },
}
#[derive(Debug)]
pub struct ChannelClosed {}
pub fn std_sync_Channel_unbounded<T>() -> std_sync_Channel<T> {
    let (tx, rx) = crossbeam_channel::unbounded();
    std_sync_Channel {
        tx: Arc::new(Mutex::new(Some(tx))),
        rx,
    }
}
impl<T> std_sync_Channel<T> {
    pub fn close(&self) {
        self.tx.lock().unwrap().take();
    }
    pub fn is_closed(&self) -> bool {
        self.tx.lock().unwrap().is_none()
    }
    pub fn send(&self, item: T) -> Result<(), std_sync_SendError<T>> {
        let Some(tx) = self.tx.lock().unwrap().clone() else {
            return Err(std_sync_SendError::Closed { item });
        };
        tx.send(item)
            .map_err(|e| std_sync_SendError::Closed { item: e.0 })
    }
    pub fn recv(&self) -> Result<T, ChannelClosed> {
        self.rx.recv().map_err(|_| ChannelClosed {})
    }
}
pub fn std_sync_Channel_into_vec<T>(c: std_sync_Channel<T>) -> Vec<T> {
    c.rx.try_iter().collect()
}
pub fn std_tasks_run_workers<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    std::thread::scope(|s| {
        let f = &f;
        (0..n)
            .map(|i| s.spawn(move || f(i)))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect()
    })
}
pub struct WaitFlag(Mutex<bool>, std::sync::Condvar);
pub fn std_sync_WaitFlag_new() -> WaitFlag {
    WaitFlag(Mutex::new(false), Default::default())
}
pub fn std_sync_WaitFlag_close(_: WaitFlag) {}
impl WaitFlag {
    pub fn notify_all(&self) {
        *self.0.lock().unwrap() = true;
        self.1.notify_all()
    }
    pub fn wait_timeout(&self, ns: usize) -> bool {
        *self
            .1
            .wait_timeout_while(
                self.0.lock().unwrap(),
                std::time::Duration::from_nanos(ns as u64),
                |v| !*v,
            )
            .unwrap()
            .0
    }
}
impl std::fmt::Display for Glob {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut s = String::new();
        Glob_show(self, &mut s);
        write!(f, "{s}")
    }
}
pub trait View {
    fn as_bytes(&self) -> &[u8];
}
impl View for Bytes {
    fn as_bytes(&self) -> &[u8] {
        self
    }
}
pub trait Lookup {
    fn lookup_bytes(&self, key: &[u8]) -> Option<usize>;
}
impl Lookup for HashMap<String, usize> {
    fn lookup_bytes(&self, key: &[u8]) -> Option<usize> {
        self.get(std::str::from_utf8(key).ok()?).copied()
    }
}
impl<T> std_sync_Channel<T> {
    pub fn len(&self) -> usize {
        self.rx.len()
    }
}
pub trait Replace<T> {
    fn replace(&mut self, i: usize, v: T) -> Result<T, NotFound>;
}
impl<T> Replace<T> for Vec<T> {
    fn replace(&mut self, i: usize, v: T) -> Result<T, NotFound> {
        self.get_mut(i)
            .map(|p| std::mem::replace(p, v))
            .ok_or(NotFound {})
    }
}
impl PartialEq for Glob {
    fn eq(&self, r: &Self) -> bool {
        Glob_eq(self, r)
    }
}
impl<T: Copy + PartialEq> std_sync_Atomic<T> {
    pub fn compare_exchange(
        &self,
        old: T,
        new: T,
        _: std_sync_Ordering,
        _: std_sync_Ordering,
    ) -> (T, bool) {
        let mut a = self.0.lock().unwrap();
        let prev = *a;
        if prev == old {
            *a = new
        }
        (prev, prev == old)
    }
}
impl<T> std_sync_Channel<T> {
    pub fn try_send(&self, item: T) -> Result<(), std_sync_SendError<T>> {
        let Some(tx) = self.tx.lock().unwrap().clone() else {
            return Err(std_sync_SendError::Closed { item });
        };
        tx.try_send(item).map_err(|e| {
            if e.is_full() {
                std_sync_SendError::Full {
                    item: e.into_inner(),
                }
            } else {
                std_sync_SendError::Closed {
                    item: e.into_inner(),
                }
            }
        })
    }
}
impl<T> std_sync_Mutex<T> {
    pub fn with_try<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        self.with(f)
    }
}
impl std_os_DirFd {
    pub fn open_file_at_in(
        &self,
        p: impl AsRef<[u8]>,
        i: usize,
        n: usize,
    ) -> Result<std_os_Fd, Errno> {
        self.open_at_bytes(&p.as_ref()[i..i + n], sys::O_RDONLY, 0)
    }
    pub fn raw_fd(&self) -> i32 {
        self.0.as_ref().map_or(sys::AT_FDCWD, |x| x.raw_fd())
    }
    pub fn fstat(&self) -> Result<std_sys_CStat, Errno> {
        Ok(metadata(self.path().metadata()?))
    }
    pub fn linux_fs_magic(&self) -> Result<usize, Errno> {
        Ok(match &self.0 {
            Some(fd) => rustix::fs::fstatfs(&*fd.0)?,
            None => rustix::fs::statfs(self.path())?,
        }
        .f_type as usize)
    }
}
impl Errno {
    pub fn message(&self) -> String {
        std::io::Error::from_raw_os_error(self.code).to_string()
    }
}
impl std::fmt::Display for std_sys_IoKind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
thread_local! {static SPY:std::cell::Cell<Option<[usize;4]>>=const{std::cell::Cell::new(None)};}
fn note_spy(i: usize) {
    if let Some(mut v) = SPY.get() {
        v[i] += 1;
        SPY.set(Some(v))
    }
}
pub fn spy_counts() -> Option<[usize; 4]> {
    SPY.get()
}
pub fn test_environment(env: Option<std_sys_EnvMap>, root: Option<std_test_TempDir>) -> impl Drop {
    let prev = (
        ENV.with_borrow(Clone::clone),
        ROOT.with_borrow(Clone::clone),
        SPY.get(),
    );
    if env.is_some() {
        ENV.replace(env);
    }
    if root.is_some() {
        ROOT.replace(root);
        SPY.set(Some([0; 4]));
    }
    scopeguard::guard(prev, |(e, r, s)| {
        ENV.replace(e);
        ROOT.replace(r);
        SPY.set(s);
    })
}
pub fn std_sys_Env_Test_set(k: String, v: String) {
    ENV.with_borrow_mut(|e| e.get_or_insert_with(Default::default).insert(k, v));
}
impl std_os_DirFd {
    pub fn mkdir_at_bytes(&self, p: &[u8], mode: u32) -> Result<(), Errno> {
        use std::os::fd::AsFd;
        Ok(rustix::fs::mkdirat(
            self.0.as_ref().map_or(rustix::fs::CWD, |f| f.0.as_fd()),
            p,
            rustix::fs::Mode::from_bits_retain(mode),
        )?)
    }
}
impl std_os_Fd {
    pub fn pwrite(&self, b: &[u8], off: usize) -> Result<usize, Errno> {
        use std::os::unix::fs::FileExt;
        Ok(self.0.write_at(b, off as u64)?)
    }
}
impl std_os_DirFd {
    pub fn open_dir_at_nofollow_bytes(&self, p: impl AsRef<[u8]>) -> Result<Self, Errno> {
        self.child(p.as_ref(), false)
    }
}
