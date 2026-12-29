use std::process::{Child, Command, Stdio};
#[derive(Clone)]
pub enum std_sys_Stream {
    Null,
    File { path: String },
    Pipe,
}
#[derive(Clone)]
pub struct std_sys_Command {
    pub program: String,
    pub args: Vec<String>,
    pub stdout: std_sys_Stream,
    pub stderr: std_sys_Stream,
    pub cwd: Option<String>,
}
pub enum std_sys_Exit {
    Code { code: u8 },
    Signal,
}
pub struct std_sys_BytesOutput {
    pub stdout: Bytes,
    pub status: std_sys_Exit,
    pub truncated: bool,
}
pub type std_sys_Output = std_sys_BytesOutput;
pub fn std_sys_command(p: &str) -> std_sys_Command {
    std_sys_Command {
        program: p.into(),
        args: vec![],
        stdout: std_sys_Stream::Pipe,
        stderr: std_sys_Stream::Null,
        cwd: None,
    }
}
pub fn std_sys_arg(c: &mut std_sys_Command, s: &str) {
    c.args.push(s.into())
}
pub fn std_sys_in_dir(c: &mut std_sys_Command, s: String) {
    c.cwd = Some(s)
}
pub fn std_sys_run_bytes(c: std_sys_Command, max: usize) -> Result<std_sys_Output, IoError> {
    let cv = |e: std::io::Error| std_sys_io_of(e.raw_os_error().unwrap_or(5), &c.program);
    let stream = |s| match s {
        std_sys_Stream::File { path } => File::create(path).map(Stdio::from).map_err(cv),
        std_sys_Stream::Null => Ok(Stdio::null()),
        std_sys_Stream::Pipe => Ok(Stdio::piped()),
    };
    let mut cmd = Command::new(&c.program);
    cmd.args(c.args)
        .stdout(stream(c.stdout)?)
        .stderr(stream(c.stderr)?);
    if let Some(d) = c.cwd {
        cmd.current_dir(d);
    }
    let mut child = cmd.spawn().map_err(cv)?;
    let mut stdout = vec![];
    let mut truncated = false;
    if let Some(r) = child.stdout.take() {
        r.take(if max == 0 {
            u64::MAX
        } else {
            max.saturating_add(1) as u64
        })
        .read_to_end(&mut stdout)
        .map_err(cv)?;
        if max > 0 && stdout.len() > max {
            truncated = true;
            stdout.truncate(max);
            let _ = child.kill();
        }
    }
    let status = child
        .wait()
        .map_err(cv)?
        .code()
        .map_or(std_sys_Exit::Signal, |c| std_sys_Exit::Code {
            code: c as u8,
        });
    Ok(std_sys_Output {
        stdout,
        status,
        truncated,
    })
}
pub fn std_sys_Process_run_status(mut c: std_sys_Command) -> Result<std_sys_Output, IoError> {
    if matches!(c.stdout, std_sys_Stream::Pipe) {
        c.stdout = std_sys_Stream::Null
    }
    std_sys_run_bytes(c, 0)
}
pub fn std_os_Libc_fcntl(n: i32, _: i32, min: i32) -> Result<i32, Errno> {
    let f = if n == 1 {
        std_os_Fd(Arc::new(rustix::io::dup(std::io::stdout())?.into()))
    } else {
        raw_file(n)?
    };
    let dup = std_os_Fd(Arc::new(f.0.try_clone()?));
    if min == 1 {
        rustix::stdio::dup2_stdout(&*dup.0)?;
        return Ok(1);
    }
    if min == 0 {
        let mut table = FDS.lock().unwrap();
        if !table.contains_key(&0) {
            table.insert(0, dup);
            return Ok(0);
        }
    }
    Ok(std_os_into_raw(dup))
}
pub struct std_sys_PipePair {
    pub read: i32,
    pub write: i32,
}
pub fn std_sys_ProcSys_pipe2(p: &mut std_sys_PipePair, _: i32) -> Result<i32, Errno> {
    let (r, w) = rustix::pipe::pipe_with(rustix::pipe::PipeFlags::CLOEXEC)?;
    p.read = std_os_into_raw(std_os_Fd(Arc::new(r.into())));
    p.write = std_os_into_raw(std_os_Fd(Arc::new(w.into())));
    Ok(0)
}
pub fn std_sys_ProcSys_pipe(p: &mut std_sys_PipePair) -> Result<i32, Errno> {
    std_sys_ProcSys_pipe2(p, 0)
}
pub fn std_sys_close_on_exec(n: i32) -> Result<(), Errno> {
    Ok(rustix::io::fcntl_setfd(
        &*raw_file(n)?.0,
        rustix::io::FdFlags::CLOEXEC,
    )?)
}
#[derive(Clone)]
pub struct std_sys_SpawnActions {
    pub words: [i32; 12],
}
#[derive(Clone)]
pub struct std_sys_SpawnAttrs {
    pub words: [i32; 48],
}
pub struct std_sys_SpawnPid {
    pub value: i32,
}
pub type std_sys_SpawnStatus = std_sys_SpawnPid;
pub fn std_sys_ProcSys_actions_init(a: &mut std_sys_SpawnActions) -> i32 {
    a.words.fill(-1);
    0
}
pub fn std_sys_ProcSys_actions_dup(a: &mut std_sys_SpawnActions, n: i32, to: i32) -> i32 {
    a.words[to as usize] = n;
    0
}
pub fn std_sys_ProcSys_actions_open(
    a: &mut std_sys_SpawnActions,
    to: i32,
    p: String,
    _: i32,
    _: i32,
) -> i32 {
    if p != "/dev/null" {
        return sys::EINVAL;
    }
    a.words[to as usize] = -2;
    0
}
pub fn std_sys_ProcSys_actions_destroy(a: &mut std_sys_SpawnActions) -> i32 {
    a.words.fill(0);
    0
}
pub fn std_sys_ProcSys_attrs_init(a: &mut std_sys_SpawnAttrs) -> i32 {
    a.words.fill(0);
    0
}
pub fn std_sys_ProcSys_attrs_flags(a: &mut std_sys_SpawnAttrs, n: i16) -> i32 {
    a.words[0] = n as i32;
    0
}
pub use self::std_sys_ProcSys_attrs_init as std_sys_ProcSys_attrs_destroy;
pub fn std_sys_inherited_env() -> Vec<String> {
    std::env::vars_os()
        .filter_map(|(k, v)| Some(format!("{}={}", k.to_str()?, v.to_str()?)))
        .collect()
}
static CHILDREN: LazyLock<Mutex<HashMap<i32, Child>>> = LazyLock::new(Default::default);
pub fn std_sys_ProcSys_spawn_attrs(
    pid: &mut std_sys_SpawnPid,
    p: String,
    acts: Option<std_sys_SpawnActions>,
    _: Option<std_sys_SpawnAttrs>,
    argv: Vec<String>,
    env: Vec<String>,
) -> Result<i32, Errno> {
    let a = acts.unwrap();
    let io = |i: usize| -> Result<Stdio, Errno> {
        Ok(match a.words[i] {
            -2 => Stdio::null(),
            -1 => Stdio::inherit(),
            n => Stdio::from(raw_file(n)?.0.try_clone()?),
        })
    };
    let child = Command::new(p)
        .args(&argv[1..])
        .envs(env.iter().filter_map(|s| s.split_once('=')))
        .stdin(io(0)?)
        .stdout(io(1)?)
        .stderr(io(2)?)
        .spawn()?;
    pid.value = child.id() as i32;
    CHILDREN.lock().unwrap().insert(pid.value, child);
    Ok(0)
}
pub fn std_sys_ProcSys_kill(pid: i32, sig: i32) -> i32 {
    let mut map = CHILDREN.lock().unwrap();
    let Some(c) = map.get_mut(&pid) else {
        return -1;
    };
    if sig == 0 || c.kill().is_ok() { 0 } else { -1 }
}
pub fn std_sys_ProcSys_wait(
    pid: i32,
    status: &mut std_sys_SpawnStatus,
    _: i32,
) -> Result<i32, Errno> {
    let mut child = CHILDREN
        .lock()
        .unwrap()
        .remove(&pid)
        .ok_or(Errno { code: 10 })?;
    status.value = child.wait()?.code().unwrap_or(-1);
    Ok(pid)
}
pub fn std_sys_wait_exit(n: i32) -> std_sys_Exit {
    if n < 0 {
        std_sys_Exit::Signal
    } else {
        std_sys_Exit::Code { code: n as u8 }
    }
}
