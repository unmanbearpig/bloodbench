pub struct std_sys_StatLayout {
    pub atime_at: usize,
    pub mtime_at: usize,
    pub ctime_at: usize,
}
pub fn std_sys_stat_layout() -> std_sys_StatLayout {
    std_sys_StatLayout {
        atime_at: 0,
        mtime_at: 2,
        ctime_at: 4,
    }
}
pub struct std_os_Timespec {
    pub sec: i64,
    pub nsec: i64,
}
pub fn std_sys_stat_mtime(s: std_sys_Stat) -> std_os_Timespec {
    std_os_Timespec {
        sec: s.words[2],
        nsec: s.words[3],
    }
}
pub fn std_sys_stat_ctime(s: std_sys_Stat) -> std_os_Timespec {
    std_os_Timespec {
        sec: s.words[4],
        nsec: s.words[5],
    }
}
pub fn std_sys_stat_mode(s: std_sys_Stat) -> u16 {
    s.mode
}
pub fn std_sys_stat_size(s: std_sys_Stat) -> i64 {
    s.len as i64
}
pub fn std_os_regular_file_size(f: std_os_Fd) -> usize {
    f.0.metadata()
        .ok()
        .filter(|s| s.is_file())
        .map_or(0, |s| s.len() as usize)
}
pub fn std_os_Libc_fstat(fd: i32, s: &mut std_sys_Stat) -> Result<i32, Errno> {
    *s = metadata(std::fs::metadata(format!("/proc/self/fd/{fd}"))?);
    Ok(0)
}
pub use self::std_os_Libc_fstat as std_sys_win_fstat;
pub fn std_os_open_bytes(p: &[u8], flags: i32, m: u32) -> Result<std_os_Fd, Errno> {
    std_os_DirFd(None).open_at_bytes(p, flags, m)
}
pub fn std_os_open(p: String, flags: i32, m: u32) -> Result<std_os_Fd, Errno> {
    std_os_open_bytes(p.as_bytes(), flags, m)
}
pub fn std_os_temp_dir(root: String, prefix: String) -> Result<String, Errno> {
    Ok(tempfile::Builder::new()
        .prefix(&prefix)
        .tempdir_in(root)?
        .keep()
        .to_string_lossy()
        .into_owned())
}
pub fn std_os_mkdir_all(p: String) -> Result<(), Errno> {
    Ok(std::fs::create_dir_all(p)?)
}
pub fn std_os_replace_file(p: String, data: &[u8], _: ()) -> Result<(), Errno> {
    let mut tmp = tempfile::NamedTempFile::new_in(std::path::Path::new(&p).parent().unwrap())?;
    tmp.write_all(data)?;
    tmp.persist(p).map_err(|e| e.error)?;
    Ok(())
}
pub fn std_os_o_nofollow() -> i32 {
    rustix::fs::OFlags::NOFOLLOW.bits() as i32
}
pub fn std_os_io_end(a: usize, b: usize) -> usize {
    b.min(a.saturating_add(0x7ffff000))
}
static FDS: LazyLock<Mutex<HashMap<i32, std_os_Fd>>> = LazyLock::new(Default::default);
pub fn std_os_into_raw(f: std_os_Fd) -> i32 {
    let n = f.raw_fd();
    FDS.lock().unwrap().insert(n, f);
    n
}
pub fn std_os_from_raw(n: i32) -> std_os_Fd {
    if n == 0 {
        return std_os_Fd(Arc::new(rustix::io::dup(std::io::stdin()).unwrap().into()));
    }
    let f = FDS.lock().unwrap().remove(&n);
    f.expect("raw descriptor was transferred to the registry")
}
pub fn std_sys_close_raw(n: i32) {
    FDS.lock().unwrap().remove(&n);
}
fn raw_file(n: i32) -> Result<std_os_Fd, Errno> {
    if let Some(f) = FDS.lock().unwrap().get(&n) {
        return Ok(f.clone());
    }
    std_os_open(format!("/proc/self/fd/{n}"), 0, 0)
}
pub fn std_os_write_raw_all(n: i32, d: &[u8]) -> Result<(), Errno> {
    #[cfg(test)]
    if n == 1 {
        if let Some(r) = test_write() {
            return r;
        }
    }
    match n {
        1 => {
            let mut rest = d;
            while !rest.is_empty() {
                match rustix::io::write(std::io::stdout(), rest) {
                    Ok(n) => rest = &rest[n..],
                    Err(rustix::io::Errno::INTR) => continue,
                    Err(e) => return Err(e.into()),
                }
            }
        }
        2 => std::io::stderr().write_all(d)?,
        _ => (&*raw_file(n)?.0).write_all(d)?,
    }
    Ok(())
}
pub fn std_os_Libc_read(n: i32, d: &mut [u8]) -> Result<i64, Errno> {
    Ok((&*raw_file(n)?.0).read(d)? as i64)
}
pub trait FdOps {
    fn read(&self, b: &mut [u8]) -> Result<usize, Errno>;
    fn lseek(&self, n: i64, mode: i32) -> Result<usize, Errno>;
}
impl FdOps for std_os_Fd {
    fn read(&self, b: &mut [u8]) -> Result<usize, Errno> {
        Ok((&*self.0).read(b)?)
    }
    fn lseek(&self, n: i64, mode: i32) -> Result<usize, Errno> {
        Ok((&*self.0).seek(match mode {
            0 => SeekFrom::Start(n as u64),
            1 => SeekFrom::Current(n),
            _ => SeekFrom::End(n),
        })? as usize)
    }
}
pub trait Append<T> {
    fn append_move(&mut self, b: Vec<T>);
}
impl<T> Append<T> for Vec<T> {
    fn append_move(&mut self, b: Vec<T>) {
        self.extend(b)
    }
}
pub trait GrepByteOps {
    fn consume(&mut self, n: usize);
    fn push_u64(&mut self, n: usize);
    fn push_u16_le(&mut self, n: u16);
    fn push_scalar(&mut self, n: u32);
    fn is_valid_utf8(&self) -> bool;
    fn read_at(&mut self, n: i32, at: usize, len: usize) -> Result<usize, Errno>;
    fn read_from_fd_upto(&mut self, f: std_os_Fd, len: usize) -> Result<usize, Errno>;
    fn from_vec(v: Bytes) -> Self;
    fn into_vec(self) -> Bytes;
    fn with_capacity_u8(n: usize) -> Self;
}
impl GrepByteOps for Bytes {
    fn consume(&mut self, n: usize) {
        self.drain(..n);
    }
    fn push_u64(&mut self, n: usize) {
        write!(self, "{n}").unwrap()
    }
    fn push_u16_le(&mut self, n: u16) {
        self.extend(n.to_le_bytes())
    }
    fn push_scalar(&mut self, n: u32) {
        self.extend_from_slice(
            char::from_u32(n)
                .unwrap()
                .encode_utf8(&mut [0; 4])
                .as_bytes(),
        )
    }
    fn is_valid_utf8(&self) -> bool {
        std::str::from_utf8(self).is_ok()
    }
    fn read_at(&mut self, n: i32, at: usize, len: usize) -> Result<usize, Errno> {
        let f = raw_file(n)?;
        let start = self.len();
        while self.len() - start < len {
            let i = self.len();
            self.resize((i + 262144).min(start + len), 0);
            let got = f.0.read_at(&mut self[i..], (at + i - start) as u64);
            self.truncate(i + got.as_ref().copied().unwrap_or(0));
            if got? == 0 {
                break;
            }
        }
        Ok(self.len() - start)
    }
    fn read_from_fd_upto(&mut self, f: std_os_Fd, len: usize) -> Result<usize, Errno> {
        let at = self.len();
        self.resize(at + len, 0);
        let n = f.read(&mut self[at..]);
        self.truncate(at + n.as_ref().copied().unwrap_or(0));
        n
    }
    fn from_vec(v: Bytes) -> Self {
        v
    }
    fn into_vec(self) -> Bytes {
        self
    }
    fn with_capacity_u8(n: usize) -> Self {
        Self::with_capacity(n)
    }
}
#[derive(Debug, Clone, Default)]
pub struct std_ReadMap(Option<Arc<MapData>>);
#[cfg(feature = "unsafe")]
type MapData = memmap2::Mmap;
#[cfg(not(feature = "unsafe"))]
type MapData = Bytes;
pub fn std_ReadMap_empty() -> std_ReadMap {
    Default::default()
}
pub fn std_ReadMap_close(_: std_ReadMap) -> Result<(), Errno> {
    Ok(())
}
pub fn std_ReadMap_view_of(m: &std_ReadMap) -> &[u8] {
    m.0.as_ref().map_or(&[], |v| &v[..])
}
pub fn std_ReadMap_len(m: &std_ReadMap) -> usize {
    std_ReadMap_view_of(m).len()
}
pub fn std_os_mmap_ro_fd(f: std_os_Fd, n: usize) -> Result<std_ReadMap, Errno> {
    let stat = f.0.metadata()?;
    if !stat.is_file() || n as u64 > stat.len() {
        return Err(Errno { code: sys::EINVAL });
    }
    if n == 0 {
        return Ok(Default::default());
    }
    #[cfg(feature = "unsafe")]
    // A mapped input must remain unchanged until the last reader has finished.
    let data = unsafe { memmap2::MmapOptions::new().len(n).map(&*f.0)? };
    #[cfg(not(feature = "unsafe"))]
    let data = {
        let mut v = vec![0; n];
        f.0.read_exact_at(&mut v, 0)?;
        v
    };
    Ok(std_ReadMap(Some(Arc::new(data))))
}
#[derive(Debug, Clone, PartialEq)]
pub struct std_path_OsPath(Bytes);
impl std_path_OsPath {
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
    pub fn display_safe(&self) -> String {
        String::from_utf8_lossy(&self.0).into_owned()
    }
}
pub fn std_path_OsPath_from_bytes(b: &[u8]) -> std_path_OsPath {
    std_path_OsPath(b.to_vec())
}
pub fn std_path_OsPath_from_str(s: String) -> std_path_OsPath {
    std_path_OsPath(s.into_bytes())
}
pub fn std_path_parent_in(f: std_path_PathFlavor, p: String) -> Option<String> {
    let i = p
        .as_bytes()
        .iter()
        .rposition(|&c| std_path_is_sep_in(f, c))?;
    Some(p[..i.max(1)].to_owned())
}
pub fn std_path_is_abs_in(f: std_path_PathFlavor, p: impl AsRef<str>) -> bool {
    match f {
        std_path_PathFlavor::Posix => p.as_ref().starts_with('/'),
        _ => matches!(
            std_path_parse_win_prefix(p.as_ref().to_owned()).kind,
            WinKind::DriveAbs
                | WinKind::Unc
                | WinKind::VerbatimDrive
                | WinKind::VerbatimUnc
                | WinKind::Device
                | WinKind::Verbatim
        ),
    }
}
pub fn std_path_normalize_in(_: std_path_PathFlavor, p: String) -> String {
    std_path_normalize(&p)
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WinKind {
    DriveAbs,
    DriveRel,
    VerbatimDrive,
    Rooted,
    Unc,
    VerbatimUnc,
    Verbatim,
    Device,
    Relative,
}
pub struct std_path_WinPrefix {
    pub kind: WinKind,
    pub drive: u8,
    pub prefix_end: usize,
    pub root_end: usize,
}
pub fn std_path_win_kind_seps_literal(k: WinKind) -> bool {
    matches!(
        k,
        WinKind::VerbatimDrive | WinKind::VerbatimUnc | WinKind::Verbatim
    )
}
pub fn std_path_parse_win_prefix(p: String) -> std_path_WinPrefix {
    use WinKind::*;
    let b = p.as_bytes();
    let verb = p.starts_with(r"\\?\");
    let sep = |c: u8| c == 92 || (!verb && c == 47);
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let off = if verb { 4 } else { 0 };
    let mut drive = 0;
    let (kind, prefix_end) = if at(off).is_ascii_alphabetic() && at(off + 1) == 58 {
        drive = at(off).to_ascii_uppercase();
        (
            if verb {
                VerbatimDrive
            } else if sep(at(2)) {
                DriveAbs
            } else {
                DriveRel
            },
            off + 2,
        )
    } else if sep(at(0)) && sep(at(1)) {
        let (k, mut i) = if verb && p[4..].starts_with(r"UNC\") {
            (VerbatimUnc, 8)
        } else if verb {
            (Verbatim, 4)
        } else if at(2) == 46 && sep(at(3)) {
            (Device, 4)
        } else {
            (Unc, 2)
        };
        while i < b.len() && !sep(b[i]) {
            i += 1
        }
        if matches!(k, Unc | VerbatimUnc) && i < b.len() {
            i += 1;
            while i < b.len() && !sep(b[i]) {
                i += 1
            }
        }
        (k, i)
    } else if sep(at(0)) {
        (Rooted, 0)
    } else {
        (Relative, 0)
    };
    std_path_WinPrefix {
        kind,
        drive,
        prefix_end,
        root_end: prefix_end + usize::from(sep(at(prefix_end))),
    }
}
pub fn std_sys_win_stat(p: String, s: &mut std_sys_Stat) -> Result<(), Errno> {
    *s = metadata(std::fs::metadata(p)?);
    Ok(())
}
impl std_ReadMap {
    pub fn len(&self) -> usize {
        std_ReadMap_len(self)
    }
}
