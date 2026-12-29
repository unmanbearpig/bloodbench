// Ported from apps/bgrep/output.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/output.blood:9
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LineKind {
    Match,
    Context,
}

// apps/bgrep/output.blood:13
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BinaryNotice {
    Matches,
    StoppedAfterMatch,
}

// apps/bgrep/output.blood:17
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum HeadingGap {
    First,
    AfterFile,
}

// apps/bgrep/output.blood:20
pub fn heading_gap(mut printed_any: bool) -> HeadingGap {
    if printed_any {
        HeadingGap::AfterFile
    } else {
        HeadingGap::First
    }
}

// apps/bgrep/output.blood:26
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Format {
    pub color: bool,
    pub show_path: bool,
    pub show_line: bool,
    pub null_sep: bool,
    pub show_col: bool,
    pub show_offset: bool,
    pub crlf: bool,
    pub term: u8,
    pub trim: bool,
    pub max_columns: Option<usize>,
    pub max_columns_preview: bool,
    pub colors: ColorSpecs,
    pub hyperlink: HyperlinkFormat,
}

// apps/bgrep/output.blood:45
#[inline]
pub fn Format_has_match_color(mut fmt: Format) -> bool {
    (fmt.color && !(ColorSpec_is_empty(fmt.colors.matched)))
}

// apps/bgrep/output.blood:50
#[inline]
pub fn Format_has_highlight_color(mut fmt: Format) -> bool {
    (fmt.color && !(ColorSpec_is_empty(fmt.colors.highlight)))
}

// apps/bgrep/output.blood:57
#[inline]
pub fn use_heading(mut opts: &Options) -> bool {
    ((((*opts).heading && !((*opts).json)) && !((*opts).vimgrep))
        && (matches!((*opts).mode, Mode::Lines)))
}

// apps/bgrep/output.blood:63
pub fn record_term(mut opts: &Options) -> u8 {
    if (*opts).null_data { 0u8 } else { NL }
}

// apps/bgrep/output.blood:70
#[inline]
pub fn fmt_for(mut opts: &Options, mut color: bool) -> Format {
    Format {
        color: color,
        show_path: ((*opts).with_filename && !(use_heading(&(*opts)))),
        show_line: (*opts).line_number,
        null_sep: (*opts).null_sep,
        show_col: (*opts).column,
        show_offset: (*opts).byte_offset,
        crlf: (*opts).crlf,
        term: record_term(&(*opts)),
        trim: (*opts).trim,
        max_columns: (*opts).max_columns,
        max_columns_preview: (*opts).max_columns_preview,
        colors: (*opts).colors,
        hyperlink: (*opts).hyperlink,
    }
}

// apps/bgrep/output.blood:89
pub const ANSI_RESET: &'static str = "\x1b[0m";

// apps/bgrep/output.blood:90
pub const ANSI_PATH: &'static str = "\x1b[0m\x1b[35m";

// apps/bgrep/output.blood:91
pub const ANSI_NUMBER: &'static str = "\x1b[0m\x1b[32m";

// apps/bgrep/output.blood:92
pub const ANSI_MATCH: &'static str = "\x1b[0m\x1b[1m\x1b[31m";

// apps/bgrep/output.blood:95
pub fn push_context_sep(mut out: &mut Bytes, mut sep: &Option<String>, mut fmt: Format) -> () {
    if let Some(s) = ((*sep).clone()) {
        (*out).extend_from_slice((s).as_bytes());
        push_line_term(&mut (*out), fmt);
    };
}

// apps/bgrep/output.blood:102
pub fn push_term_color_sgr(
    mut out: &mut Bytes,
    mut col: TermColor,
    mut fg: bool,
    mut intense: bool,
) -> () {
    match col {
        TermColor::None => (),
        TermColor::Ansi { code: code } => {
            if intense {
                (*out).extend_from_slice(
                    (if fg {
                        "\x1b[38;5;".to_owned()
                    } else {
                        "\x1b[48;5;".to_owned()
                    })
                    .as_bytes(),
                );
                (*out).push_u64(((code + 8u8) as usize));
                (*out).push(109u8);
            } else {
                (*out).extend_from_slice(
                    (if fg {
                        "\x1b[3".to_owned()
                    } else {
                        "\x1b[4".to_owned()
                    })
                    .as_bytes(),
                );
                (*out).push((48u8 + code));
                (*out).push(109u8);
            };
        }
        TermColor::Ansi256 { code: code } => {
            (*out).extend_from_slice(
                (if fg {
                    "\x1b[38;5;".to_owned()
                } else {
                    "\x1b[48;5;".to_owned()
                })
                .as_bytes(),
            );
            (*out).push_u64((code as usize));
            (*out).push(109u8);
        }
        TermColor::Rgb { r: r, g: g, b: b } => {
            (*out).extend_from_slice(
                (if fg {
                    "\x1b[38;2;".to_owned()
                } else {
                    "\x1b[48;2;".to_owned()
                })
                .as_bytes(),
            );
            (*out).push_u64((r as usize));
            (*out).push(59u8);
            (*out).push_u64((g as usize));
            (*out).push(59u8);
            (*out).push_u64((b as usize));
            (*out).push(109u8);
        }
    };
}

// apps/bgrep/output.blood:134
pub fn push_color_open(mut out: &mut Bytes, mut spec: ColorSpec) -> () {
    (*out).extend_from_slice((ANSI_RESET).as_bytes());
    if spec.bold {
        (*out).extend_from_slice(("\x1b[1m").as_bytes());
    };
    if spec.italic {
        (*out).extend_from_slice(("\x1b[3m").as_bytes());
    };
    if spec.underline {
        (*out).extend_from_slice(("\x1b[4m").as_bytes());
    };
    push_term_color_sgr(&mut (*out), spec.fg, true, spec.intense);
    push_term_color_sgr(&mut (*out), spec.bg, false, spec.intense);
}

// apps/bgrep/output.blood:145
pub fn stats_visible_len(mut data: &[u8], mut strip_ansi: bool) -> usize {
    if (!(strip_ansi) || (data.len() == 0)) {
        return data.len();
    };
    let mut visible: usize = 0;
    let mut i: usize = 0;
    while (i < data.len()) {
        let mut esc: usize = std_bytes_find_byte(&(data), i, data.len(), 27u8);
        visible += (esc - i);
        if (esc >= data.len()) {
            break;
        };
        if ((esc + 2) < data.len()) && ((data)[(esc + 1)] == 91u8) {
            let mut k: usize = (esc + 2);
            while (k < data.len())
                && ((((data)[k] >= 48u8) && ((data)[k] <= 57u8)) || ((data)[k] == 59u8))
            {
                k += 1;
            }
            if (k < data.len()) && ((data)[k] == 109u8) {
                i = (k + 1);
                continue;
            };
        };
        visible += 1;
        i = (esc + 1);
    }
    visible
}

// apps/bgrep/output.blood:170
pub fn push_num(mut out: &mut Bytes, mut x: usize) -> () {
    (*out).push_u64(x);
}

// apps/bgrep/output.blood:176
pub fn push_list_term(mut out: &mut Bytes, mut opts: &Options) -> () {
    if (*opts).null_data && !(matches!((*opts).mode, Mode::Files)) {
        (*out).push(0u8);
        return ();
    };
    if (*opts).crlf && !(matches!((*opts).mode, Mode::Files)) {
        (*out).push(13u8);
    };
    (*out).push(NL);
}

// apps/bgrep/output.blood:185
pub fn push_path(mut out: &mut Bytes, mut path: &[u8], mut opts: &Options, mut color: bool) -> () {
    if !(color) && (matches!((*opts).path_separator, None)) {
        (*out).extend_from_slice(path);
    } else {
        push_path_display(
            &mut (*out),
            path,
            (*opts).path_separator,
            fmt_for(&(*opts), color),
        );
    };
    if (*opts).null_sep {
        (*out).push(0u8);
    } else {
        push_list_term(&mut (*out), &(*opts));
    };
}

// apps/bgrep/output.blood:196
pub fn push_count(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut n: usize,
    mut opts: &Options,
    mut color: bool,
) -> () {
    if (*opts).with_filename {
        push_path_display(
            &mut (*out),
            path,
            (*opts).path_separator,
            fmt_for(&(*opts), color),
        );
        (*out).push(if (*opts).null_sep { 0u8 } else { 58u8 });
    };
    (*out).push_u64(n);
    push_list_term(&mut (*out), &(*opts));
}

// apps/bgrep/output.blood:208
pub fn push_heading(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut fmt: Format,
    mut show_name: bool,
    mut gap: HeadingGap,
) -> () {
    if let HeadingGap::AfterFile = (gap) {
        (*out).push(fmt.term);
    };
    if show_name {
        push_path_styled(&mut (*out), path, fmt);
        if fmt.null_sep {
            (*out).push(0u8);
        } else {
            if fmt.crlf {
                (*out).push(13u8);
            };
            (*out).push(fmt.term);
        };
    };
}

// apps/bgrep/output.blood:223
pub fn json_data(mut out: &mut Bytes, mut data: &[u8]) -> () {
    if std_bytes_is_valid_utf8(data) {
        (*out).reserve((data.len() + 12));
        (*out).extend_from_slice(("{\"text\":").as_bytes());
        std_json_push_str_bytes(&mut (*out), data);
        (*out).push(125u8);
    } else {
        (*out).extend_from_slice(("{\"bytes\":\"").as_bytes());
        let mut b64: String = "".to_owned();
        std_enc_push_base64(&mut (b64), data, data.len(), std_enc_Base64::Standard);
        (*out).extend_from_slice((b64).as_bytes());
        (*out).extend_from_slice(("\"}").as_bytes());
    };
}

// apps/bgrep/output.blood:243
pub fn stream_json_data(mut sink: &mut Bytes, mut data: &[u8]) -> Result<usize, Errno> {
    Ok({
        if (data.len() < 4096) {
            let mut before: usize = (*sink).len();
            json_data(&mut (*sink), data);
            return Ok(((*sink).len() - before));
        };
        if std_bytes_is_valid_utf8(data) {
            let mut n: usize = 0;
            (*sink).extend_from_slice(("{\"text\":\"").as_bytes());
            n += 9;
            (*sink).reserve((OUT_CHUNK + 64));
            let mut i: usize = 0;
            while (i < data.len()) {
                let mut esc: usize = std_json_find_escape(data, i);
                if (esc > i) {
                    let mut run: &[u8] = (&(data)[i..esc]);
                    (write_bytes(&mut (*sink), run))?;
                    n += run.len();
                };
                if (esc >= data.len()) {
                    break;
                };
                if ((data)[esc] == 0u8) {
                    let mut j: usize = esc;
                    while (j < data.len()) && ((data)[j] == 0u8) {
                        (*sink).extend_from_slice(("\\u0000").as_bytes());
                        n += 6;
                        j += 1;
                        if ((*sink).len() >= OUT_CHUNK) {
                            (flush(&mut (*sink)))?;
                        };
                    }
                    i = j;
                    continue;
                };
                let mut eb: usize = (*sink).len();
                std_json_push_escape_byte(&mut (*sink), (data)[esc]);
                n += ((*sink).len() - eb);
                if ((*sink).len() >= OUT_CHUNK) {
                    (flush(&mut (*sink)))?;
                };
                i = (esc + 1);
            }
            (*sink).extend_from_slice(("\"}").as_bytes());
            n += 2;
            if ((*sink).len() >= OUT_CHUNK) {
                (flush(&mut (*sink)))?;
            };
            return Ok(n);
        };
        let mut n: usize = 0;
        (*sink).extend_from_slice(("{\"bytes\":\"").as_bytes());
        n += 10;
        let mut at: usize = 0;
        while (at < data.len()) {
            let mut take: usize = if ((data.len() - at) > 49152usize) {
                49152usize
            } else {
                (data.len() - at)
            };
            let mut b64: String = "".to_owned();
            std_enc_push_base64(
                &mut (b64),
                (&(data)[at..(at + take)]),
                take,
                std_enc_Base64::Standard,
            );
            (*sink).extend_from_slice((b64).as_bytes());
            n += b64.len();
            at += take;
            if ((*sink).len() >= OUT_CHUNK) {
                (flush(&mut (*sink)))?;
            };
        }
        (*sink).extend_from_slice(("\"}").as_bytes());
        n += 2;
        if ((*sink).len() >= OUT_CHUNK) {
            (flush(&mut (*sink)))?;
        };
        n
    })
}

// apps/bgrep/output.blood:311
pub fn stream_json_line_record(
    mut sink: &mut Bytes,
    mut path: &[u8],
    mut show_line: bool,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut replace: &Option<String>,
    mut e: &Engine,
) -> Result<usize, Errno> {
    Ok({
        let mut emitted: usize = 0;
        let mut b0: usize = (*sink).len();
        (*sink).extend_from_slice(("{\"type\":\"match\",\"data\":{\"path\":").as_bytes());
        json_data(&mut (*sink), path);
        (*sink).extend_from_slice((",\"lines\":").as_bytes());
        emitted += ((*sink).len() - b0);
        emitted += (stream_json_data(&mut (*sink), text))?;
        let mut b1: usize = (*sink).len();
        (*sink).extend_from_slice((",\"line_number\":").as_bytes());
        if show_line {
            push_num(&mut (*sink), number);
        } else {
            (*sink).extend_from_slice(("null").as_bytes());
        };
        (*sink).extend_from_slice((",\"absolute_offset\":").as_bytes());
        push_num(&mut (*sink), offset);
        (*sink).extend_from_slice((",\"submatches\":[").as_bytes());
        emitted += ((*sink).len() - b1);
        let mut body: &[u8] = (&(text)[0..line_body_len(text)]);
        let mut caps: Vec<rx_Captures> = match (*replace).clone() {
            Some(tpl) => {
                if (subs.len() > 0) {
                    line_captures_for(body, &(tpl), &(*e))
                } else {
                    Vec::<rx_Captures>::new()
                }
            }
            None => Vec::<rx_Captures>::new(),
        };
        let mut rep: Bytes = Vec::<u8>::new();
        let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
            pos: 0,
            has_last_ne: false,
            last_ne_end: 0,
        };
        for k in 0..subs.len() {
            let mut sm: Submatch = (subs)[k];
            let mut bk: usize = (*sink).len();
            if (k > 0) {
                (*sink).push(b',');
            };
            (*sink).extend_from_slice(("{\"match\":").as_bytes());
            emitted += ((*sink).len() - bk);
            emitted += (stream_json_data(&mut (*sink), &(&(text)[sm.start..sm.end])))?;
            if let Some(tpl) = ((*replace).clone()) {
                (rep).clear();
                push_expanded_match_cur(
                    &mut (rep),
                    body,
                    sm,
                    k,
                    &(caps),
                    &(tpl),
                    &(*e),
                    &mut (pcre_cur),
                );
                let mut br: usize = (*sink).len();
                (*sink).extend_from_slice((",\"replacement\":").as_bytes());
                emitted += ((*sink).len() - br);
                emitted += (stream_json_data(&mut (*sink), &((rep).as_slice())))?;
            };
            let mut be: usize = (*sink).len();
            (*sink).extend_from_slice((",\"start\":").as_bytes());
            push_num(&mut (*sink), sm.start);
            (*sink).extend_from_slice((",\"end\":").as_bytes());
            push_num(&mut (*sink), sm.end);
            (*sink).push(125u8);
            emitted += ((*sink).len() - be);
            if ((*sink).len() >= OUT_CHUNK) {
                (flush(&mut (*sink)))?;
            };
        }
        let mut bf: usize = (*sink).len();
        (*sink).extend_from_slice(("]}}\n").as_bytes());
        emitted += ((*sink).len() - bf);
        if ((*sink).len() >= OUT_CHUNK) {
            (flush(&mut (*sink)))?;
        };
        emitted
    })
}

// apps/bgrep/output.blood:366
pub fn push_binary_notice(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut fmt: Format,
    mut notice: BinaryNotice,
    mut at: usize,
) -> () {
    if fmt.show_path {
        push_path_styled(&mut (*out), path, fmt);
        (*out).extend_from_slice((": ").as_bytes());
    };
    match notice {
BinaryNotice::StoppedAfterMatch=>{((*out)).extend_from_slice(("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset ").as_bytes())},
BinaryNotice::Matches=>{((*out)).extend_from_slice(("binary file matches (found \"\\0\" byte around offset ").as_bytes())}
};
    (*out).push_u64(at);
    (*out).extend_from_slice((")\n").as_bytes());
}

// apps/bgrep/output.blood:382
#[inline]
pub fn json_path(mut path: &[u8], mut _opts: &Options) -> Bytes {
    path_bytes(path)
}

// apps/bgrep/output.blood:386
pub fn shown_path_bytes_in(
    mut flavor: std_path_PathFlavor,
    mut path: &[u8],
    mut sep: Option<u8>,
) -> Bytes {
    let Some(s) = (sep) else {
        return path_bytes(path);
    };
    let mut out: Bytes = Vec::<u8>::with_capacity((path.len() + 8));
    let mut run_start: usize = 0;
    for k in 0..path.len() {
        if std_path_is_sep_in(flavor, (path)[k]) {
            if (k > run_start) {
                (out).extend_from_slice(&(&(path)[run_start..k]));
            };
            (out).push(s);
            run_start = (k + 1);
        };
    }
    if (run_start < path.len()) {
        (out).extend_from_slice(&(&(path)[run_start..path.len()]));
    };
    out.clone()
}

// apps/bgrep/output.blood:401
pub fn shown_path_bytes(mut path: &[u8], mut sep: Option<u8>) -> Bytes {
    shown_path_bytes_in(std_path_host_flavor(), path, sep)
}

// apps/bgrep/output.blood:406
pub fn shown_path_in(
    mut flavor: std_path_PathFlavor,
    mut path: &[u8],
    mut sep: Option<u8>,
) -> String {
    let mut b: Bytes = shown_path_bytes_in(flavor, path, sep);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/output.blood:413
pub fn push_path_display(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut sep: Option<u8>,
    mut fmt: Format,
) -> () {
    match sep {
        None => push_path_styled(&mut (*out), path, fmt),
        Some(_) => {
            let mut shown: Bytes = shown_path_bytes(path, sep);
            push_path_styled(&mut (*out), &((shown).as_slice()), fmt);
        }
    };
}

// apps/bgrep/output.blood:425
pub fn push_heading_display(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut sep: Option<u8>,
    mut fmt: Format,
    mut show_name: bool,
    mut gap: HeadingGap,
) -> () {
    match sep {
        None => push_heading(&mut (*out), path, fmt, show_name, gap),
        Some(_) => {
            let mut shown: Bytes = shown_path_bytes(path, sep);
            push_heading(&mut (*out), &((shown).as_slice()), fmt, show_name, gap);
        }
    };
}

// apps/bgrep/output.blood:439
pub fn push_osc8_url_byte(mut out: &mut Bytes, mut b: u8) -> () {
    if ((((((((((b >= b'0') && (b <= b'9')) || ((b >= b'A') && (b <= b'Z')))
        || ((b >= b'a') && (b <= b'z')))
        || (b == b'/'))
        || (b == b':'))
        || (b == b'-'))
        || (b == b'.'))
        || (b == b'_'))
        || (b == b'~'))
    {
        (*out).push(b);
    } else if (b == b'\\') && (std_os_target_os() == 2u8) {
        (*out).push(b'/');
    } else {
        (*out).push(b'%');
        (*out).push(std_enc_hex_digit_upper(((b >> 4) as usize) as u8));
        (*out).push(std_enc_hex_digit_upper((b as usize) as u8));
    };
}

// apps/bgrep/output.blood:454
pub fn push_path_styled(mut out: &mut Bytes, mut path: &[u8], mut fmt: Format) -> () {
    let mut link: bool = (fmt.color && (matches!(fmt.hyperlink, HyperlinkFormat::Default)));
    if link {
        (*out).extend_from_slice(("\x1b]8;;file://").as_bytes());
        for i in 0..path.len() {
            push_osc8_url_byte(&mut (*out), (path)[i]);
        }
        (*out).extend_from_slice(("\x1b\\").as_bytes());
    };
    if fmt.color {
        push_color_open(&mut (*out), fmt.colors.path);
    };
    (*out).extend_from_slice(path);
    if fmt.color {
        (*out).extend_from_slice((ANSI_RESET).as_bytes());
    };
    if link {
        (*out).extend_from_slice(("\x1b]8;;\x1b\\").as_bytes());
    };
}

// apps/bgrep/output.blood:471
#[inline]
pub fn push_match_prefix(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut number: usize,
    mut col: Option<usize>,
    mut offset: usize,
    mut field_sep: &str,
    mut fmt: Format,
) -> () {
    push_prefix_at(
        &mut (*out),
        path,
        number,
        col,
        offset,
        LineKind::Match,
        field_sep,
        field_sep,
        fmt,
    );
}

// apps/bgrep/output.blood:476
pub fn push_prefix_at(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut number: usize,
    mut col: Option<usize>,
    mut offset: usize,
    mut kind: LineKind,
    mut field_sep: &str,
    mut ctx_sep: &str,
    mut fmt: Format,
) -> () {
    let mut sep: String = if let LineKind::Match = (kind) {
        field_sep.to_owned()
    } else {
        ctx_sep.to_owned()
    };
    if fmt.show_path {
        push_path_styled(&mut (*out), path, fmt);
        if fmt.null_sep {
            (*out).push(0u8);
        } else {
            (*out).extend_from_slice((sep).as_bytes());
        };
    };
    if fmt.show_line {
        if fmt.color {
            push_color_open(&mut (*out), fmt.colors.line);
        };
        (*out).push_u64(number);
        if fmt.color {
            (*out).extend_from_slice((ANSI_RESET).as_bytes());
        };
        (*out).extend_from_slice((sep).as_bytes());
    };
    if fmt.show_col {
        if let Some(c) = (col) {
            if fmt.color {
                push_color_open(&mut (*out), fmt.colors.column);
            };
            (*out).push_u64(c);
            if fmt.color {
                (*out).extend_from_slice((ANSI_RESET).as_bytes());
            };
            (*out).extend_from_slice((sep).as_bytes());
        };
    };
    if fmt.show_offset {
        if fmt.color {
            push_color_open(&mut (*out), fmt.colors.column);
        };
        (*out).push_u64(offset);
        if fmt.color {
            (*out).extend_from_slice((ANSI_RESET).as_bytes());
        };
        (*out).extend_from_slice((sep).as_bytes());
    };
}
