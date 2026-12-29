use blood_regex::Options as Regex;
use blood_walk::Options as Walk;
use std::{ffi::OsString, path::PathBuf};

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    #[default]
    Lines,
    Count,
    Matches,
    With,
    Without,
    Files,
    Json,
    Types,
    Help,
    Version,
}
#[derive(Default)]
pub struct Options {
    pub walk: Walk,
    pub regex: Regex,
    pub mode: Mode,
    pub patterns: Vec<String>,
    pub paths: Vec<PathBuf>,
    pub filename: Option<bool>,
    pub number: Option<bool>,
    pub column: bool,
    pub offset: bool,
    pub null: bool,
    pub null_data: bool,
    pub quiet: bool,
    pub invert: bool,
    pub only: bool,
    pub zero: bool,
    pub heading: bool,
    pub trim: bool,
    pub vimgrep: bool,
    pub before: usize,
    pub after: usize,
    pub limit: Option<usize>,
    pub width: usize,
    pub passthru: bool,
    pub replacement: Option<String>,
    pub separator: Option<String>,
    pub no_separator: bool,
    pub preview: bool,
    pub field: Option<String>,
    pub path_sep: Option<u8>,
    pub stats: bool,
    pub no_messages: bool,
    pub text: bool,
    pub binary: bool,
    pub zip: bool,
    pub encoding: Option<String>,
    pub threads: usize,
    pub sort: String,
    pub reverse: bool,
    pub color: Option<bool>,
    pub line_buffered: bool,
    pub mmap: Option<bool>,
    pub cache: bool,
}
fn size(s: &str) -> Result<u64, String> {
    let n = s.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let shift = match s[n.len()..].to_ascii_lowercase().as_str() {
        "" => 0,
        "k" => 10,
        "m" => 20,
        "g" => 30,
        _ => return Err(format!("invalid size: {s}")),
    };
    n.parse::<u64>()
        .ok()
        .and_then(|v| v.checked_mul(1 << shift))
        .ok_or_else(|| format!("invalid size: {s}"))
}
fn separator(s: &str) -> Result<String, String> {
    let mut it = s.chars();
    let mut out = String::new();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match it.next() {
            Some('t') => '\t',
            Some('n') => '\n',
            Some('r') => '\r',
            Some('0') => '\0',
            Some('\\') => '\\',
            Some('x') => {
                let h: String = it.by_ref().take(2).collect();
                if h.len() != 2 {
                    return Err("expected hex escape".into());
                }
                u8::from_str_radix(&h, 16).map_err(|e| e.to_string())? as char
            }
            _ => return Err(format!("bad separator escape: {s}")),
        })
    }
    Ok(out)
}
impl Options {
    pub fn parse(args: Vec<String>) -> Result<Self, String> {
        Self::parse_os(args.into_iter().map(OsString::from))
    }
    pub fn parse_os(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut o = Self {
            cache: std::env::var("BGREP_CACHE").as_deref() == Ok("1"),
            ..Self::default()
        };
        let mut it = args.into_iter();
        let mut end = false;
        let mut rest = String::new();
        let mut operands = vec![];
        let mut unrestricted = 0;
        let mut explicit = false;
        loop {
            let arg = if rest.is_empty() {
                let Some(a) = it.next() else { break };
                a
            } else {
                OsString::from(format!("-{}", std::mem::take(&mut rest)))
            };
            if end || !arg.as_encoded_bytes().starts_with(b"-") || arg == "-" {
                operands.push(arg);
                continue;
            }
            if arg == "--" {
                end = true;
                continue;
            }
            // File arguments are OS strings even when attached directly to a flag.
            #[cfg(unix)]
            if arg.to_str().is_none() {
                use std::os::unix::ffi::{OsStrExt, OsStringExt};
                let raw = arg.as_bytes();
                if let Some(p) = raw.strip_prefix(b"--ignore-file=") {
                    o.walk
                        .ignore_files
                        .push(OsString::from_vec(p.to_owned()).into());
                    continue;
                }
                if let Some(p) = raw
                    .strip_prefix(b"-f")
                    .or_else(|| raw.strip_prefix(b"--file="))
                {
                    explicit = true;
                    o.patterns.extend(
                        std::fs::read_to_string(OsString::from_vec(p.to_owned()))
                            .map_err(|e| e.to_string())?
                            .lines()
                            .map(str::to_owned),
                    );
                    continue;
                }
            }
            let s = arg.to_str().ok_or("flag must be UTF-8")?;
            let (flag, mut attached) = if let Some(long) = s.strip_prefix("--") {
                long.split_once('=')
                    .map_or((long, None), |(k, v)| (k, Some(v.to_string())))
            } else {
                let c = s[1..].chars().next().unwrap();
                let f = &s[1..1 + c.len_utf8()];
                let tail = &s[1 + c.len_utf8()..];
                if !tail.is_empty() && "efrEgtTGdmjMABC".contains(c) {
                    (f, Some(tail.strip_prefix('=').unwrap_or(tail).to_owned()))
                } else {
                    rest = tail.to_owned();
                    (f, None)
                }
            };
            let mut value = || -> Result<String, String> {
                attached
                    .take()
                    .or_else(|| it.next().and_then(|x| x.into_string().ok()))
                    .ok_or_else(|| format!("missing or invalid value for {s}"))
            };
            let mut number = || -> Result<usize, String> {
                value()?
                    .parse()
                    .map_err(|_| format!("expected nonnegative integer for {s}"))
            };
            match flag {
                "h" | "help" => {
                    o.mode = Mode::Help;
                    return Ok(o);
                }
                "V" | "version" => {
                    o.mode = Mode::Version;
                    return Ok(o);
                }
                "type-list" => o.mode = Mode::Types,
                "e" | "regexp" => {
                    explicit = true;
                    o.patterns.push(value()?)
                }
                "f" | "file" => {
                    explicit = true;
                    let p = attached
                        .take()
                        .map(OsString::from)
                        .or_else(|| it.next())
                        .ok_or("missing pattern file")?;
                    let text = if p == "-" {
                        std::io::read_to_string(std::io::stdin())
                    } else {
                        std::fs::read_to_string(p)
                    }
                    .map_err(|e| e.to_string())?;
                    o.patterns.extend(text.lines().map(str::to_owned))
                }
                "i" | "ignore-case" | "s" | "case-sensitive" | "S" | "smart-case" => {
                    o.regex.ignore_case = matches!(flag, "i" | "ignore-case");
                    o.regex.smart = matches!(flag, "S" | "smart-case")
                }
                "F" | "fixed-strings" => o.regex.fixed = true,
                "no-fixed-strings" => o.regex.fixed = false,
                "w" | "word-regexp" => {
                    o.regex.word = true;
                    o.regex.whole = false
                }
                "x" | "line-regexp" => {
                    o.regex.whole = true;
                    o.regex.word = false
                }
                "v" | "invert-match" => o.invert = true,
                "no-invert-match" => o.invert = false,
                "P" | "pcre2" => o.regex.pcre = true,
                "auto-hybrid-regex" => o.regex.auto = true,
                "engine" => {
                    let e = value()?;
                    if !matches!(e.as_str(), "auto" | "pcre2" | "default") {
                        return Err("invalid engine".into());
                    }
                    o.regex.pcre = e == "pcre2";
                    o.regex.auto = e == "auto"
                }
                "no-unicode" => o.regex.ascii = true,
                "unicode" => o.regex.ascii = false,
                "U" | "multiline" => o.regex.multiline = true,
                "multiline-dotall" => o.regex.dotall = true,
                "crlf" => o.regex.crlf = true,
                "null-data" => o.null_data = true,
                "m" | "max-count" => o.limit = Some(number()?),
                "j" | "threads" => o.threads = number()?,
                "a" | "text" => o.text = true,
                "binary" => o.binary = true,
                "z" | "search-zip" => o.zip = true,
                "mmap" => o.mmap = Some(true),
                "no-mmap" => o.mmap = Some(false),
                "cache" => o.cache = true,
                "no-cache" => o.cache = false,
                "E" | "encoding" => {
                    let e = value()?.to_lowercase();
                    if !matches!(
                        e.as_str(),
                        "auto"
                            | "none"
                            | "utf-8"
                            | "utf8"
                            | "utf-16"
                            | "utf-16le"
                            | "utf-16be"
                            | "latin1"
                            | "windows-1252"
                    ) {
                        return Err(format!("unknown encoding: {e}"));
                    }
                    o.encoding = Some(e)
                }
                "no-encoding" => o.encoding = None,
                "files" => o.mode = Mode::Files,
                "c" | "count" => o.mode = Mode::Count,
                "count-matches" => o.mode = Mode::Matches,
                "include-zero" => o.zero = true,
                "l" | "files-with-matches" => o.mode = Mode::With,
                "files-without-match" => o.mode = Mode::Without,
                "o" | "only-matching" => o.only = true,
                "q" | "quiet" => o.quiet = true,
                "r" | "replace" => o.replacement = Some(value()?),
                "n" | "line-number" => o.number = Some(true),
                "N" | "no-line-number" => o.number = Some(false),
                "H" | "with-filename" => o.filename = Some(true),
                "I" | "no-filename" => o.filename = Some(false),
                "column" => o.column = true,
                "no-column" => o.column = false,
                "b" | "byte-offset" => o.offset = true,
                "no-byte-offset" => o.offset = false,
                "0" | "null" => o.null = true,
                "json" => o.mode = Mode::Json,
                "stats" => o.stats = true,
                "heading" => o.heading = true,
                "no-heading" => o.heading = false,
                "passthru" | "passthrough" => o.passthru = true,
                "vimgrep" => {
                    o.vimgrep = true;
                    o.number = Some(true);
                    o.column = true;
                    o.filename = Some(true)
                }
                "trim" => o.trim = true,
                "M" | "max-columns" => o.width = number()?,
                "A" | "after-context" => o.after = number()?,
                "B" | "before-context" => o.before = number()?,
                "C" | "context" => {
                    o.before = number()?;
                    o.after = o.before
                }
                "field-match-separator" => o.field = Some(separator(&value()?)?),
                "context-separator" => {
                    o.no_separator = false;
                    o.separator = Some(separator(&value()?)?)
                }
                "no-context-separator" => o.no_separator = true,
                "max-columns-preview" => o.preview = true,
                "path-separator" => {
                    let sep = separator(&value()?)?;
                    if sep.len() > 1 {
                        return Err("path separator must be one byte".into());
                    }
                    o.path_sep = sep.bytes().next()
                }
                "color" => {
                    o.color = match value()?.as_str() {
                        "never" => Some(false),
                        "auto" => None,
                        "always" | "ansi" => Some(true),
                        _ => return Err("invalid color mode".into()),
                    }
                }
                "colors" => {
                    if value()?.is_empty() {
                        return Err("missing color specification".into());
                    }
                }
                "line-buffered" => o.line_buffered = true,
                "block-buffered" => o.line_buffered = false,
                "no-config" => (),
                "no-messages" => o.no_messages = true,
                "d" | "max-depth" | "maxdepth" => o.walk.max_depth = Some(number()?),
                "max-filesize" => o.walk.max_size = Some(size(&value()?)?),
                "L" | "follow" => o.walk.follow = true,
                "one-file-system" => o.walk.one_fs = true,
                "." | "hidden" => o.walk.hidden = true,
                "no-hidden" => o.walk.hidden = false,
                "u" | "unrestricted" => {
                    unrestricted += 1;
                    o.walk.no_ignore = true;
                    if unrestricted >= 2 {
                        o.walk.hidden = true
                    }
                    if unrestricted >= 3 {
                        o.binary = true
                    }
                }
                "no-ignore" => o.walk.no_ignore = true,
                "no-ignore-parent" => o.walk.no_parent = true,
                "no-ignore-vcs" => o.walk.no_vcs = true,
                "no-ignore-dot" => o.walk.no_dot = true,
                "no-require-git" => o.walk.no_require_git = true,
                "no-ignore-exclude" => o.walk.no_exclude = true,
                "no-ignore-global" => o.walk.no_global = true,
                "no-ignore-files" => o.walk.no_files = true,
                "ignore-file" => o.walk.ignore_files.push(
                    attached
                        .take()
                        .map(OsString::from)
                        .or_else(|| it.next())
                        .ok_or("missing ignore file")?
                        .into(),
                ),
                "g" | "G" | "glob" | "glob-not" | "iglob" => {
                    let mut g = value()?;
                    if matches!(flag, "G" | "glob-not") {
                        g = if let Some(x) = g.strip_prefix('!') {
                            x.to_owned()
                        } else {
                            format!("!{g}")
                        }
                    }
                    o.walk.globs.push((g, flag == "iglob"))
                }
                "glob-case-insensitive" => o.walk.icase = true,
                "t" | "T" | "type" | "type-not" => {
                    o.walk.types.push((value()?, matches!(flag, "t" | "type")))
                }
                "type-add" | "type-clear" => {
                    o.walk.definitions.push((value()?, flag == "type-clear"))
                }
                "sort" | "sortr" => {
                    o.sort = value()?;
                    o.reverse = flag == "sortr";
                    if !matches!(
                        o.sort.as_str(),
                        "path" | "none" | "modified" | "accessed" | "created"
                    ) {
                        return Err("invalid sort key".into());
                    }
                }
                _ => return Err(format!("unrecognized flag '{s}'")),
            }
            if attached.is_some() {
                return Err(format!("unexpected value for {s}"));
            }
        }
        if !matches!(o.mode, Mode::Files | Mode::Types) && !explicit {
            if operands.is_empty() {
                return Err("missing pattern".into());
            }
            o.patterns.push(
                operands
                    .remove(0)
                    .into_string()
                    .map_err(|_| "pattern must be UTF-8")?,
            );
        }
        o.paths = operands.into_iter().map(PathBuf::from).collect();
        if !o.regex.multiline {
            o.regex.dotall = false
        }
        o.walk.validate()?;
        Ok(o)
    }
}
