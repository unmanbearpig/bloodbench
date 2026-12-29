// Ported from apps/bgrep/cli.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/cli.blood:4
#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    Usage { msg: String },
    Help,
    Version,
    TypeList,
}

// apps/bgrep/cli.blood:8
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BufferMode {
    Auto,
    Line,
    Block,
}

// apps/bgrep/cli.blood:11
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Mode {
    Lines,
    Files,
    Count,
    CountMatches,
    List,
    FilesWithoutMatch,
}

// apps/bgrep/cli.blood:15
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum CaseMode {
    Sensitive,
    Insensitive,
    Smart,
}

// apps/bgrep/cli.blood:19
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum RegexEngine {
    Default,
    Pcre2,
    Auto,
}

// apps/bgrep/cli.blood:23
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Encoding {
    Auto,
    None,
    Utf8,
    Utf16,
    Utf16Le,
    Utf16Be,
    Latin1,
    Windows1252,
}

// apps/bgrep/cli.blood:29
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum MmapMode {
    Auto,
    Always,
    Never,
}

// apps/bgrep/cli.blood:34
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum HyperlinkFormat {
    None,
    Default,
}

// apps/bgrep/cli.blood:41
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum SortMode {
    None,
    Path,
    PathRev,
    Modified,
    ModifiedRev,
    Accessed,
    AccessedRev,
    Created,
    CreatedRev,
}

// apps/bgrep/cli.blood:45
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum SortKey {
    None,
    Path,
    Modified,
    Accessed,
    Created,
}

// apps/bgrep/cli.blood:49
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum TermColor {
    None,
    Ansi { code: u8 },
    Ansi256 { code: u8 },
    Rgb { r: u8, g: u8, b: u8 },
}

// apps/bgrep/cli.blood:58
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ColorSpec {
    pub fg: TermColor,
    pub bg: TermColor,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub intense: bool,
}

// apps/bgrep/cli.blood:68
#[inline]
pub fn ColorSpec_is_empty(mut s: ColorSpec) -> bool {
    (((((matches!(s.fg, TermColor::None)) && (matches!(s.bg, TermColor::None))) && !(s.bold))
        && !(s.italic))
        && !(s.underline))
}

// apps/bgrep/cli.blood:73
#[inline]
pub fn ColorSpec_default_path() -> ColorSpec {
    ColorSpec {
        fg: TermColor::Ansi { code: 5u8 },
        bg: TermColor::None,
        bold: false,
        italic: false,
        underline: false,
        intense: false,
    }
}

// apps/bgrep/cli.blood:76
#[inline]
pub fn ColorSpec_default_line() -> ColorSpec {
    ColorSpec {
        fg: TermColor::Ansi { code: 2u8 },
        bg: TermColor::None,
        bold: false,
        italic: false,
        underline: false,
        intense: false,
    }
}

// apps/bgrep/cli.blood:79
#[inline]
pub fn ColorSpec_default_match() -> ColorSpec {
    ColorSpec {
        fg: TermColor::Ansi { code: 1u8 },
        bold: true,
        bg: TermColor::None,
        italic: false,
        underline: false,
        intense: false,
    }
}

// apps/bgrep/cli.blood:83
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ColorSpecs {
    pub path: ColorSpec,
    pub line: ColorSpec,
    pub column: ColorSpec,
    pub matched: ColorSpec,
    pub highlight: ColorSpec,
}

// apps/bgrep/cli.blood:92
#[inline]
pub fn ColorSpecs_default() -> ColorSpecs {
    ColorSpecs {
        path: ColorSpec_default_path(),
        line: ColorSpec_default_line(),
        column: ColorSpec {
            fg: TermColor::None,
            bg: TermColor::None,
            bold: false,
            italic: false,
            underline: false,
            intense: false,
        },
        matched: ColorSpec_default_match(),
        highlight: ColorSpec {
            fg: TermColor::None,
            bg: TermColor::None,
            bold: false,
            italic: false,
            underline: false,
            intense: false,
        },
    }
}

// apps/bgrep/cli.blood:102
pub fn parse_color_u8(mut text: &str) -> Option<u8> {
    if ((*text).len() == 0) {
        return None;
    };
    if ((*text).len() >= 3)
        && ((text).as_bytes()[0] == b'0')
        && (((text).as_bytes()[1] == b'x') || ((text).as_bytes()[1] == b'X'))
    {
        let mut n: usize = 0;
        for i in 2..(*text).len() {
            let mut c: u8 = (text).as_bytes()[i];
            let mut d: usize = if (c >= b'0') && (c <= b'9') {
                ((c - b'0') as usize)
            } else if (c >= b'a') && (c <= b'f') {
                (((c - b'a') as usize) + 10)
            } else if (c >= b'A') && (c <= b'F') {
                (((c - b'A') as usize) + 10)
            } else {
                return None;
            };
            n = ((n * 16) + d);
            if (n > 255) {
                return None;
            };
        }
        return Some((n as u8));
    };
    let mut n: usize = 0;
    for i in 0..(*text).len() {
        let mut c: u8 = (text).as_bytes()[i];
        if ((c < b'0') || (c > b'9')) {
            return None;
        };
        n = ((n * 10) + ((c - b'0') as usize));
        if (n > 255) {
            return None;
        };
    }
    Some((n as u8))
}

// apps/bgrep/cli.blood:132
pub fn parse_term_color(mut arg: &str, mut raw_spec: &str) -> Result<TermColor, Fault> {
    Ok({
        if (arg == "black") {
            return Ok(TermColor::Ansi { code: 0u8 });
        };
        if (arg == "red") {
            return Ok(TermColor::Ansi { code: 1u8 });
        };
        if (arg == "green") {
            return Ok(TermColor::Ansi { code: 2u8 });
        };
        if (arg == "yellow") {
            return Ok(TermColor::Ansi { code: 3u8 });
        };
        if (arg == "blue") {
            return Ok(TermColor::Ansi { code: 4u8 });
        };
        if (arg == "magenta") {
            return Ok(TermColor::Ansi { code: 5u8 });
        };
        if (arg == "cyan") {
            return Ok(TermColor::Ansi { code: 6u8 });
        };
        if (arg == "white") {
            return Ok(TermColor::Ansi { code: 7u8 });
        };
        let mut comma1: usize = std_bytes_find_byte(&(arg), 0, (*arg).len(), 44u8);
        if (comma1 < (*arg).len()) {
            let mut comma2: usize = std_bytes_find_byte(&(arg), (comma1 + 1), (*arg).len(), 44u8);
            if ((comma2 >= (*arg).len())
                || (std_bytes_find_byte(&(arg), (comma2 + 1), (*arg).len(), 44u8) < (*arg).len()))
            {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --colors: invalid RGB color in '{}'",
                    raw_spec
                )));
            };
            let Some(r) = (parse_color_u8(&(&(arg)[0..comma1]))) else {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --colors: invalid RGB color in '{}'",
                    raw_spec
                )));
            };
            let Some(g) = (parse_color_u8(&(&(arg)[(comma1 + 1)..comma2]))) else {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --colors: invalid RGB color in '{}'",
                    raw_spec
                )));
            };
            let Some(b) = (parse_color_u8(&(&(arg)[(comma2 + 1)..(*arg).len()]))) else {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --colors: invalid RGB color in '{}'",
                    raw_spec
                )));
            };
            return Ok(TermColor::Rgb { r: r, g: g, b: b });
        };
        if ((*arg).len() > 0) {
            let mut b0: u8 = (arg).as_bytes()[0];
            if (b0 >= b'0') && (b0 <= b'9') {
                if let Some(n) = (parse_color_u8(arg)) {
                    return Ok(TermColor::Ansi256 { code: n });
                };
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --colors: unrecognized ansi256 color '{}'",
                    arg
                )));
            };
        };
        return Err(usage_err(format!(
            "bgrep: error parsing flag --colors: unrecognized color name '{}'",
            arg
        )));
    })
}

// apps/bgrep/cli.blood:170
pub fn apply_role_spec(
    mut spec: &mut ColorSpec,
    mut rest: &str,
    mut raw_spec: &str,
) -> Result<(), Fault> {
    Ok({
        if (rest == "none") {
            (*spec) = ColorSpec {
                fg: TermColor::None,
                bg: TermColor::None,
                bold: false,
                italic: false,
                underline: false,
                intense: false,
            };
            return Ok(());
        };
        let mut c2: usize = std_bytes_find_byte(&(rest), 0, (*rest).len(), 58u8);
        if (c2 >= (*rest).len()) {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --colors: unrecognized color spec '{}'",
                raw_spec
            )));
        };
        let mut attr: String = (rest)[0..c2].to_owned();
        let mut arg: String = (rest)[(c2 + 1)..(*rest).len()].to_owned();
        if ((arg.len() == 0) || (std_bytes_find_byte(&(arg), 0, arg.len(), 58u8) < arg.len())) {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --colors: unrecognized color spec '{}'",
                raw_spec
            )));
        };
        if (attr == "fg") {
            (*spec).fg = (parse_term_color(&(arg), raw_spec))?;
        } else if (attr == "bg") {
            (*spec).bg = (parse_term_color(&(arg), raw_spec))?;
        } else if (attr == "style") {
            if (arg == "bold") {
                (*spec).bold = true;
            } else if (arg == "nobold") {
                (*spec).bold = false;
            } else if (arg == "intense") {
                (*spec).intense = true;
            } else if (arg == "nointense") {
                (*spec).intense = false;
            } else if (arg == "underline") {
                (*spec).underline = true;
            } else if (arg == "nounderline") {
                (*spec).underline = false;
            } else if (arg == "italic") {
                (*spec).italic = true;
            } else if (arg == "noitalic") {
                (*spec).italic = false;
            } else {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --colors: unrecognized style attribute '{}'",
                    arg
                )));
            };
        } else {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --colors: unrecognized attribute '{}'",
                attr
            )));
        };
    })
}

// apps/bgrep/cli.blood:204
pub fn apply_color_spec(mut specs: &mut ColorSpecs, mut val: &str) -> Result<(), Fault> {
    Ok({
        if ((*val).len() == 0) {
            return Err(usage_err(
                "bgrep: error parsing flag --colors: invalid empty color spec".to_owned(),
            ));
        };
        let mut c1: usize = std_bytes_find_byte(&(val), 0, (*val).len(), 58u8);
        if (c1 >= (*val).len()) {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --colors: unrecognized color spec '{}'",
                val
            )));
        };
        let mut role: String = (val)[0..c1].to_owned();
        let mut rest: String = (val)[(c1 + 1)..(*val).len()].to_owned();
        if (role == "path") {
            (apply_role_spec(&mut ((*specs).path), &(rest), val))?;
        } else if (role == "line") {
            (apply_role_spec(&mut ((*specs).line), &(rest), val))?;
        } else if (role == "column") {
            (apply_role_spec(&mut ((*specs).column), &(rest), val))?;
        } else if (role == "match") {
            (apply_role_spec(&mut ((*specs).matched), &(rest), val))?;
        } else if (role == "highlight") {
            (apply_role_spec(&mut ((*specs).highlight), &(rest), val))?;
        } else {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --colors: unrecognized output type '{}'",
                role
            )));
        };
    })
}

// apps/bgrep/cli.blood:222
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub mode: Mode,
    pub json: bool,
    pub hidden: bool,
    pub no_ignore: bool,
    pub no_ignore_vcs: bool,
    pub no_ignore_parent: bool,
    pub no_require_git: bool,
    pub follow: bool,
    pub vimgrep: bool,
    pub stats: bool,
    pub passthru: bool,
    pub crlf: bool,
    pub ignore_case: bool,
    pub fixed: bool,
    pub no_messages: bool,
    pub quiet: bool,
    pub invert: bool,
    pub word: bool,
    pub line_regexp: bool,
    pub only_matching: bool,
    pub text: bool,
    pub binary: bool,
    pub search_zip: bool,
    pub encoding: Encoding,
    pub cache: Option<bool>,
    pub fragments: Option<FragmentCache>,
    pub mmap: MmapMode,
    pub walk_mmap: bool,
    pub multiline: bool,
    pub multiline_dotall: bool,
    pub engine: RegexEngine,
    pub include_zero: bool,
    pub max_columns_preview: bool,
    pub trim: bool,
    pub with_filename: bool,
    pub line_number: bool,
    pub heading: bool,
    pub null_sep: bool,
    pub null_data: bool,
    pub path_separator: Option<u8>,
    pub hyperlink: HyperlinkFormat,
    pub column: bool,
    pub byte_offset: bool,
    pub explicit_filename: bool,
    pub explicit_line_number: bool,
    pub explicit_heading: bool,
    pub explicit_column: bool,
    pub implicit_root: bool,
    pub pattern_from_positional: bool,
    pub sort_mode: SortMode,
    pub buffer: BufferMode,
    pub color: std_sys_ColorMode,
    pub colors: ColorSpecs,
    pub before: usize,
    pub after: usize,
    pub threads: usize,
    pub limit: Option<usize>,
    pub max_depth: Option<usize>,
    pub max_filesize: Option<usize>,
    pub max_columns: Option<usize>,
    pub replace: Option<String>,
    pub case_mode: CaseMode,
    pub field_sep: String,
    pub field_context_sep: String,
    pub context_separator: Option<String>,
    pub glob_case_insensitive: bool,
    pub no_glob_case_insensitive: bool,
    pub no_unicode: bool,
    pub no_ignore_dot: bool,
    pub no_ignore_global: bool,
    pub no_ignore_exclude: bool,
    pub no_ignore_files: bool,
    pub ignore_file_case_insensitive: bool,
    pub one_file_system: bool,
    pub query: String,
    pub patterns: Vec<String>,
    pub pattern_files: Vec<String>,
    pub raw_pattern_files: Vec<std_path_OsPath>,
    pub ignore_files: Vec<String>,
    pub raw_ignore_files: Vec<std_path_OsPath>,
    pub roots: Vec<Bytes>,
    pub globs: Vec<walk_Glob>,
    pub types: TypeFilter,
}

// apps/bgrep/cli.blood:312
pub fn Options_new() -> Options {
    Options {
        types: TypeFilter_empty(),
        context_separator: Some("--".to_owned()),
        mode: Mode::Lines,
        json: false,
        hidden: false,
        no_ignore: false,
        no_ignore_vcs: false,
        no_ignore_parent: false,
        no_require_git: false,
        follow: false,
        vimgrep: false,
        stats: false,
        passthru: false,
        crlf: false,
        ignore_case: false,
        fixed: false,
        no_messages: false,
        quiet: false,
        invert: false,
        word: false,
        line_regexp: false,
        only_matching: false,
        text: false,
        binary: false,
        search_zip: false,
        encoding: Encoding::Auto,
        cache: None,
        fragments: None,
        mmap: MmapMode::Auto,
        walk_mmap: false,
        multiline: false,
        multiline_dotall: false,
        engine: RegexEngine::Default,
        include_zero: false,
        max_columns_preview: false,
        trim: false,
        with_filename: true,
        line_number: true,
        heading: false,
        null_sep: false,
        null_data: false,
        path_separator: None,
        hyperlink: HyperlinkFormat::None,
        column: false,
        byte_offset: false,
        explicit_filename: false,
        explicit_line_number: false,
        explicit_heading: false,
        explicit_column: false,
        implicit_root: false,
        pattern_from_positional: false,
        sort_mode: SortMode::None,
        buffer: BufferMode::Auto,
        color: std_sys_ColorMode::Auto,
        colors: ColorSpecs_default(),
        before: 0,
        after: 0,
        threads: 0,
        limit: None,
        max_depth: None,
        max_filesize: None,
        max_columns: None,
        replace: None,
        case_mode: CaseMode::Sensitive,
        field_sep: ":".to_owned(),
        field_context_sep: "-".to_owned(),
        glob_case_insensitive: false,
        no_glob_case_insensitive: false,
        no_unicode: false,
        no_ignore_dot: false,
        no_ignore_global: false,
        no_ignore_exclude: false,
        no_ignore_files: false,
        ignore_file_case_insensitive: false,
        one_file_system: false,
        query: "".to_owned(),
        patterns: vec![],
        pattern_files: vec![],
        raw_pattern_files: vec![],
        ignore_files: vec![],
        raw_ignore_files: vec![],
        roots: vec![],
        globs: vec![],
    }
}

// apps/bgrep/cli.blood:317
#[inline]
pub fn Options_is_sorted(mut o: &Options) -> bool {
    !(matches!((*o).sort_mode, SortMode::None))
}

// apps/bgrep/cli.blood:320
pub fn SortMode_key(mut m: SortMode) -> SortKey {
    match m {
        SortMode::None => SortKey::None,
        SortMode::Path | SortMode::PathRev => SortKey::Path,
        SortMode::Modified | SortMode::ModifiedRev => SortKey::Modified,
        SortMode::Accessed | SortMode::AccessedRev => SortKey::Accessed,
        SortMode::Created | SortMode::CreatedRev => SortKey::Created,
    }
}

// apps/bgrep/cli.blood:332
#[inline]
pub fn SortMode_reverse(mut m: SortMode) -> bool {
    ((((matches!(m, SortMode::PathRev)) || (matches!(m, SortMode::ModifiedRev)))
        || (matches!(m, SortMode::AccessedRev)))
        || (matches!(m, SortMode::CreatedRev)))
}

// apps/bgrep/cli.blood:338
#[inline]
pub fn Options_sorts_by_time(mut o: &Options) -> bool {
    (((matches!(SortMode_key((*o).sort_mode), SortKey::Modified))
        || (matches!(SortMode_key((*o).sort_mode), SortKey::Accessed)))
        || (matches!(SortMode_key((*o).sort_mode), SortKey::Created)))
}

// apps/bgrep/cli.blood:344
#[inline]
pub fn Options_stop_on_match(mut o: &Options) -> bool {
    (((*o).quiet && !((*o).stats)) && !((*o).json))
}

// apps/bgrep/cli.blood:347
#[derive(Clone, Debug, PartialEq)]
pub struct BgrepCli {
    pub type_list: bool,
    pub no_encoding: bool,
    pub json: bool,
    pub files: bool,
    pub count: bool,
    pub count_matches: bool,
    pub include_zero: bool,
    pub no_include_zero: bool,
    pub files_with_matches: bool,
    pub files_without_match: bool,
    pub hidden: bool,
    pub no_hidden: bool,
    pub no_ignore: bool,
    pub no_ignore_vcs: bool,
    pub no_ignore_parent: bool,
    pub no_require_git: bool,
    pub follow: bool,
    pub no_follow: bool,
    pub mmap: bool,
    pub no_mmap: bool,
    pub cache: bool,
    pub no_cache: bool,
    pub vimgrep: bool,
    pub stats: bool,
    pub passthru: bool,
    pub trim: bool,
    pub crlf: bool,
    pub no_crlf: bool,
    pub unrestricted: bool,
    pub ignore_case: bool,
    pub case_sensitive: bool,
    pub smart_case: bool,
    pub fixed_strings: bool,
    pub multiline: bool,
    pub no_multiline: bool,
    pub multiline_dotall: bool,
    pub no_multiline_dotall: bool,
    pub pcre2: bool,
    pub no_pcre2: bool,
    pub auto_hybrid_regex: bool,
    pub text: bool,
    pub binary: bool,
    pub search_zip: bool,
    pub no_search_zip: bool,
    pub no_messages: bool,
    pub invert_match: bool,
    pub word_regexp: bool,
    pub line_regexp: bool,
    pub only_matching: bool,
    pub quiet: bool,
    pub pretty: bool,
    pub null_sep: bool,
    pub null_data: bool,
    pub path_separator: Option<String>,
    pub hyperlink_format: Option<String>,
    pub no_unicode: bool,
    pub no_pcre2_unicode: bool,
    pub unicode: bool,
    pub pcre2_unicode: bool,
    pub no_glob_case_insensitive: bool,
    pub no_ignore_dot: bool,
    pub no_ignore_global: bool,
    pub no_ignore_exclude: bool,
    pub no_ignore_files: bool,
    pub ignore_file_case_insensitive: bool,
    pub one_file_system: bool,
    pub require_git: bool,
    pub column: bool,
    pub no_column: bool,
    pub byte_offset: bool,
    pub no_byte_offset: bool,
    pub no_config: bool,
    pub heading: bool,
    pub no_heading: bool,
    pub with_filename: bool,
    pub no_filename: bool,
    pub line_number: bool,
    pub no_line_number: bool,
    pub max_columns_preview: bool,
    pub no_max_columns_preview: bool,
    pub line_buffered: bool,
    pub block_buffered: bool,
    pub threads: Option<String>,
    pub sort: Vec<String>,
    pub sortr: Vec<String>,
    pub sort_files: bool,
    pub no_sort_files: bool,
    pub after_context: Option<String>,
    pub before_context: Option<String>,
    pub context: Option<String>,
    pub max_count: Option<String>,
    pub max_depth: Option<String>,
    pub maxdepth: Option<String>,
    pub max_filesize: Option<String>,
    pub max_columns: Option<String>,
    pub replace: Option<String>,
    pub color: Option<String>,
    pub colors: Vec<String>,
    pub field_match_separator: Option<String>,
    pub field_context_separator: Option<String>,
    pub context_separator: Option<String>,
    pub no_context_separator: bool,
    pub glob: Vec<String>,
    pub glob_not: Vec<String>,
    pub iglob: Vec<String>,
    pub glob_case_insensitive: bool,
    pub ignore_file: Vec<std_path_OsPath>,
    pub type_add: Vec<String>,
    pub type_clear: Vec<String>,
    pub want_type: Vec<String>,
    pub type_not: Vec<String>,
    pub encoding: Option<String>,
    pub engine: Option<String>,
    pub regexp: Vec<String>,
    pub file: Vec<std_path_OsPath>,
    pub positionals: Vec<std_path_OsPath>,
}

// apps/bgrep/cli.blood:469
pub fn usage_err(mut msg: String) -> Fault {
    Fault::Usage {
        msg: msg.to_owned(),
    }
}

// apps/bgrep/cli.blood:475
pub fn unescape_sep(mut raw: &str) -> (u8, usize) {
    let mut byte: u8 = 0;
    let mut n: usize = 0;
    let mut i: usize = 0;
    while (i < (*raw).len()) {
        let mut c: u8 = (raw).as_bytes()[i];
        let mut b: u8 = c;
        let mut step: usize = 1;
        if (c == b'\\') && ((i + 1) < (*raw).len()) {
            let mut e: u8 = (raw).as_bytes()[(i + 1)];
            if (e == b'\\') {
                b = c;
                step = 2;
            } else if (e == b't') {
                b = 9u8;
                step = 2;
            } else if (e == b'n') {
                b = 10u8;
                step = 2;
            } else if (e == b'r') {
                b = 13u8;
                step = 2;
            } else if (e == b'0') {
                b = 0u8;
                step = 2;
            } else if (e == b'x') && ((i + 3) < (*raw).len()) {
                if let Some(hi) = (std_enc_hex_nibble((raw).as_bytes()[(i + 2)]))
                    && let Some(lo) = (std_enc_hex_nibble((raw).as_bytes()[(i + 3)]))
                {
                    b = ((hi * 16u8) + lo);
                    step = 4;
                };
            };
        };
        byte = b;
        n += 1;
        i += step;
    }
    (byte, n)
}

// apps/bgrep/cli.blood:515
pub fn parse_encoding_mode(mut val: &str) -> Result<Encoding, Fault> {
    Ok({
        let mut low: String = std_text_ascii_lower_str(val);
        if (low == "auto") {
            Encoding::Auto
        } else if (low == "none") {
            Encoding::None
        } else if ((low == "utf-8") || (low == "utf8")) {
            Encoding::Utf8
        } else if ((low == "utf-16") || (low == "utf16")) {
            Encoding::Utf16
        } else if ((low == "utf-16le") || (low == "utf16le")) {
            Encoding::Utf16Le
        } else if ((low == "utf-16be") || (low == "utf16be")) {
            Encoding::Utf16Be
        } else if ((((((((low == "latin1") || (low == "latin-1")) || (low == "iso-8859-1"))
            || (low == "iso_8859_1"))
            || (low == "l1"))
            || (low == "iso-ir-100"))
            || (low == "cp819"))
            || (low == "ibm819"))
        {
            Encoding::Latin1
        } else if (((((((low == "windows-1252") || (low == "cp1252")) || (low == "win1252"))
            || (low == "x-cp1252"))
            || (low == "ascii"))
            || (low == "us-ascii"))
            || (low == "ansi_x3.4-1968"))
        {
            Encoding::Windows1252
        } else {
            return Err(usage_err(format!(
                "bgrep: error parsing flag -E: unknown encoding '{}'",
                val
            )));
        }
    })
}

// apps/bgrep/cli.blood:529
pub fn parse_engine_mode(mut val: &str) -> Result<RegexEngine, Fault> {
    Ok({
        if (val == "default") {
            RegexEngine::Default
        } else if (val == "pcre2") {
            RegexEngine::Pcre2
        } else if (val == "auto") {
            RegexEngine::Auto
        } else {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --engine: unrecognized regex engine '{}'",
                val
            )));
        }
    })
}

// apps/bgrep/cli.blood:537
pub fn count_value(mut text: &str, mut flag: &str) -> Result<usize, Fault> {
    Ok({
        let mut start: usize = if ((*text).len() > 0) && ((text).as_bytes()[0] == b'+') {
            1
        } else {
            0
        };
        if (start >= (*text).len()) {
            return Err(usage_err(format!(
                "bgrep: invalid number '{}' for '{}'",
                text, flag
            )));
        };
        let mut n: usize = 0;
        for i in start..(*text).len() {
            let mut c: u8 = (text).as_bytes()[i];
            if ((c < b'0') || (c > b'9')) {
                return Err(usage_err(format!(
                    "bgrep: invalid number '{}' for '{}'",
                    text, flag
                )));
            };
            let mut d: usize = ((c - b'0') as usize);
            if (n > ((usize::MAX - d) / 10)) {
                return Err(usage_err(format!(
                    "bgrep: invalid number '{}' for '{}': number too large",
                    text, flag
                )));
            };
            n = ((n * 10) + d);
        }
        n
    })
}

// apps/bgrep/cli.blood:554
pub fn validate_glob(mut raw: &str) -> Result<(), Fault> {
    Ok({
        let mut i: usize = if ((*raw).len() > 0) && ((raw).as_bytes()[0] == b'!') {
            1
        } else {
            0
        };
        let mut brace_depth: usize = 0;
        while (i < (*raw).len()) {
            let mut c: u8 = (raw).as_bytes()[i];
            if (c == b'\\') {
                if ((i + 1) >= (*raw).len()) {
                    return Err(usage_err(format!(
                        "bgrep: error parsing glob '{}': dangling '\\'",
                        raw
                    )));
                };
                i += 2;
                continue;
            };
            if (c == b'[') {
                i += 1;
                if (i < (*raw).len())
                    && (((raw).as_bytes()[i] == b'!') || ((raw).as_bytes()[i] == b'^'))
                {
                    i += 1;
                };
                let mut body_start: usize = i;
                let mut closed: bool = false;
                let mut has_prev: bool = false;
                let mut prev_cp: u32 = 0u32;
                while (i < (*raw).len()) {
                    let mut b: u8 = (raw).as_bytes()[i];
                    if (b == b'[')
                        && ((i + 1) < (*raw).len())
                        && ((((raw).as_bytes()[(i + 1)] == b':')
                            || ((raw).as_bytes()[(i + 1)] == b'.'))
                            || ((raw).as_bytes()[(i + 1)] == b'='))
                    {
                        let mut kind: u8 = (raw).as_bytes()[(i + 1)];
                        let mut j: usize = (i + 2);
                        while ((j + 1) < (*raw).len())
                            && !(((raw).as_bytes()[j] == kind)
                                && ((raw).as_bytes()[(j + 1)] == b']'))
                        {
                            j += 1;
                        }
                        if ((j + 1) < (*raw).len()) {
                            i = (j + 2);
                            has_prev = false;
                            continue;
                        };
                    };
                    if (b == b']') && (i > body_start) {
                        closed = true;
                        i += 1;
                        break;
                    };
                    if (b == b'-')
                        && has_prev
                        && ((i + 1) < (*raw).len())
                        && ((raw).as_bytes()[(i + 1)] != b']')
                    {
                        let mut hi: usize = (i + 1);
                        if ((raw).as_bytes()[hi] == b'\\') {
                            if ((hi + 1) >= (*raw).len()) {
                                break;
                            };
                            hi += 1;
                        };
                        let mut hb: u8 = (raw).as_bytes()[hi];
                        let mut hi_cp: u32 = if (hb >= 128u8) {
                            (raw).scalar_at(hi)
                        } else {
                            (hb as u32)
                        };
                        if (prev_cp > hi_cp) {
                            return Err(usage_err(format!(
                                "bgrep: error parsing glob '{}': invalid character range",
                                raw
                            )));
                        };
                        has_prev = false;
                        i = (hi
                            + (if (hb >= 128u8) {
                                std_text_scalar_len(hb)
                            } else {
                                1
                            }));
                        continue;
                    };
                    let mut at: usize = if (b == b'\\') {
                        if ((i + 1) >= (*raw).len()) {
                            break;
                        };
                        (i + 1)
                    } else {
                        i
                    };
                    let mut nb: u8 = (raw).as_bytes()[at];
                    prev_cp = if (nb >= 128u8) {
                        (raw).scalar_at(at)
                    } else {
                        (nb as u32)
                    };
                    has_prev = true;
                    i = (at
                        + (if (nb >= 128u8) {
                            std_text_scalar_len(nb)
                        } else {
                            1
                        }));
                }
                if !(closed) {
                    return Err(usage_err(format!(
                        "bgrep: error parsing glob '{}': unclosed character class",
                        raw
                    )));
                };
                continue;
            };
            if (c == b'{') {
                brace_depth += 1;
            } else if (c == b'}') {
                if (brace_depth == 0) {
                    return Err(usage_err(format!(
                        "bgrep: error parsing glob '{}': unopened alternate group",
                        raw
                    )));
                };
                brace_depth -= 1;
            };
            i += 1;
        }
        if (brace_depth > 0) {
            return Err(usage_err(format!(
                "bgrep: error parsing glob '{}': unclosed alternate group",
                raw
            )));
        };
    })
}

// apps/bgrep/cli.blood:615
pub fn color_value(mut text: &str) -> Result<std_sys_ColorMode, Fault> {
    Ok({
        if (text == "no") {
            std_sys_ColorMode::Never
        } else if ((text == "yes") || (text == "ansi")) {
            std_sys_ColorMode::Always
        } else {
            match (|| -> Result<_, Malformed> {
                Ok({ (std_sys_ColorMode_parse(text.to_owned()))? })
            })() {
                Ok(value) => value,
                Err(Malformed { .. }) => {
                    return Err(usage_err(format!(
                        "bgrep: invalid color '{}' (expected never, always, auto, or ansi)",
                        text
                    )));
                }
            }
        }
    })
}

// apps/bgrep/cli.blood:627
pub fn sort_value(mut text: &str, mut reverse: bool) -> Result<SortMode, Fault> {
    Ok({
        if (text == "path") {
            if reverse {
                SortMode::PathRev
            } else {
                SortMode::Path
            }
        } else if (text == "modified") {
            if reverse {
                SortMode::ModifiedRev
            } else {
                SortMode::Modified
            }
        } else if (text == "accessed") {
            if reverse {
                SortMode::AccessedRev
            } else {
                SortMode::Accessed
            }
        } else if (text == "created") {
            if reverse {
                SortMode::CreatedRev
            } else {
                SortMode::Created
            }
        } else if (text == "none") {
            SortMode::None
        } else {
            return Err(usage_err(format!(
                "bgrep: invalid sort '{}' (expected none, path, modified, accessed, or created)",
                text
            )));
        }
    })
}

// apps/bgrep/cli.blood:639
pub fn hyperlink_value(mut text: &str) -> Result<HyperlinkFormat, Fault> {
    Ok({
        if (text == "none") {
            HyperlinkFormat::None
        } else if (((((((text == "default") || (text == "file")) || (text == "grep+"))
            || (text == "kitty"))
            || (text == "vscode"))
            || (text == "vscode-insiders"))
            || (text).starts_with("file://"))
        {
            HyperlinkFormat::Default
        } else {
            return Err(usage_err(format!(
                "bgrep: invalid hyperlink format '{}' (expected none or default)",
                text
            )));
        }
    })
}

// apps/bgrep/cli.blood:649
pub fn opt_max_cols(mut n: usize) -> Option<usize> {
    if (n == 0) { None } else { Some(n) }
}

// apps/bgrep/cli.blood:653
pub fn parse_filesize(mut text: &str) -> Result<usize, Fault> {
    Ok({
        if ((*text).len() == 0) {
            return Err(usage_err(
                "bgrep: error parsing flag --max-filesize: invalid empty size".to_owned(),
            ));
        };
        let mut last: u8 = (text).as_bytes()[((*text).len() - 1)];
        let (digits_end, mult): (usize, usize) = if ((last == b'K') || (last == b'k')) {
            (((*text).len() - 1), 1024usize)
        } else if ((last == b'M') || (last == b'm')) {
            (((*text).len() - 1), 1_048_576usize)
        } else if ((last == b'G') || (last == b'g')) {
            (((*text).len() - 1), 1_073_741_824usize)
        } else {
            ((*text).len(), 1usize)
        };
        if (digits_end == 0) {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --max-filesize: invalid size '{}'",
                text
            )));
        };
        let mut n: usize = 0;
        for i in 0..digits_end {
            let mut c: u8 = (text).as_bytes()[i];
            if ((c < b'0') || (c > b'9')) {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --max-filesize: invalid size '{}'",
                    text
                )));
            };
            let mut d: usize = ((c - b'0') as usize);
            if (n > ((usize::MAX - d) / 10)) {
                return Err(usage_err(format!(
                    "bgrep: error parsing flag --max-filesize: size '{}' too large",
                    text
                )));
            };
            n = ((n * 10) + d);
        }
        if (mult > 1) && (n > (usize::MAX / mult)) {
            return Err(usage_err(format!(
                "bgrep: error parsing flag --max-filesize: size '{}' too large",
                text
            )));
        };
        (n * mult)
    })
}

// apps/bgrep/cli.blood:687
pub const ERR_PCRE_MATCH_LIMIT: i32 = -(7001);

// apps/bgrep/cli.blood:691
pub fn fmt_errno_msg(mut path: &[u8], mut code: i32) -> String {
    let mut p: String = path_lossy(path);
    if (code == ERR_PCRE_MATCH_LIMIT) {
        format!("bgrep: {}: PCRE2: error matching: match limit exceeded", p)
    } else if is_zip_err(code) {
        format!("bgrep: {}: {}", p, zip_err_message(code))
    } else {
        format!("bgrep: {}: {}", p, (Errno { code: code }).message())
    }
}

// apps/bgrep/cli.blood:704
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct OutputEnv {
    pub stdout_tty: bool,
    pub single_file: bool,
    pub sole_stdin: bool,
}

// apps/bgrep/cli.blood:707
pub fn apply_output_defaults(mut opts: &mut Options, mut env: OutputEnv) -> () {
    if !((*opts).explicit_filename) {
        (*opts).with_filename = ((*opts).vimgrep || !(env.single_file));
    };
    if !((*opts).explicit_column) && (*opts).vimgrep {
        (*opts).column = true;
    };
    if !((*opts).explicit_line_number) {
        (*opts).line_number = ((((*opts).vimgrep || (env.stdout_tty && !(env.sole_stdin)))
            || (*opts).column)
            || (*opts).json);
    };
    if !((*opts).explicit_heading) {
        (*opts).heading = ((!((*opts).vimgrep) && env.stdout_tty) && (*opts).with_filename);
    };
}
