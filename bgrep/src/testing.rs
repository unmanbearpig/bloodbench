#[global_allocator]
static HEAP: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;
pub fn std_perf_heap_bytes() -> usize {
    HEAP.stats().bytes_allocated
}
pub fn std_perf_thread_id() -> usize {
    rustix::process::getpid().as_raw_nonzero().get() as usize
}
pub type BudgetMode = rx_BudgetMode;
pub type std_sync_Shared<T> = T;
pub fn std_sync_Shared_with_mutex<T, R>(m: std_sync_Mutex<T>, f: impl FnOnce(&mut T) -> R) -> R {
    m.with(f)
}
pub fn std_sys_io(kind: std_sys_IoKind, p: &str) -> IoError {
    IoError {
        kind,
        path: p.into(),
    }
}
pub fn std_sys_close_quiet(_: std_os_Fd) {}
pub fn std_sys_Fs_write_all(f: std_os_Fd, d: &[u8]) -> Result<(), IoError> {
    (&*f.0).write_all(d).map_err(io_error)
}
fn io_error(e: std::io::Error) -> IoError {
    std_sys_io_of(e.raw_os_error().unwrap_or(5), "")
}
pub fn std_os_remove_all(p: String) -> Result<(), Errno> {
    if std::path::Path::new(&p).exists() {
        std::fs::remove_dir_all(p)?
    }
    Ok(())
}
pub fn std_os_windows() -> bool {
    cfg!(windows)
}
pub fn std_os_write_all(f: std_os_Fd, d: &[u8]) -> Result<(), Errno> {
    Ok((&*f.0).write_all(d)?)
}
pub fn std_os_unlink_quiet(p: String) {
    let _ = std::fs::remove_file(p);
}
pub fn std_os_fchmod(n: i32, mode: u32) -> Result<(), Errno> {
    use std::os::unix::fs::PermissionsExt;
    Ok(std::fs::set_permissions(
        format!("/proc/self/fd/{n}"),
        std::fs::Permissions::from_mode(mode),
    )?)
}
pub fn std_os_current_euid() -> Option<u32> {
    Some(rustix::process::geteuid().as_raw())
}
pub fn std_os_Libc_open(p: String, m: i32, f: u32) -> Result<i32, Errno> {
    Ok(std_os_into_raw(std_os_open(p, m, f)?))
}
pub fn std_os_lstat(p: String) -> Result<std_sys_CStat, Errno> {
    Ok(metadata(std::fs::symlink_metadata(p)?))
}
pub fn std_os_DirFd_open_dir_bytes(p: impl AsRef<[u8]>) -> Result<std_os_DirFd, Errno> {
    std_os_DirFd_open_path_bytes(p.as_ref(), true)
}
pub fn std_os_DirFd_open_dir_nofollow(p: String) -> Result<std_os_DirFd, Errno> {
    std_os_DirFd_open_path_bytes(p.as_bytes(), false)
}
pub fn std_path_join_in(_: std_path_PathFlavor, a: String, b: String) -> String {
    std_path_join(&a, &b)
}
pub fn std_sys_Fs_read_link(p: String) -> Result<String, IoError> {
    if p == "@counts"
        && let Some(v) = spy_counts()
    {
        return Ok(spy_fmt(&std_sync_Mutex_new(v)));
    }
    Ok(std::fs::read_link(p)
        .map_err(io_error)?
        .to_string_lossy()
        .into_owned())
}
pub fn std_sys_Fs_read(p: String) -> Result<Bytes, IoError> {
    std::fs::read(p).map_err(io_error)
}
pub fn std_sys_Fs_write_atomic_os(p: std_path_OsPath, d: &[u8]) -> Result<(), IoError> {
    std::fs::write(std::ffi::OsStr::from_bytes(&p.0), d).map_err(io_error)
}
pub fn std_sys_Fs_create_dir_mode_os(p: std_path_OsPath, mode: u32) -> Result<(), IoError> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .mode(mode)
        .create(std::ffi::OsStr::from_bytes(&p.0))
        .map_err(io_error)
}
pub fn std_sys_run_batch<const N: usize>(
    c: [std_sys_Command; N],
    _: usize,
) -> Result<Vec<std_sys_Output>, IoError> {
    c.into_iter().map(std_sys_Process_run_status).collect()
}
pub fn std_test_make_dir_link(l: String, t: String) -> Result<(), IoError> {
    std::os::unix::fs::symlink(t, l).map_err(io_error)
}
pub fn std_test_try_make_file_link(l: String, t: String) -> Result<bool, IoError> {
    std_test_make_dir_link(l, t).map(|_| true)
}
pub fn std_sys_enable_vt_out() -> bool {
    std_sys_enable_vt_if_console(1)
}
pub fn std_hash_crc32(d: &[u8]) -> u32 {
    crc32fast::hash(d)
}
pub fn std_sys_Clock_sleep(d: std::time::Duration) {
    std::thread::sleep(d)
}
pub fn std_time_nanos(n: usize) -> std::time::Duration {
    std::time::Duration::from_nanos(n as u64)
}
pub fn std_text_push_u64(s: &mut String, n: usize) {
    s.push_str(&n.to_string())
}
pub fn std_text_count(s: &str, x: String) -> usize {
    s.matches(&x).count()
}
pub fn std_text_contains(s: &str, x: String) -> bool {
    s.contains(&x)
}
pub fn std_text_starts_with(s: &str, x: String) -> bool {
    s.starts_with(&x)
}
pub fn std_text_find(s: &str, x: String) -> Result<usize, NotFound> {
    s.find(&x).ok_or(NotFound {})
}
pub fn std_bytes_count_byte(s: &[u8], b: u8) -> usize {
    memchr::memchr_iter(b, s).count()
}
pub fn std_json_push_str(b: &mut Bytes, s: String) {
    std_json_push_str_bytes(b, s.as_bytes())
}
pub type std_json_Value = serde_json::Value;
pub type std_json_Bad = serde_json::Error;
pub fn std_json_decode(s: impl AsRef<str>) -> Result<std_json_Value, std_json_Bad> {
    serde_json::from_str(s.as_ref())
}
pub fn cli_testing_raw_arg(p: String, d: impl AsRef<[u8]>) -> Bytes {
    let mut v = p.into_bytes();
    v.extend_from_slice(d.as_ref());
    v
}
pub fn cli_testing_bad_utf8_prefixed(p: String, index: usize, at: usize, byte: u8) -> String {
    format!("{}: {}", p, cli_Utf8Error { index, at, byte }.message())
}
pub fn cli_testing_assert_bad_utf8_named(s: String, i: usize) {
    assert!(s.contains(&format!("argument {i} is not valid UTF-8")))
}
pub fn cli_internal_kebab_name(s: String) -> String {
    s.replace('_', "-")
}
pub fn cli_help(_: cli_Spec) -> String {
    FLAGS
        .iter()
        .filter(|x| x.0 != "positionals")
        .map(|x| format!("--{}\n", x.1))
        .collect()
}
#[derive(Clone)]
pub struct std_fs_ops_TempFile(String);
pub fn std_fs_ops_TempFile_create(p: String) -> Result<std_fs_ops_TempFile, IoError> {
    let (_, path) = tempfile::Builder::new()
        .prefix(&p)
        .tempfile()
        .map_err(io_error)?
        .keep()
        .map_err(|e| io_error(e.error))?;
    Ok(std_fs_ops_TempFile(path.to_string_lossy().into_owned()))
}
impl std_fs_ops_TempFile {
    pub fn path(&self) -> String {
        self.0.clone()
    }
    pub fn write_all(&self, b: &[u8]) -> Result<(), IoError> {
        std::fs::write(&self.0, b).map_err(io_error)
    }
}
pub fn std_fs_ops_TempFile_remove(t: std_fs_ops_TempFile) {
    std_os_unlink_quiet(t.0)
}
pub fn std_fs_ops_TempFile_close(_: std_fs_ops_TempFile) -> Result<(), IoError> {
    Ok(())
}
use std::cell::{Cell, RefCell};
thread_local! {static TEST_TTY:Cell<Option<bool>>=const{Cell::new(None)};static STDIO:Cell<i32>=const{Cell::new(0)};static STDERR:RefCell<String>=const{RefCell::new(String::new())};}
fn test_write() -> Option<Result<(), Errno>> {
    match STDIO.get() {
        0 => None,
        -1 => Some(Ok(())),
        code => Some(Err(Errno { code })),
    }
}
fn test_stderr(s: &impl std::fmt::Display) -> bool {
    if STDIO.get() == 0 {
        return false;
    }
    STDERR.with_borrow_mut(|x| x.push_str(&format!("{s}\n")));
    true
}
pub fn std_sys_Stdio_Capture_clear_stderr() {
    STDERR.with_borrow_mut(String::clear)
}
pub fn std_sys_Stdio_Capture_stderr_text() -> Result<String, IoError> {
    Ok(STDERR.with_borrow(Clone::clone))
}
pub fn layer(name: &str) -> impl Drop {
    let prev = (
        TEST_TTY.get(),
        STDIO.get(),
        STDERR.take(),
        DETERMINISTIC.get(),
    );
    let mut env = None;
    let mut root = None;
    for n in name.split(',') {
        match n {
            "std.tasks.Tasks.Deterministic" => DETERMINISTIC.set(true),
            "EmptyEnv" | "W15Env" | "std.sys.Env.Test" => env = Some(HashMap::new()),
            "XtermEnv" => env = Some(bgrep_env_map_xtermenv()),
            "EnvCliColorForce" => env = Some(bgrep_env_map_envclicolorforce()),
            "EnvCliColorZero" => env = Some(bgrep_env_map_envclicolorzero()),
            "EnvTermDumb" => env = Some(bgrep_env_map_envtermdumb()),
            "EnvTermDumbForced" => env = Some(bgrep_env_map_envtermdumbforced()),
            "EnvNoColor" => env = Some(bgrep_env_map_envnocolor()),
            "EnvNoColorEmpty" => env = Some(bgrep_env_map_envnocolorempty()),
            "JFHome" => env = Some(bgrep_env_map_jfhome()),
            "UserProfileOnlyEnv" => env = Some(bgrep_env_map_userprofileonlyenv()),
            "WalkSpyFs" => root = Some(build_spy_memfs()),
            "FakePipe" => TEST_TTY.set(Some(false)),
            "FakeTty" => TEST_TTY.set(Some(true)),
            "std.sys.Stdio.BrokenPipe" => STDIO.set(32),
            "std.sys.Stdio.Full" => STDIO.set(28),
            "std.sys.Stdio.Null" | "std.sys.Stdio.Capture" => STDIO.set(-1),
            _ => (),
        }
    }
    let guard = test_environment(env, root);
    scopeguard::guard((prev, guard), |((t, i, s, det), _)| {
        DETERMINISTIC.set(det);
        TEST_TTY.set(t);
        STDIO.set(i);
        STDERR.replace(s);
    })
}
thread_local! {static DETERMINISTIC:Cell<bool>=const{Cell::new(false)};}
pub fn std_tasks_run_workers<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if DETERMINISTIC.get() {
        (0..n).map(f).collect()
    } else {
        direct_walk::support::std_tasks_run_workers(n, f)
    }
}
