use super::*;
pub use std::mem::swap as std_mem_swap;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    os::unix::{ffi::OsStrExt, fs::FileExt, io::AsRawFd},
    sync::{Arc, LazyLock, Mutex},
};
pub type std_Ordering = Ordering;
pub type std_os_BorrowedFd = std_os_Fd;
pub type BulkMeta = walk_BulkMeta;
pub type Dialect = rx_Dialect;
macro_rules! union {($($t:ident),*)=>{
#[derive(Debug,Clone,PartialEq)] pub enum Many{$($t($t)),*}
$(impl From<$t> for Many{fn from(x:$t)->Self{Self::$t(x)}})*
}}
union!(
    Fault,
    Errno,
    IoError,
    Malformed,
    NotFound,
    rx_Refused,
    DecompressError
);
macro_rules! errors {($($t:ty),*)=>{$(impl std::fmt::Display for $t{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{:?}",self)}}impl std::error::Error for $t{})*}}
errors!(Many, Fault, DecompressError);
#[cfg(not(test))]
pub fn layer(_: &str) -> std::marker::PhantomData<()> {
    std::marker::PhantomData
}
pub fn std_sys_Stdio_eprintln(s: impl std::fmt::Display) {
    #[cfg(test)]
    if test_stderr(&s) {
        return;
    }
    eprintln!("{s}")
}
pub fn std_sys_Stdio_is_tty(fd: i32) -> bool {
    #[cfg(test)]
    if let Some(t) = TEST_TTY.get() {
        return t;
    }
    use std::io::IsTerminal;
    match fd {
        0 => std::io::stdin().is_terminal(),
        1 => std::io::stdout().is_terminal(),
        _ => std::io::stderr().is_terminal(),
    }
}
pub fn std_sys_enable_vt_if_console(fd: i32) -> bool {
    !cfg!(windows) || std_sys_Stdio_is_tty(fd)
}
pub fn std_os_args_bytes() -> Vec<Bytes> {
    std::env::args_os()
        .skip(1)
        .map(|s| s.into_encoded_bytes())
        .collect()
}
pub fn std_sys_cwd() -> Result<String, Errno> {
    Ok(std::env::current_dir()?.to_string_lossy().into_owned())
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum std_sys_ColorMode {
    Auto,
    Never,
    Always,
}
pub fn std_sys_ColorMode_parse(s: String) -> Result<std_sys_ColorMode, Malformed> {
    use std_sys_ColorMode::*;
    Ok(match s.as_str() {
        "auto" => Auto,
        "never" => Never,
        "always" | "ansi" => Always,
        _ => return Err(Malformed { at: 0 }),
    })
}
#[derive(Clone)]
pub struct std_sys_SigpipeGuard;
pub fn std_sys_ignore_sigpipe_scoped() -> Result<std_sys_SigpipeGuard, Errno> {
    Ok(std_sys_SigpipeGuard)
}
impl std_sys_SigpipeGuard {
    pub fn restore(self) {}
    pub fn reraise(self) {
        std::process::exit(141)
    }
}
pub mod std_io {
    pub const STDOUT_BUFFER_BYTES: usize = 65536;
}
pub fn std_time_wall_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as i64
}
pub fn std_hash_xxh64(d: &[u8], seed: usize) -> usize {
    twox_hash::XxHash64::oneshot(seed as u64, d) as usize
}
pub fn std_text_from_utf8_slice(s: &[u8]) -> Result<String, Malformed> {
    utf8(s)
}
pub fn std_text_upper_char(c: &BChar) -> BChar {
    BChar {
        value: char::from_u32(c.value)
            .unwrap()
            .to_uppercase()
            .next()
            .unwrap() as u32,
    }
}
pub fn std_text_fold_char(c: &BChar) -> u32 {
    static FOLDS: LazyLock<Vec<rx_Fold>> = LazyLock::new(rx_simple_folds);
    FOLDS
        .binary_search_by_key(&(c.value as usize), |f| f.plain)
        .map_or(c.value, |i| FOLDS[i].folded as u32)
}
pub fn std_text_ascii_upper(c: &u8) -> u8 {
    c.to_ascii_uppercase()
}
pub fn std_bytes_starts_with(s: &[u8], p: &[u8]) -> bool {
    s.starts_with(p)
}
pub fn std_bytes_eq_ignore_ascii_case(s: impl AsRef<[u8]>, a: usize, b: usize, p: String) -> bool {
    s.as_ref()[a..b].eq_ignore_ascii_case(p.as_bytes())
}
pub struct Scalar {
    pub c: u32,
    pub width: usize,
}
impl Scalar {
    pub fn len(&self) -> usize {
        self.width
    }
}
pub fn std_bytes_decode_utf8_at(s: &[u8], at: usize) -> Option<Scalar> {
    let width = std_text_scalar_len(*s.get(at)?);
    Some(Scalar {
        c: std::str::from_utf8(s.get(at..at + width)?)
            .ok()?
            .chars()
            .next()? as u32,
        width,
    })
}
pub fn std_json_push_str_bytes(v: &mut Bytes, s: &[u8]) {
    serde_json::to_writer(v, std::str::from_utf8(s).unwrap()).unwrap()
}
pub fn std_json_find_escape(s: &[u8], i: usize) -> usize {
    s[i..]
        .iter()
        .position(|&c| c < 32 || c == 34 || c == 92)
        .map_or(s.len(), |p| i + p)
}
pub fn std_json_push_escape_byte(v: &mut Bytes, c: u8) {
    let s = serde_json::to_vec(&(c as char)).unwrap();
    v.extend_from_slice(&s[1..s.len() - 1])
}
pub enum std_enc_Base64 {
    Standard,
}
pub fn std_enc_push_base64(v: &mut String, s: &[u8], n: usize, _: std_enc_Base64) {
    use base64::Engine;
    v.push_str(&base64::engine::general_purpose::STANDARD.encode(&s[..n]))
}
#[inline(always)]
pub fn std_simd_u8x32_alignr(a: Lane<32>, b: Lane<32>, n: u32) -> Lane<32> {
    let mut both = [0; 64];
    both[..32].copy_from_slice(&a.0);
    both[32..].copy_from_slice(&b.0);
    Lane::load(&both, n as usize)
}
#[inline(always)]
pub fn std_simd_u8x32_select(a: Lane<32>, b: Lane<32>, c: Lane<32>) -> Lane<32> {
    (a & b) | (!a & c)
}
#[inline(always)]
pub fn std_simd_u8x32_to_array(a: Lane<32>) -> [u8; 32] {
    a.0
}
#[inline(always)]
pub fn std_simd_u8x32_sat_sub(a: Lane<32>, b: Lane<32>) -> Lane<32> {
    a.sat_sub(b)
}
#[derive(Debug, Clone, Default)]
pub struct std_tasks_CancelToken(Arc<std::sync::atomic::AtomicBool>);
pub fn std_tasks_scope_token() -> std_tasks_CancelToken {
    Default::default()
}
impl std_tasks_CancelToken {
    pub fn is_cancelled(&self) -> bool {
        self.0.load(std_sync_Ordering::Acquire)
    }
    pub fn cancel(&self) {
        self.0.store(true, std_sync_Ordering::Release)
    }
}
pub fn std_tasks_parallel_for(n: usize, f: impl Fn(usize) + Sync) {
    std_tasks_run_workers(n, f);
}
include!("os.rs");
include!("flags.rs");
include!("process.rs");
include!("compression.rs");
impl std_path_OsPath {
    pub fn is_dash(&self) -> bool {
        self.0 == b"-"
    }
}
pub trait ValidUtf8 {
    fn is_valid_utf8(&self) -> bool;
}
impl ValidUtf8 for [u8] {
    fn is_valid_utf8(&self) -> bool {
        std::str::from_utf8(self).is_ok()
    }
}
#[cfg(test)]
include!("testing.rs");
