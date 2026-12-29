pub const FLAGS: &[(&str, &str, &str, bool)] = &[
    ("type_list", "type-list", "", false),
    ("no_encoding", "no-encoding", "", false),
    ("json", "json", "", false),
    ("files", "files", "", false),
    ("count", "count", "c", false),
    ("count_matches", "count-matches", "", false),
    ("include_zero", "include-zero", "", false),
    ("no_include_zero", "no-include-zero", "", false),
    ("files_with_matches", "files-with-matches", "l", false),
    ("files_without_match", "files-without-match", "", false),
    ("hidden", "hidden", ".", false),
    ("no_hidden", "no-hidden", "", false),
    ("no_ignore", "no-ignore", "", false),
    ("no_ignore_vcs", "no-ignore-vcs", "", false),
    ("no_ignore_parent", "no-ignore-parent", "", false),
    ("no_require_git", "no-require-git", "", false),
    ("follow", "follow", "L", false),
    ("no_follow", "no-follow", "", false),
    ("mmap", "mmap", "", false),
    ("no_mmap", "no-mmap", "", false),
    ("cache", "cache", "", false),
    ("no_cache", "no-cache", "", false),
    ("vimgrep", "vimgrep", "", false),
    ("stats", "stats", "", false),
    ("passthru", "passthru", "", false),
    ("trim", "trim", "", false),
    ("crlf", "crlf", "", false),
    ("no_crlf", "no-crlf", "", false),
    ("unrestricted", "unrestricted", "u", false),
    ("ignore_case", "ignore-case", "i", false),
    ("case_sensitive", "case-sensitive", "s", false),
    ("smart_case", "smart-case", "S", false),
    ("fixed_strings", "fixed-strings", "F", false),
    ("multiline", "multiline", "U", false),
    ("no_multiline", "no-multiline", "", false),
    ("multiline_dotall", "multiline-dotall", "", false),
    ("no_multiline_dotall", "no-multiline-dotall", "", false),
    ("pcre2", "pcre2", "P", false),
    ("no_pcre2", "no-pcre2", "", false),
    ("auto_hybrid_regex", "auto-hybrid-regex", "", false),
    ("text", "text", "a", false),
    ("binary", "binary", "", false),
    ("search_zip", "search-zip", "z", false),
    ("no_search_zip", "no-search-zip", "", false),
    ("no_messages", "no-messages", "", false),
    ("invert_match", "invert-match", "v", false),
    ("word_regexp", "word-regexp", "w", false),
    ("line_regexp", "line-regexp", "x", false),
    ("only_matching", "only-matching", "o", false),
    ("quiet", "quiet", "q", false),
    ("pretty", "pretty", "p", false),
    ("null_sep", "null", "0", false),
    ("null_data", "null-data", "", false),
    ("path_separator", "path-separator", "", true),
    ("hyperlink_format", "hyperlink-format", "", true),
    ("no_unicode", "no-unicode", "", false),
    ("no_pcre2_unicode", "no-pcre2-unicode", "", false),
    ("unicode", "unicode", "", false),
    ("pcre2_unicode", "pcre2-unicode", "", false),
    (
        "no_glob_case_insensitive",
        "no-glob-case-insensitive",
        "",
        false,
    ),
    ("no_ignore_dot", "no-ignore-dot", "", false),
    ("no_ignore_global", "no-ignore-global", "", false),
    ("no_ignore_exclude", "no-ignore-exclude", "", false),
    ("no_ignore_files", "no-ignore-files", "", false),
    (
        "ignore_file_case_insensitive",
        "ignore-file-case-insensitive",
        "",
        false,
    ),
    ("one_file_system", "one-file-system", "", false),
    ("require_git", "require-git", "", false),
    ("column", "column", "", false),
    ("no_column", "no-column", "", false),
    ("byte_offset", "byte-offset", "b", false),
    ("no_byte_offset", "no-byte-offset", "", false),
    ("no_config", "no-config", "", false),
    ("heading", "heading", "", false),
    ("no_heading", "no-heading", "", false),
    ("with_filename", "with-filename", "H", false),
    ("no_filename", "no-filename", "I", false),
    ("line_number", "line-number", "n", false),
    ("no_line_number", "no-line-number", "N", false),
    ("max_columns_preview", "max-columns-preview", "", false),
    (
        "no_max_columns_preview",
        "no-max-columns-preview",
        "",
        false,
    ),
    ("line_buffered", "line-buffered", "", false),
    ("block_buffered", "block-buffered", "", false),
    ("threads", "threads", "j", true),
    ("sort", "sort", "", true),
    ("sortr", "sortr", "", true),
    ("sort_files", "sort-files", "", false),
    ("no_sort_files", "no-sort-files", "", false),
    ("after_context", "after-context", "A", true),
    ("before_context", "before-context", "B", true),
    ("context", "context", "C", true),
    ("max_count", "max-count", "m", true),
    ("max_depth", "max-depth", "d", true),
    ("maxdepth", "maxdepth", "", true),
    ("max_filesize", "max-filesize", "", true),
    ("max_columns", "max-columns", "M", true),
    ("replace", "replace", "r", true),
    ("color", "color", "", true),
    ("colors", "colors", "", true),
    ("field_match_separator", "field-match-separator", "", true),
    (
        "field_context_separator",
        "field-context-separator",
        "",
        true,
    ),
    ("context_separator", "context-separator", "", true),
    ("no_context_separator", "no-context-separator", "", false),
    ("glob", "glob", "g", true),
    ("glob_not", "glob-not", "G", true),
    ("iglob", "iglob", "", true),
    ("glob_case_insensitive", "glob-case-insensitive", "", false),
    ("ignore_file", "ignore-file", "", true),
    ("type_add", "type-add", "", true),
    ("type_clear", "type-clear", "", true),
    ("want_type", "type", "t", true),
    ("type_not", "type-not", "T", true),
    ("encoding", "encoding", "E", true),
    ("engine", "engine", "", true),
    ("regexp", "regexp", "e", true),
    ("file", "file", "f", true),
    ("positionals", "positionals", "", true),
];
pub struct cli_Utf8Error {
    pub index: usize,
    pub at: usize,
    pub byte: u8,
}
impl cli_Utf8Error {
    pub fn message(&self) -> String {
        format!(
            "argument {} is not valid UTF-8 (byte {}: 0x{:02x})",
            self.index, self.at, self.byte
        )
    }
}
#[derive(Clone, Copy)]
pub struct cli_Spec;
impl cli_Spec {
    pub fn field(self, k: usize) -> &'static str {
        FLAGS[k].0
    }
}
#[derive(Clone, Copy)]
pub enum UsageKind {
    Help,
    Version,
    Error,
    Completion,
}
pub struct cli_Usage {
    pub kind: UsageKind,
    pub message: String,
}
#[derive(Clone)]
pub struct Hit {
    pub arg: usize,
    pub text: Option<String>,
    pub raw: Option<Bytes>,
}
#[derive(Clone)]
pub struct cli_Matches {
    pub spec: cli_Spec,
    pub hits: Vec<Hit>,
}
pub fn cli_describe(_: String) -> cli_Spec {
    cli_Spec
}
pub fn cli_with_version(s: cli_Spec, _: &str) -> cli_Spec {
    s
}
fn flag_id(t: &[u8]) -> Option<usize> {
    FLAGS.iter().position(|&(_, long, short, _)| {
        if let Some(l) = t.strip_prefix(b"--") {
            l == long.as_bytes()
        } else {
            !short.is_empty() && t.get(1..) == Some(short.as_bytes())
        }
    })
}
pub fn cli_next_value_words_bytes(_: cli_Spec, t: impl AsRef<[u8]>) -> usize {
    if t.as_ref() == b"--completions" {
        return 1;
    }
    flag_id(t.as_ref()).is_some_and(|k| FLAGS[k].3) as usize
}
pub fn cli_matches_bytes(spec: cli_Spec, args: &[Bytes]) -> Result<cli_Matches, cli_Usage> {
    let mut hits = Vec::new();
    let mut words = args.iter();
    let mut positional = false;
    let err = |message| cli_Usage {
        kind: UsageKind::Error,
        message,
    };
    while let Some(w) = words.next() {
        if positional || !w.starts_with(b"-") || w == b"-" {
            hits.push(Hit {
                arg: FLAGS.len() - 1,
                text: None,
                raw: Some(w.clone()),
            });
            continue;
        }
        if w == b"--" {
            positional = true;
            continue;
        }
        let long = w.starts_with(b"--");
        let mut i = 1;
        while i < w.len() {
            let t = if long {
                i = w.iter().position(|&c| c == 61).unwrap_or(w.len());
                w[..i].to_vec()
            } else {
                i += 1;
                vec![45, w[i - 1]]
            };
            if t == b"-h" || t == b"--help" || t == b"-V" || t == b"--version" {
                return Err(cli_Usage {
                    kind: if t == b"-h" || t == b"--help" {
                        UsageKind::Help
                    } else {
                        UsageKind::Version
                    },
                    message: String::new(),
                });
            }
            let name = String::from_utf8_lossy(&t);
            let arg =
                flag_id(&t).ok_or_else(|| err(format!("unexpected argument '{name}' found")))?;
            let raw = if FLAGS[arg].3 {
                Some(if i < w.len() {
                    let tail = w[i + usize::from(long)..].to_vec();
                    i = w.len();
                    tail
                } else {
                    words
                        .next()
                        .ok_or_else(|| err(format!("a value is required for '{name}'")))?
                        .clone()
                })
            } else {
                if long && i < w.len() {
                    return Err(err(format!(
                        "unexpected value '{}' for '{name}' found",
                        String::from_utf8_lossy(&w[i + 1..])
                    )));
                }
                None
            };
            let text = raw
                .as_ref()
                .map(|s| String::from_utf8_lossy(s).into_owned());
            hits.push(Hit { arg, raw, text });
        }
    }
    Ok(cli_Matches { spec, hits })
}
