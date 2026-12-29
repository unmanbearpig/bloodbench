#![forbid(unsafe_code)]
mod cache;
mod input;
use bloodbench::{Mode, Options, Output, Search};
use std::{
    env,
    ffi::OsString,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

const HELP: &str = "bgrep [OPTIONS] PATTERN [PATH ...]
    -e, --regexp PATTERN     Repeat for alternatives
    -f, --file FILE          Read patterns from a file
    -F -i -s -S -w -x -v     Fixed, ignore case, case sensitive, smart case, word, whole, invert
    -P --engine ENGINE       PCRE2 or select default, auto, pcre2
    -U --multiline-dotall    Multiline mode and optional dot matching newline
    -c --count-matches       Count matching lines or individual matches
    -l --files-without-match List paths with or without a match
    -o -r TEXT               Print only matches or replace using $1, $name, $$
    -n -N -H -I -b --column  Line, filename, byte offset and column controls
    -A N -B N -C N -m N      After, before, context, maximum matches
    -g GLOB -G GLOB --iglob  Include, exclude, or match ignoring case
    -t TYPE -T TYPE          Select or exclude file types
    --files --type-list      List files or file types
    --hidden -L -d N -u      Hidden files, symlinks, depth, less restrictive ignores
    --sort KEY --sortr KEY   path, modified, created, accessed, none
    -j N                     Worker count, 0 for automatic
    -z -E ENCODING -a        Decompress, transcode, treat binary as text
    --crlf --null-data -0    CRLF, NUL records or NUL filenames
    --json --stats -q        NDJSON, statistics or quiet mode
    -h --help -V --version   Help or version";

fn args() -> Vec<OsString> {
    let mut args: Vec<_> = env::args_os().skip(1).collect();
    if !args.iter().any(|a| a == "--no-config") {
        for name in ["BGREP_CONFIG_PATH", "RIPGREP_CONFIG_PATH"] {
            if let Some(p) = env::var_os(name).filter(|p| !p.is_empty()) {
                match std::fs::read_to_string(p) {
                    Ok(t) => {
                        args.splice(
                            ..0,
                            t.trim_start_matches('\u{feff}')
                                .lines()
                                .map(str::trim)
                                .filter(|s| !s.is_empty() && !s.starts_with('#'))
                                .map(OsString::from),
                        );
                    }
                    Err(e) => eprintln!("bgrep: {name}: {e}"),
                }
                break;
            }
        }
    }
    args
}
fn stdin_input() -> bool {
    #[cfg(target_os = "linux")]
    if let Ok(meta) = std::fs::metadata("/proc/self/fd/0") {
        use std::os::unix::fs::FileTypeExt;
        let kind = meta.file_type();
        return kind.is_file() || kind.is_socket() || kind.is_fifo();
    }
    !io::stdin().is_terminal()
}
struct Job {
    path: PathBuf,
    explicit: bool,
}
fn jobs(o: &Options) -> Result<(Vec<Job>, bool), String> {
    if !o.walk.types.is_empty() || !o.walk.definitions.is_empty() {
        o.walk.filter()?;
    }
    let implicit = o.paths.is_empty();
    let roots = if implicit {
        vec![PathBuf::from(if o.mode != Mode::Files && stdin_input() {
            "-"
        } else {
            "."
        })]
    } else {
        o.paths.clone()
    };
    let mut jobs = vec![];
    let mut failed = false;
    for root in roots {
        if root.is_dir() {
            for path in o.walk.walk(&root)? {
                match path {
                    Ok(p) => jobs.push(Job {
                        path: if implicit {
                            p.strip_prefix(".").unwrap_or(&p).to_owned()
                        } else {
                            p
                        },
                        explicit: false,
                    }),
                    Err(e) => {
                        if !o.no_messages {
                            eprintln!("bgrep: {e}")
                        }
                        failed = true
                    }
                }
            }
        } else {
            jobs.push(Job {
                path: root,
                explicit: true,
            })
        }
    }
    match o.sort.as_str() {
        "" | "none" => (),
        "path" => jobs.sort_by(|a, b| a.path.cmp(&b.path)),
        _ => jobs.sort_by_cached_key(|j| {
            std::fs::metadata(&j.path)
                .and_then(|m| match o.sort.as_str() {
                    "accessed" => m.accessed(),
                    "created" => m.created(),
                    _ => m.modified(),
                })
                .ok()
        }),
    }
    if o.reverse {
        jobs.reverse()
    }
    Ok((jobs, failed))
}
fn execute(o: Options) -> Result<u8, String> {
    let start = Instant::now();
    match o.mode {
        Mode::Help => {
            println!("{HELP}");
            return Ok(0);
        }
        Mode::Version => {
            println!(
                "bgrep {} (Rust, {})",
                env!("CARGO_PKG_VERSION"),
                if cfg!(feature = "unsafe") {
                    "unsafe enabled"
                } else {
                    "safe"
                }
            );
            return Ok(0);
        }
        Mode::Types => {
            for (k, v) in o.walk.definitions()? {
                println!("{k}: {}", v.join(", "))
            }
            return Ok(0);
        }
        _ => (),
    }
    let search = Search::new(o)?;
    let o = &search.options;
    let (jobs, mut failed) = jobs(o)?;
    let index = cache::Index::open(o);
    let filenames = jobs.len() > 1 || jobs.first().is_some_and(|j| !j.explicit);
    let threads = if o.threads == 0 {
        std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(12)
    } else {
        o.threads.min(128)
    };
    let workers = if !o.sort.is_empty() && o.sort != "none"
        || o.quiet
        || jobs.iter().any(|j| j.path == Path::new("-"))
    {
        1
    } else {
        threads.min(jobs.len()).max(1)
    };
    let mut stdout = io::BufWriter::with_capacity(65536, io::stdout().lock());
    let (mut matched, mut lines, mut hits, mut bytes, mut files, mut printed) = (0, 0, 0, 0, 0, 0);
    let mut consume = |res: Result<Output, String>| -> Result<bool, String> {
        match res {
            Err(e) => {
                failed = true;
                if !o.no_messages {
                    eprintln!("bgrep: {e}")
                }
            }
            Ok(out) => {
                matched += usize::from(out.matched);
                files += 1;
                lines += out.lines;
                hits += out.matches;
                bytes += out.searched;
                if !out.bytes.is_empty() {
                    if printed > 0 && o.heading && o.mode == Mode::Lines {
                        stdout.write_all(b"\n").map_err(|e| e.to_string())?
                    }
                    stdout.write_all(&out.bytes).map_err(|e| e.to_string())?;
                    printed += out.bytes.len();
                    if o.line_buffered {
                        stdout.flush().map_err(|e| e.to_string())?
                    }
                }
            }
        }
        Ok(o.quiet && matched > 0)
    };
    if workers == 1 {
        for j in &jobs {
            if consume(input::process(&search, j, filenames, &index))? {
                break;
            }
        }
    } else {
        let next = AtomicUsize::new(0);
        std::thread::scope(|scope| -> Result<(), String> {
            let (tx, rx) = crossbeam_channel::bounded(workers);
            for _ in 0..workers {
                let tx = tx.clone();
                let next = &next;
                let jobs = &jobs;
                let s = &search;
                let index = &index;
                scope.spawn(move || {
                    while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if tx.send(input::process(s, job, filenames, index)).is_err() {
                            break;
                        }
                    }
                });
            }
            drop(tx);
            for res in rx {
                consume(res)?;
            }
            Ok(())
        })?;
    }
    let _ = index.save();
    if o.mode == Mode::Json && !o.quiet {
        let elapsed = start.elapsed();
        writeln!(stdout,"{}",serde_json::json!({"type":"summary","data":{"elapsed_total":{"secs":elapsed.as_secs(),"nanos":elapsed.subsec_nanos(),"human":format!("{elapsed:?}")},"stats":{"searches":files,"searches_with_match":matched,"matches":hits,"matched_lines":lines,"bytes_searched":bytes,"bytes_printed":printed}}})).map_err(|e|e.to_string())?;
    } else if o.stats && !o.quiet {
        writeln!(stdout,"\n{hits} matches\n{lines} matched lines\n{matched} files contained matches\n{files} files searched\n{printed} bytes printed\n{bytes} bytes searched").map_err(|e|e.to_string())?;
    }
    stdout.flush().map_err(|e| e.to_string())?;
    Ok(if o.quiet && matched > 0 {
        0
    } else if failed {
        2
    } else {
        u8::from(matched == 0)
    })
}
fn main() -> ExitCode {
    match Options::parse_os(args()).and_then(execute) {
        Ok(code) => code.into(),
        Err(e) => {
            eprintln!("bgrep: {e}");
            ExitCode::from(2)
        }
    }
}
