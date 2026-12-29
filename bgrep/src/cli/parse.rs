// Ported from apps/bgrep/cli/parse.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/cli/parse.blood:6
pub fn head_of(mut text: &str) -> String {
    let mut body: String = if (text).starts_with("error: ") {
        (&(text)[7..(*text).len()]).to_owned()
    } else {
        (text).to_owned()
    };
    body.split_once("\n\n")
        .map_or(body.as_str(), |x| x.0)
        .to_owned()
}

// apps/bgrep/cli/parse.blood:13
pub fn cli_spec() -> cli_Spec {
    cli_with_version(cli_describe("bgrep".to_owned()), VERSION_TEXT)
}

// apps/bgrep/cli/parse.blood:18
pub fn short_flag_takes_value(mut spec: &cli_Spec, mut b: u8) -> bool {
    let mut tok: [u8; 2] = [b'-', b];
    (cli_next_value_words_bytes((*spec).clone(), tok) > 0usize)
}

// apps/bgrep/cli/parse.blood:24
pub fn long_flag_takes_value(mut spec: &cli_Spec, mut a: &[u8]) -> bool {
    (cli_next_value_words_bytes((*spec).clone(), a) > 0usize)
}

// apps/bgrep/cli/parse.blood:31
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum TextNeed {
    Normal,
    Pattern,
    Replacement,
    FlagValue,
    Skip,
}

// apps/bgrep/cli/parse.blood:33
pub fn pattern_utf8_fault() -> Fault {
    Fault::Usage {
        msg: "bgrep: pattern given is not valid UTF-8".to_owned(),
    }
}

// apps/bgrep/cli/parse.blood:37
pub fn replacement_utf8_fault() -> Fault {
    Fault::Usage {
        msg: "bgrep: error parsing flag -r: replacement value is not valid UTF-8".to_owned(),
    }
}

// apps/bgrep/cli/parse.blood:41
pub fn bad_utf8_arg_fault(mut arg_no: usize, mut base_off: usize, mut seg: &[u8]) -> Option<Fault> {
    match (|| -> Result<_, Malformed> {
        Ok({
            (std_bytes_validate_utf8(&(seg)))?;
            None
        })
    })() {
        Ok(value) => value,
        Err(Malformed { at: at }) => {
            let mut bad: u8 = if (at < seg.len()) { (seg)[at] } else { 0u8 };
            let mut err: cli_Utf8Error = cli_Utf8Error {
                index: arg_no,
                at: (base_off + at),
                byte: bad,
            };
            Some(Fault::Usage {
                msg: format!("bgrep: {}", (err).message()),
            })
        }
    }
}

// apps/bgrep/cli/parse.blood:54
pub fn long_flag_is_raw_or_glob(mut name: &str) -> bool {
    (((((name == "--file") || (name == "--ignore-file")) || (name == "--glob"))
        || (name == "--glob-not"))
        || (name == "--iglob"))
}

// apps/bgrep/cli/parse.blood:58
pub fn short_flag_is_raw_or_glob(mut c: u8) -> bool {
    (((c == b'f') || (c == b'g')) || (c == b'G'))
}

// apps/bgrep/cli/parse.blood:65
pub fn raw_ascii(mut b: &[u8]) -> String {
    let mut k: usize = 0;
    while (k < b.len()) {
        if ((b)[k] >= 0x80u8) {
            return "".to_owned();
        };
        k += 1;
    }
    String::from_utf8_lossy(b).into_owned()
}

// apps/bgrep/cli/parse.blood:74
pub fn long_flag_is_raw_path(mut name: &str) -> bool {
    ((name == "--file") || (name == "--ignore-file"))
}

// apps/bgrep/cli/parse.blood:78
pub fn check_argv_utf8_impl(
    mut raw: &[Bytes],
    mut check_globs: bool,
    mut target_os: u8,
) -> Result<(), Fault> {
    Ok({
        let mut spec: cli_Spec = cli_spec();
        let mut tokens: &[Bytes] = raw;
        let mut pattern_flag: bool = false;
        let mut files_mode: bool = false;
        let mut info_flag: bool = false;
        let mut skip_next: bool = false;
        let mut after_dashdash: bool = false;
        for b in (tokens).iter().cloned() {
            let mut bytes: &[u8] = (b).as_slice();
            if skip_next {
                skip_next = false;
            } else if !(after_dashdash) {
                if (bytes.len() == 2) && ((bytes)[0] == b'-') && ((bytes)[1] == b'-') {
                    after_dashdash = true;
                } else if (bytes.len() >= 3) && ((bytes)[0] == b'-') && ((bytes)[1] == b'-') {
                    let mut eq: usize = std_bytes_find_byte(&(bytes), 0, bytes.len(), b'=');
                    let mut name: String = raw_ascii(&(&(bytes)[0..eq]));
                    if ((name == "--regexp") || (name == "--file")) {
                        pattern_flag = true;
                        if (eq >= bytes.len()) {
                            skip_next = true;
                        };
                    } else if (name == "--files") {
                        files_mode = true;
                    } else if (((name == "--help") || (name == "--version"))
                        || (name == "--type-list"))
                    {
                        info_flag = true;
                    } else if (eq >= bytes.len())
                        && long_flag_takes_value(&(spec), &(&(bytes)[0..eq]))
                    {
                        skip_next = true;
                    };
                } else if (bytes.len() >= 2) && ((bytes)[0] == b'-') {
                    let mut k: usize = 1;
                    while (k < bytes.len()) {
                        let mut c: u8 = (bytes)[k];
                        if (c >= 0x80u8) {
                            break;
                        };
                        if ((c == b'h') || (c == b'V')) {
                            info_flag = true;
                        };
                        if ((c == b'e') || (c == b'f')) {
                            pattern_flag = true;
                            if ((k + 1) == bytes.len()) {
                                skip_next = true;
                            };
                            break;
                        };
                        if short_flag_takes_value(&(spec), c) {
                            if ((k + 1) == bytes.len()) {
                                skip_next = true;
                            };
                            break;
                        };
                        k += 1;
                    }
                };
            };
        }
        let mut need: TextNeed = TextNeed::Normal;
        let mut positional_done: bool = false;
        let mut after_dashdash: bool = false;
        let mut strict_all: bool = (target_os == 2u8);
        let mut idx: usize = 0;
        while (idx < tokens.len()) {
            let mut arg_no: usize = (idx + 1);
            let mut bytes: &[u8] = ((tokens)[idx]).as_slice();
            idx += 1;
            if let TextNeed::Pattern = (need) {
                if !(std_bytes_is_valid_utf8(bytes)) {
                    return Err(pattern_utf8_fault());
                };
                need = TextNeed::Normal;
                continue;
            };
            if let TextNeed::Replacement = (need) {
                if !(std_bytes_is_valid_utf8(bytes)) {
                    return Err(replacement_utf8_fault());
                };
                need = TextNeed::Normal;
                continue;
            };
            if let TextNeed::FlagValue = (need) {
                if let Some(err) = (bad_utf8_arg_fault(arg_no, 0, bytes)) {
                    return Err(err.clone());
                };
                need = TextNeed::Normal;
                continue;
            };
            if let TextNeed::Skip = (need) {
                if strict_all {
                    if let Some(err) = (bad_utf8_arg_fault(arg_no, 0, bytes)) {
                        return Err(err.clone());
                    };
                };
                need = TextNeed::Normal;
                continue;
            };
            if after_dashdash {
                if !(positional_done) {
                    positional_done = true;
                    if !(pattern_flag) && !(files_mode) && !(std_bytes_is_valid_utf8(bytes)) {
                        return Err(pattern_utf8_fault());
                    };
                };
                if strict_all {
                    if let Some(err) = (bad_utf8_arg_fault(arg_no, 0, bytes)) {
                        return Err(err.clone());
                    };
                };
                continue;
            };
            if (bytes.len() == 2) && ((bytes)[0] == b'-') && ((bytes)[1] == b'-') {
                after_dashdash = true;
                continue;
            };
            if (bytes.len() >= 3) && ((bytes)[0] == b'-') && ((bytes)[1] == b'-') {
                let mut eq: usize = std_bytes_find_byte(&(bytes), 0, bytes.len(), b'=');
                let mut has_eq: bool = (eq < bytes.len());
                if let Some(err) = (bad_utf8_arg_fault(arg_no, 0, &(&(bytes)[0..eq]))) {
                    return Err(err.clone());
                };
                let mut name: String = raw_ascii(&(&(bytes)[0..eq]));
                if (name == "--regexp") {
                    if has_eq {
                        let mut seg: &[u8] = (&(bytes)[(eq + 1)..bytes.len()]);
                        if !(std_bytes_is_valid_utf8(seg)) {
                            return Err(pattern_utf8_fault());
                        };
                    } else {
                        need = TextNeed::Pattern;
                    };
                } else if (name == "--replace") {
                    if has_eq {
                        let mut seg: &[u8] = (&(bytes)[(eq + 1)..bytes.len()]);
                        if !(std_bytes_is_valid_utf8(seg)) {
                            return Err(replacement_utf8_fault());
                        };
                    } else {
                        need = TextNeed::Replacement;
                    };
                } else if (long_flag_is_raw_path(&(name))
                    || (!(check_globs) && long_flag_is_raw_or_glob(&(name))))
                {
                    if has_eq {
                        if strict_all {
                            if let Some(err) = (bad_utf8_arg_fault(
                                arg_no,
                                (eq + 1),
                                &(&(bytes)[(eq + 1)..bytes.len()]),
                            )) {
                                return Err(err.clone());
                            };
                        };
                    } else {
                        need = TextNeed::Skip;
                    };
                } else if long_flag_takes_value(&(spec), &(&(bytes)[0..eq])) {
                    if has_eq {
                        if let Some(err) = (bad_utf8_arg_fault(
                            arg_no,
                            (eq + 1),
                            &(&(bytes)[(eq + 1)..bytes.len()]),
                        )) {
                            return Err(err.clone());
                        };
                    } else {
                        need = TextNeed::FlagValue;
                    };
                } else if has_eq {
                    if let Some(err) =
                        (bad_utf8_arg_fault(arg_no, (eq + 1), &(&(bytes)[(eq + 1)..bytes.len()])))
                    {
                        return Err(err.clone());
                    };
                };
            } else if (bytes.len() >= 2) && ((bytes)[0] == b'-') {
                let mut k: usize = 1;
                let mut value_at: usize = bytes.len();
                let mut not_flag: bool = false;
                while (k < bytes.len()) {
                    let mut c: u8 = (bytes)[k];
                    if (c >= 0x80u8) {
                        not_flag = true;
                        break;
                    };
                    if short_flag_takes_value(&(spec), c) {
                        value_at = k;
                        break;
                    };
                    k += 1;
                }
                if (value_at < bytes.len()) {
                    let mut c: u8 = (bytes)[value_at];
                    let mut kind: TextNeed = if (c == b'e') {
                        TextNeed::Pattern
                    } else if (c == b'r') {
                        TextNeed::Replacement
                    } else if ((c == b'f') || (!(check_globs) && short_flag_is_raw_or_glob(c))) {
                        TextNeed::Skip
                    } else {
                        TextNeed::FlagValue
                    };
                    if ((value_at + 1) < bytes.len()) {
                        let mut start: usize = (value_at + 1);
                        if ((bytes)[start] == b'=') {
                            start += 1;
                        };
                        let mut seg: &[u8] = (&(bytes)[start..bytes.len()]);
                        if let TextNeed::Pattern = (kind)
                            && !(std_bytes_is_valid_utf8(seg))
                        {
                            return Err(pattern_utf8_fault());
                        };
                        if let TextNeed::Replacement = (kind)
                            && !(std_bytes_is_valid_utf8(seg))
                        {
                            return Err(replacement_utf8_fault());
                        };
                        if ((matches!(kind, TextNeed::FlagValue)) || strict_all) {
                            if let Some(err) = (bad_utf8_arg_fault(arg_no, start, seg)) {
                                return Err(err.clone());
                            };
                        };
                    } else {
                        need = kind;
                    };
                } else if not_flag {
                    if !(check_globs)
                        && !(info_flag)
                        && !(positional_done)
                        && !(pattern_flag)
                        && !(files_mode)
                    {
                        positional_done = true;
                        return Err(pattern_utf8_fault());
                    };
                    if let Some(err) = (bad_utf8_arg_fault(arg_no, 0, bytes)) {
                        return Err(err.clone());
                    };
                };
            } else {
                if !(positional_done) {
                    positional_done = true;
                    if !(pattern_flag) && !(files_mode) && !(std_bytes_is_valid_utf8(bytes)) {
                        return Err(pattern_utf8_fault());
                    };
                };
                if strict_all {
                    if let Some(err) = (bad_utf8_arg_fault(arg_no, 0, bytes)) {
                        return Err(err.clone());
                    };
                };
            };
        }
    })
}

// apps/bgrep/cli/parse.blood:270
pub fn check_argv_utf8(mut raw: &[Bytes]) -> Result<(), Fault> {
    Ok({
        (check_argv_utf8_impl(&(raw), false, 0u8))?;
    })
}

// apps/bgrep/cli/parse.blood:274
pub fn check_argv_utf8_cli(mut raw: &[Bytes], mut target_os: u8) -> Result<(), Fault> {
    Ok({
        (check_argv_utf8_impl(&(raw), true, target_os))?;
    })
}

// apps/bgrep/cli/parse.blood:279
pub fn roots_from_text(mut words: &[String]) -> Vec<Bytes> {
    let mut out: Vec<Bytes> = Vec::<Bytes>::with_capacity(words.len());
    for w in (words).iter().cloned() {
        let mut b: Bytes = Vec::<u8>::with_capacity(w.len());
        (b).extend_from_slice((w).as_bytes());
        (out).push(b.clone());
    }
    out.clone()
}

// apps/bgrep/cli/parse.blood:291
pub fn parse_config_bytes(mut raw: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut lo: usize =
        if (raw.len() >= 3) && ((raw)[0] == 0xEFu8) && ((raw)[1] == 0xBBu8) && ((raw)[2] == 0xBFu8)
        {
            3
        } else {
            0
        };
    while (lo < raw.len()) {
        let mut nl: usize = std_bytes_find_byte(&(raw), lo, raw.len(), b'\n');
        let mut line: String = (String::from_utf8_lossy(&(&(raw)[lo..nl])).into_owned())
            .trim()
            .to_owned();
        if (line.len() > 0) && ((line).as_bytes()[0] != b'#') {
            (out).push(line.to_owned());
        };
        if (nl >= raw.len()) {
            break;
        };
        lo = (nl + 1);
    }
    out.clone()
}

// apps/bgrep/cli/parse.blood:306
pub fn resolve_config_env() -> Option<(String, String)> {
    if let Some(p) = (std_sys_Env_var("BGREP_CONFIG_PATH"))
        && (p.len() > 0)
    {
        return Some(("BGREP_CONFIG_PATH".to_owned(), p));
    };
    if let Some(p) = (std_sys_Env_var("RIPGREP_CONFIG_PATH"))
        && (p.len() > 0)
    {
        return Some(("RIPGREP_CONFIG_PATH".to_owned(), p));
    };
    None
}

// apps/bgrep/cli/parse.blood:316
pub fn argv_has_no_config_bytes(mut raw_argv: &[Bytes]) -> bool {
    let mut spec: cli_Spec = cli_spec();
    let mut skip_next: bool = false;
    for b in (raw_argv).iter().cloned() {
        let mut a: &[u8] = (b).as_slice();
        if skip_next {
            skip_next = false;
            continue;
        };
        if (a.len() == 2) && ((a)[0] == b'-') && ((a)[1] == b'-') {
            break;
        };
        if std_bytes_eq(a, b"--no-config") {
            return true;
        };
        if (a.len() >= 3) && ((a)[0] == b'-') && ((a)[1] == b'-') {
            let mut eq: usize = std_bytes_find_byte(&(a), 0, a.len(), b'=');
            if (eq >= a.len()) && long_flag_takes_value(&(spec), a) {
                skip_next = true;
            };
        } else if (a.len() >= 2) && ((a)[0] == b'-') {
            for k in 1..a.len() {
                if ((a)[k] >= 0x80u8) {
                    break;
                };
                if short_flag_takes_value(&(spec), (a)[k]) {
                    skip_next = ((k + 1) == a.len());
                    break;
                };
            }
        };
    }
    false
}

// apps/bgrep/cli/parse.blood:340
pub fn clone_raw_argv(mut raw_argv: &[Bytes]) -> Vec<Bytes> {
    let mut out: Vec<Bytes> = Vec::<Bytes>::with_capacity(raw_argv.len());
    for b in (raw_argv).iter().cloned() {
        (out).push((b).clone());
    }
    out.clone()
}

// apps/bgrep/cli/parse.blood:346
pub fn normalize_short_eq_bytes(mut raw_argv: &[Bytes]) -> Vec<Bytes> {
    let mut spec: cli_Spec = cli_spec();
    let mut out: Vec<Bytes> = Vec::<Bytes>::with_capacity(raw_argv.len());
    let mut skip_next: bool = false;
    let mut i: usize = 0;
    while (i < raw_argv.len()) {
        let mut item: Bytes = ((raw_argv)[i]).clone();
        let mut a: &[u8] = (item).as_slice();
        i += 1;
        if skip_next {
            skip_next = false;
            (out).push(item.clone());
            continue;
        };
        if (a.len() == 2) && ((a)[0] == b'-') && ((a)[1] == b'-') {
            (out).push(item.clone());
            while (i < raw_argv.len()) {
                (out).push(((raw_argv)[i]).clone());
                i += 1;
            }
            break;
        };
        if (a.len() >= 2) && ((a)[0] == b'-') && ((a)[1] == b'-') {
            let mut eq: usize = std_bytes_find_byte(&(a), 0, a.len(), b'=');
            if (eq >= a.len()) && long_flag_takes_value(&(spec), a) {
                skip_next = true;
            };
            (out).push(item.clone());
            continue;
        };
        let mut at: usize = a.len();
        if (a.len() >= 2) && ((a)[0] == b'-') {
            let mut k: usize = 1;
            while (k < a.len()) {
                if ((a)[k] >= 0x80u8) {
                    break;
                };
                if short_flag_takes_value(&(spec), (a)[k]) {
                    at = k;
                    if ((k + 1) == a.len()) {
                        skip_next = true;
                    };
                    break;
                };
                k += 1;
            }
        };
        if (((at + 1) >= a.len()) || ((a)[(at + 1)] != b'=')) {
            (out).push(item.clone());
        } else {
            (out).push(path_bytes(&(&(a)[0..(at + 1)])));
            (out).push(path_bytes(&(&(a)[(at + 2)..a.len()])));
        };
    }
    out.clone()
}

// apps/bgrep/cli/parse.blood:394
pub fn flag_label_for_bytes(
    mut raw_argv: &[Bytes],
    mut long_flag: &str,
    mut short_flag: &str,
) -> String {
    let mut i: usize = raw_argv.len();
    while (i > 0) {
        i -= 1;
        let mut a: String = raw_ascii(&(((raw_argv)[i]).as_slice()));
        if ((a == long_flag) || (a).starts_with(&(format!("{}=", long_flag)))) {
            return (long_flag).to_owned();
        };
        if ((*short_flag).len() > 0)
            && (a.len() >= 2)
            && ((a).as_bytes()[0] == b'-')
            && ((a).as_bytes()[1] != b'-')
            && (a).contains(&(&(short_flag)[1..(*short_flag).len()]))
        {
            return (short_flag).to_owned();
        };
    }
    (long_flag).to_owned()
}

// apps/bgrep/cli/parse.blood:407
pub fn map_cli_usage_bytes(mut raw_argv: &[Bytes], mut u: &cli_Usage) -> Fault {
    match (*u).kind {
        UsageKind::Completion => Fault::Help,
        UsageKind::Help => Fault::Help,
        UsageKind::Version => Fault::Version,
        UsageKind::Error => {
            let mut msg: String = head_of(&((*u).message));
            if (msg).starts_with("unexpected argument '") && (msg).ends_with("' found") {
                let mut tok: String = (msg)[21..(msg.len() - 7)].to_owned();
                return usage_err(format!("bgrep: unrecognized flag '{}'", tok));
            };
            if (msg).starts_with("a value is required for '") && (raw_argv.len() > 0) {
                let mut last: String =
                    (std_path_OsPath_from_bytes(((raw_argv)[(raw_argv.len() - 1)]).as_slice()))
                        .display_safe();
                let mut tok: String = if (last).starts_with("--") {
                    (last).to_owned()
                } else if (last.len() >= 2) {
                    format!("-{}", (&(last)[(last.len() - 1)..last.len()]))
                } else {
                    (last).to_owned()
                };
                return usage_err(format!("bgrep: flag '{}' requires a value", tok));
            };
            usage_err(format!("bgrep: {}", msg))
        }
    }
}

// apps/bgrep/cli/parse.blood:428
pub fn expand_config_argv_bytes(mut raw_argv: &[Bytes]) -> Vec<Bytes> {
    if argv_has_no_config_bytes(&(raw_argv)) {
        return clone_raw_argv(&(raw_argv));
    };
    let Some((var_name, path)) = (resolve_config_env()) else {
        return clone_raw_argv(&(raw_argv));
    };
    let mut raw: Bytes = Vec::<u8>::with_capacity(512);
    let mut ok: bool = match (|| -> Result<_, IoError> {
        Ok({
            (std_sys_Fs_read_into(&(path), &mut (raw)))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(IoError { kind: kind, .. }) => {
            std_sys_Stdio_eprintln(format!(
                "bgrep: failed to read the file specified in {}: {}: {}",
                var_name, path, kind
            ));
            false
        }
    };
    if !(ok) {
        return clone_raw_argv(&(raw_argv));
    };
    let mut cfg_words: Vec<String> = parse_config_bytes(&((raw).as_slice()));
    let mut out: Vec<Bytes> = roots_from_text(&((cfg_words).as_slice()));
    (out).reserve(raw_argv.len());
    for b in (raw_argv).iter().cloned() {
        (out).push((b).clone());
    }
    out.clone()
}

// apps/bgrep/cli/parse.blood:446
pub fn format_type_list_for_argv_bytes(mut raw_argv: &[Bytes]) -> String {
    let mut normalized: Vec<Bytes> = normalize_short_eq_bytes(&(raw_argv));
    let mut spec: cli_Spec = cli_spec();
    let mut m_opt: Option<cli_Matches> = match (|| -> Result<_, cli_Usage> {
        Ok({ Some((cli_matches_bytes(spec.clone(), (normalized).as_slice()))?) })
    })() {
        Ok(value) => value,
        Err(_) => None,
    };
    let mut m: cli_Matches = match m_opt.clone() {
        Some(v) => v.clone(),
        None => return format_type_list(),
    };
    let mut customized: bool = 'done: {
        for h in (m.hits).iter().cloned() {
            let mut f = (m.spec).field(h.arg);
            if ((f == "type_add") || (f == "type_clear")) {
                break 'done true;
            };
        }
        { false }
    };
    if !(customized) {
        return format_type_list();
    };
    let mut defs: Vec<TypeDef> = type_defs_builtin();
    for h in (m.hits).iter().cloned() {
        let mut f = (m.spec).field(h.arg);
        if let Some(val) = (h.text) {
            if (f == "type_add") {
                let _ = match (|| -> Result<_, Fault> {
                    Ok({
                        (type_defs_add(&mut (defs), &(val)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(Fault::Usage { .. }) => false,
                    Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
                };
            } else if (f == "type_clear") {
                type_defs_clear(&mut (defs), &(val));
            };
        };
    }
    format_type_list_from(&((defs).as_slice()))
}

// apps/bgrep/cli/parse.blood:468
pub fn parse_argv_bytes(mut raw_argv: &[Bytes]) -> Result<Options, Fault> {
    Ok({
        let mut normalized: Vec<Bytes> = normalize_short_eq_bytes(&(raw_argv));
        let mut spec: cli_Spec = cli_spec();
        let mut m: cli_Matches = match (|| -> Result<_, _> {
            Ok({ (cli_matches_bytes(spec.clone(), (normalized).as_slice()))? })
        })() {
            Ok(value) => value,
            Err(u) => return Err(map_cli_usage_bytes(&(raw_argv), &(u))),
        };
        let mut o: Options = Options_new();
        let mut case_mode: CaseMode = CaseMode::Sensitive;
        let mut unrestricted: usize = 0;
        let mut ctx_val: Option<usize> = None;
        let mut before_val: Option<usize> = None;
        let mut after_val: Option<usize> = None;
        let mut raw_pos: Vec<Bytes> = vec![];
        let mut want_type_list: bool = false;
        let mut defs_init: bool = false;
        let mut type_defs: Vec<TypeDef> = vec![];
        let mut type_ops_name: Vec<String> = vec![];
        let mut type_ops_inc: Vec<bool> = vec![];
        let mut glob_raw: Vec<String> = vec![];
        let mut glob_ci: Vec<bool> = vec![];
        for h in (m.hits).iter().cloned() {
            let mut f = (m.spec).field(h.arg);
            if (f == "type_list") {
                want_type_list = true;
            } else if (f == "no_encoding") {
                o.encoding = Encoding::Auto;
            } else if (f == "json") {
                o.json = true;
                o.mode = Mode::Lines;
            } else if (f == "files") {
                o.mode = Mode::Files;
                o.json = false;
            } else if (f == "count") {
                o.mode = Mode::Count;
                o.json = false;
            } else if (f == "count_matches") {
                o.mode = Mode::CountMatches;
                o.json = false;
            } else if (f == "include_zero") {
                o.include_zero = true;
            } else if (f == "no_include_zero") {
                o.include_zero = false;
            } else if (f == "sort_files") {
                o.sort_mode = SortMode::Path;
            } else if (f == "no_sort_files") {
                o.sort_mode = SortMode::None;
            } else if (f == "files_with_matches") {
                o.mode = Mode::List;
                o.json = false;
            } else if (f == "files_without_match") {
                o.mode = Mode::FilesWithoutMatch;
                o.json = false;
            } else if (f == "hidden") {
                o.hidden = true;
            } else if (f == "no_hidden") {
                o.hidden = false;
            } else if (f == "no_ignore") {
                o.no_ignore = true;
            } else if (f == "no_ignore_vcs") {
                o.no_ignore_vcs = true;
            } else if (f == "no_ignore_parent") {
                o.no_ignore_parent = true;
            } else if (f == "no_require_git") {
                o.no_require_git = true;
            } else if (f == "follow") {
                o.follow = true;
            } else if (f == "no_follow") {
                o.follow = false;
            } else if (f == "vimgrep") {
                o.vimgrep = true;
            } else if (f == "stats") {
                o.stats = true;
            } else if (f == "passthru") {
                o.passthru = true;
                before_val = None;
                after_val = None;
                ctx_val = None;
            } else if (f == "trim") {
                o.trim = true;
            } else if (f == "crlf") {
                o.crlf = true;
                o.null_data = false;
            } else if (f == "no_crlf") {
                o.crlf = false;
            } else if (f == "unrestricted") {
                unrestricted += 1;
                if (unrestricted == 1) {
                    o.no_ignore = true;
                } else if (unrestricted == 2) {
                    o.hidden = true;
                } else if (unrestricted == 3) {
                    o.binary = true;
                    o.text = false;
                };
            } else if (f == "ignore_case") {
                case_mode = CaseMode::Insensitive;
            } else if (f == "case_sensitive") {
                case_mode = CaseMode::Sensitive;
            } else if (f == "smart_case") {
                case_mode = CaseMode::Smart;
            } else if (f == "fixed_strings") {
                o.fixed = true;
            } else if (f == "multiline") {
                o.multiline = true;
            } else if (f == "no_multiline") {
                o.multiline = false;
            } else if (f == "multiline_dotall") {
                o.multiline_dotall = true;
            } else if (f == "no_multiline_dotall") {
                o.multiline_dotall = false;
            } else if (f == "pcre2") {
                o.engine = RegexEngine::Pcre2;
            } else if (f == "no_pcre2") {
                o.engine = RegexEngine::Default;
            } else if (f == "auto_hybrid_regex") {
                o.engine = RegexEngine::Auto;
            } else if (f == "text") {
                o.text = true;
                o.binary = false;
            } else if (f == "binary") {
                o.binary = true;
                o.text = false;
            } else if (f == "search_zip") {
                o.search_zip = true;
            } else if (f == "no_search_zip") {
                o.search_zip = false;
            } else if (f == "cache") {
                o.cache = Some(true);
            } else if (f == "no_cache") {
                o.cache = Some(false);
            } else if (f == "mmap") {
                o.mmap = MmapMode::Always;
            } else if (f == "no_mmap") {
                o.mmap = MmapMode::Never;
            } else if (f == "no_messages") {
                o.no_messages = true;
            } else if (f == "invert_match") {
                o.invert = true;
            } else if (f == "word_regexp") {
                o.word = true;
            } else if (f == "line_regexp") {
                o.line_regexp = true;
            } else if (f == "only_matching") {
                o.only_matching = true;
            } else if (f == "quiet") {
                o.quiet = true;
            } else if (f == "pretty") {
                o.color = std_sys_ColorMode::Always;
                o.heading = true;
                o.explicit_heading = true;
                o.line_number = true;
                o.explicit_line_number = true;
            } else if (f == "null_sep") {
                o.null_sep = true;
            } else if (f == "null_data") {
                o.null_data = true;
                o.crlf = false;
            } else if ((f == "no_unicode") || (f == "no_pcre2_unicode")) {
                o.no_unicode = true;
            } else if ((f == "unicode") || (f == "pcre2_unicode")) {
                o.no_unicode = false;
            } else if (f == "no_glob_case_insensitive") {
                o.no_glob_case_insensitive = true;
                o.glob_case_insensitive = false;
            } else if (f == "no_ignore_dot") {
                o.no_ignore_dot = true;
            } else if (f == "no_ignore_global") {
                o.no_ignore_global = true;
            } else if (f == "no_ignore_exclude") {
                o.no_ignore_exclude = true;
            } else if (f == "no_ignore_files") {
                o.no_ignore_files = true;
            } else if (f == "ignore_file_case_insensitive") {
                o.ignore_file_case_insensitive = true;
            } else if (f == "one_file_system") {
                o.one_file_system = true;
            } else if (f == "require_git") {
                o.no_require_git = false;
            } else if (f == "column") {
                o.column = true;
                o.explicit_column = true;
            } else if (f == "no_column") {
                o.column = false;
                o.explicit_column = true;
            } else if (f == "byte_offset") {
                o.byte_offset = true;
            } else if (f == "no_byte_offset") {
                o.byte_offset = false;
            } else if (f == "heading") {
                o.heading = true;
                o.explicit_heading = true;
            } else if (f == "no_heading") {
                o.heading = false;
                o.explicit_heading = true;
            } else if (f == "with_filename") {
                o.with_filename = true;
                o.explicit_filename = true;
            } else if (f == "no_filename") {
                o.with_filename = false;
                o.explicit_filename = true;
            } else if (f == "line_number") {
                o.line_number = true;
                o.explicit_line_number = true;
            } else if (f == "no_line_number") {
                o.line_number = false;
                o.explicit_line_number = true;
            } else if (f == "no_context_separator") {
                o.context_separator = None;
            } else if (f == "glob_case_insensitive") {
                o.glob_case_insensitive = true;
                o.no_glob_case_insensitive = false;
            } else if (f == "max_columns_preview") {
                o.max_columns_preview = true;
            } else if (f == "no_max_columns_preview") {
                o.max_columns_preview = false;
            } else if (f == "line_buffered") {
                o.buffer = BufferMode::Line;
            } else if (f == "block_buffered") {
                o.buffer = BufferMode::Block;
            } else if (f == "ignore_file") {
                let mut rb: &[u8] = match &h.raw {
                    Some(b) => (b).as_slice(),
                    None => match &h.text {
                        Some(t) => t.as_bytes(),
                        None => b"",
                    },
                };
                let mut os_p: std_path_OsPath = std_path_OsPath_from_bytes(rb);
                (o.ignore_files).push((os_p).display_safe());
                (o.raw_ignore_files).push(os_p.clone());
            } else if (f == "file") {
                let mut rb: &[u8] = match &h.raw {
                    Some(b) => (b).as_slice(),
                    None => match &h.text {
                        Some(t) => t.as_bytes(),
                        None => b"",
                    },
                };
                let mut os_p: std_path_OsPath = std_path_OsPath_from_bytes(rb);
                (o.pattern_files).push((os_p).display_safe());
                (o.raw_pattern_files).push(os_p.clone());
            } else if (f == "positionals") {
                let mut rb: &[u8] = match &h.raw {
                    Some(b) => (b).as_slice(),
                    None => match &h.text {
                        Some(t) => t.as_bytes(),
                        None => b"",
                    },
                };
                (raw_pos).push(path_bytes(rb));
            } else if let Some(val) = (h.text) {
                if (f == "threads") {
                    o.threads = (count_value(
                        &(val),
                        &(flag_label_for_bytes(&(raw_argv), "--threads", "-j")),
                    ))?;
                } else if (f == "sort") {
                    o.sort_mode = (sort_value(&(val), false))?;
                } else if (f == "sortr") {
                    o.sort_mode = (sort_value(&(val), true))?;
                } else if (f == "after_context") {
                    after_val = Some(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--after-context", "-A")),
                        ))?,
                    );
                    o.passthru = false;
                } else if (f == "before_context") {
                    before_val = Some(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--before-context", "-B")),
                        ))?,
                    );
                    o.passthru = false;
                } else if (f == "context") {
                    ctx_val = Some(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--context", "-C")),
                        ))?,
                    );
                    o.passthru = false;
                } else if (f == "max_count") {
                    o.limit = Some(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--max-count", "-m")),
                        ))?,
                    );
                } else if (f == "max_depth") {
                    o.max_depth = Some(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--max-depth", "-d")),
                        ))?,
                    );
                } else if (f == "maxdepth") {
                    o.max_depth = Some(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--maxdepth", "-d")),
                        ))?,
                    );
                } else if (f == "max_filesize") {
                    o.max_filesize = Some((parse_filesize(&(val)))?);
                } else if (f == "max_columns") {
                    o.max_columns = opt_max_cols(
                        (count_value(
                            &(val),
                            &(flag_label_for_bytes(&(raw_argv), "--max-columns", "-M")),
                        ))?,
                    );
                } else if (f == "replace") {
                    o.replace = Some((val).clone());
                } else if (f == "color") {
                    o.color = (color_value(&(val)))?;
                } else if (f == "colors") {
                    (apply_color_spec(&mut (o.colors), &(val)))?;
                } else if (f == "field_match_separator") {
                    o.field_sep = (val).clone();
                } else if (f == "field_context_separator") {
                    o.field_context_sep = (val).clone();
                } else if (f == "path_separator") {
                    let (sep, bytes): (u8, usize) = unescape_sep(&(val));
                    if (bytes == 0) {
                        o.path_separator = None;
                    } else if (bytes != 1) {
                        return Err(usage_err(format!(
                            "bgrep: error parsing flag --path-separator: A path separator must be exactly one byte, but the given separator is {} bytes: {}",
                            bytes, val
                        )));
                    } else if (sep >= 128u8) {
                        return Err(usage_err("bgrep: error parsing flag --path-separator: a separator byte at or above \\x80 is not valid UTF-8".to_owned()));
                    } else {
                        o.path_separator = Some(sep);
                    };
                } else if (f == "hyperlink_format") {
                    o.hyperlink = (hyperlink_value(&(val)))?;
                } else if (f == "context_separator") {
                    o.context_separator = Some((val).clone());
                } else if (f == "glob") {
                    (validate_glob(&(val)))?;
                    (glob_raw).push((val).clone());
                    (glob_ci).push(false);
                } else if (f == "glob_not") {
                    let mut neg: String = if (val).starts_with("!") {
                        val[1..].to_owned()
                    } else {
                        format!("!{}", val)
                    };
                    (validate_glob(&(neg)))?;
                    (glob_raw).push(neg.to_owned());
                    (glob_ci).push(false);
                } else if (f == "iglob") {
                    (validate_glob(&(val)))?;
                    (glob_raw).push((val).clone());
                    (glob_ci).push(true);
                } else if (f == "type_add") {
                    if !(defs_init) {
                        type_defs = type_defs_builtin();
                        defs_init = true;
                    };
                    (type_defs_add(&mut (type_defs), &(val)))?;
                } else if (f == "type_clear") {
                    if !(defs_init) {
                        type_defs = type_defs_builtin();
                        defs_init = true;
                    };
                    type_defs_clear(&mut (type_defs), &(val));
                } else if (f == "want_type") {
                    (type_ops_name).push((val).clone());
                    (type_ops_inc).push(true);
                } else if (f == "type_not") {
                    (type_ops_name).push((val).clone());
                    (type_ops_inc).push(false);
                } else if (f == "encoding") {
                    o.encoding = (parse_encoding_mode(&(val)))?;
                } else if (f == "engine") {
                    o.engine = (parse_engine_mode(&(val)))?;
                } else if (f == "regexp") {
                    (o.patterns).push((val).clone());
                };
            };
        }
        if want_type_list {
            return Err(Fault::TypeList);
        };
        for gi in 0..(glob_raw).len() {
            let mut ci: bool = ((glob_ci)[gi] || o.glob_case_insensitive);
            (o.globs).push(if ci {
                walk_Glob_parse_case_insensitive(&((glob_raw)[gi]))
            } else {
                walk_Glob_parse(&((glob_raw)[gi]))
            });
        }
        if ((type_ops_name).len() > 0) {
            if !(defs_init) {
                type_defs = type_defs_builtin();
            };
            for ti in 0..(type_ops_name).len() {
                (type_filter_add_from(
                    &((type_defs).as_slice()),
                    &mut (o.types),
                    &((type_ops_name)[ti]),
                    (type_ops_inc)[ti],
                ))?;
            }
        };
        o.before = ((before_val).or(ctx_val)).unwrap_or_else(|| 0);
        o.after = ((after_val).or(ctx_val)).unwrap_or_else(|| 0);
        if let Mode::Files = (o.mode) {
            o.roots = raw_pos.clone();
        } else if (((o.patterns).len() > 0) || ((o.pattern_files).len() > 0)) {
            o.query = if ((o.patterns).len() > 0) {
                ((o.patterns)[0]).to_owned()
            } else {
                "".to_owned()
            };
            o.roots = raw_pos.clone();
        } else if ((raw_pos).len() == 0) {
            return Err(usage_err((USAGE_LINE).to_owned()));
        } else {
            let mut first_b: Bytes =
                match (|| -> Result<_, NotFound> { Ok({ (raw_pos).remove(0) }) })() {
                    Ok(value) => value,
                    Err(NotFound { .. }) => return Err(usage_err((USAGE_LINE).to_owned())),
                };
            let mut first: String = match (|| -> Result<_, Malformed> {
                Ok({ (std_bytes_to_str(&((first_b).as_slice())))? })
            })() {
                Ok(value) => value,
                Err(Malformed { .. }) => return Err(pattern_utf8_fault()),
            };
            o.pattern_from_positional = true;
            o.query = (first).to_owned();
            (o.patterns).push(first.to_owned());
            o.roots = raw_pos.clone();
        };
        o.case_mode = case_mode;
        if o.null_data {
            o.text = true;
        };
        o.ignore_case = resolve_case(case_mode, &((o.patterns).as_slice()), o.fixed, o.engine);
        if ((o.roots).len() == 0) {
            o.implicit_root = true;
            (o.roots).push(path_bytes(b"."));
        };
        o.clone()
    })
}

// apps/bgrep/cli/parse.blood:726
pub const VERSION_TRIPLE: &'static str = "0.1.9";

// apps/bgrep/cli/parse.blood:729
pub const VERSION_TEXT: &'static str = "bgrep 0.1.9";

// apps/bgrep/cli/parse.blood:730
pub const USAGE_LINE: &'static str = "usage: bgrep [OPTIONS] PATTERN [PATH ...]";

// apps/bgrep/cli/parse.blood:731
pub const HELP_TEXT: &'static str = "Recursive line-oriented searcher written in Blood.\n\nUSAGE:\n  bgrep [OPTIONS] PATTERN [PATH ...]\n  bgrep [OPTIONS] -e PATTERN ... [PATH ...]\n  bgrep --files [PATH ...]\n\nSEARCH OPTIONS:\n  -e, --regexp PATTERN        Pattern to search for (may repeat)\n  -f, --file FILE             Search for patterns from FILE, one per line\n  -F, --fixed-strings         Treat patterns as literal strings\n  -U, --multiline             Enable matching across multiple lines\n      --multiline-dotall      Allow '.' to match newlines when -U is enabled\n  -P, --pcre2                 Enable PCRE2 syntax (lookarounds, backreferences)\n      --auto-hybrid-regex     Use PCRE2 only when the pattern requires it\n      --engine ENGINE         Select regex engine: default, pcre2, or auto\n      --no-unicode            Disable Unicode mode (ASCII \\w, \\d, \\s, \\b and case folding)\n      --no-pcre2-unicode      Disable Unicode mode for PCRE2 patterns\n  -i, --ignore-case           Case-insensitive search (Unicode simple folding)\n  -s, --case-sensitive        Case-sensitive search (default)\n  -S, --smart-case            Case-insensitive if pattern has no uppercase\n  -v, --invert-match          Select non-matching lines\n  -w, --word-regexp           Match whole words only (Unicode word boundaries)\n  -x, --line-regexp           Only show matches surrounded by line boundaries\n  -a, --text                  Search binary files as if they were text\n      --binary                Search binary files (print notice, no raw bytes)\n  -z, --search-zip            Search compressed files (gzip, bzip2, xz, lz4, zstd)\n  -m, --max-count NUM         Limit matching lines per file\n  -j, --threads NUM           Number of worker threads (0 = auto)\n      --sort MODE             Sort ascending: none (default), path, modified, accessed, created\n      --sortr MODE            Sort descending: none, path, modified, accessed, created\n      --sort-files            Alias for --sort path\n      --no-sort-files         Disable result sorting (default)\n      --no-config             Never read configuration files\n      --cache / --no-cache    Reuse persistent search cache (opt-in; BGREP_CACHE=1)\n      --mmap / --no-mmap      Check a named file for NUL as ripgrep's mmap or read buffer does\n\nFILTER OPTIONS:\n  -d, --max-depth NUM         Limit directory traversal depth\n      --maxdepth NUM          Alias for --max-depth\n  -L, --follow                Follow symbolic links (with cycle detection)\n      --max-filesize SIZE     Skip walked files larger than SIZE (K/M/G suffix)\n  -g, --glob GLOB             Include or exclude paths matching GLOB\n  -G, --glob-not GLOB         Exclude paths matching GLOB (same as -g '!GLOB')\n      --iglob GLOB            Case-insensitive include/exclude GLOB\n      --glob-case-insensitive Process all glob patterns case insensitively\n      --no-glob-case-insensitive\n                              Restore case-sensitive glob matching (default)\n      --ignore-file PATH      Load additional gitignore-format rules from PATH\n      --ignore-file-case-insensitive\n                              Match ignore-file globs case insensitively\n      --no-ignore-dot         Don't read .ignore files\n      --no-ignore-global      Don't read the global gitignore\n      --no-ignore-exclude     Don't read .git/info/exclude\n      --no-ignore-files       Don't read any --ignore-file\n      --one-file-system       Don't cross file system boundaries\n      --require-git           Only respect ignore files inside git repositories (default)\n  -t, --type TYPE             Only search files matching TYPE (repeatable)\n  -T, --type-not TYPE         Exclude files matching TYPE (repeatable)\n      --type-add SPEC         Add a new glob for a file type (NAME:GLOB)\n      --type-clear TYPE       Clear all globs previously defined for TYPE\n      --type-list             Print all built-in file types and exit 0\n  -E, --encoding ENC          Text encoding: auto, none, utf-8, utf-16, utf-16le,\n                              utf-16be, latin1, iso-8859-1, windows-1252, cp1252\n      --no-encoding           Reset encoding to auto (default)\n  -., --hidden                Search hidden files and directories\n      --no-hidden             Don't search hidden files and directories\n      --no-ignore             Ignore .gitignore and .ignore files\n      --no-ignore-vcs         Ignore .gitignore/.git/info/exclude (keep .ignore)\n      --no-ignore-parent      Don't respect ignore files in parent directories\n      --no-require-git        Respect .gitignore files even outside a git repository\n  -u, --unrestricted          Reduce filtering (-u no-ignore, -uu hidden, -uuu binary)\n\nOUTPUT OPTIONS:\n  -c, --count                 Print matching line count per file\n      --count-matches         Print individual match count per file\n      --include-zero          Print 0 counts under -c/--count-matches\n  -l, --files-with-matches    Print paths with at least one match\n      --files-without-match   Print paths with no matches\n      --files                 Print each file that would be searched\n      --json                  Emit ripgrep-compatible JSON Lines\n  -o, --only-matching         Print each matching span on its own line\n  -r, --replace TEXT          Replace matches with TEXT ($0, $1, ${name}, $$)\n  -q, --quiet                 Suppress stdout and exit 0 on first match\n  -p, --pretty                Alias for --color always --heading --line-number\n      --heading               Print file path heading above matches (TTY default)\n      --no-heading            Print file path on every matching line\n  -H, --with-filename         Print file path prefix\n  -I, --no-filename           Suppress file path prefix\n  -n, --line-number           Print 1-based line numbers (TTY default)\n  -N, --no-line-number        Suppress line numbers\n      --column                Print 1-based column number (implies -n)\n      --vimgrep               Print path:line:col:text once per match\n      --stats                 Print summary search statistics\n      --passthru              Print both matching and non-matching lines\n      --crlf                  Treat CRLF (\\r\\n) as line terminator\n  -b, --byte-offset           Print 0-based byte offset for each line or match\n  -0, --null                  Terminate/separate file paths with NUL bytes\n      --null-data             Use NUL as the line terminator instead of newline\n      --path-separator SEP    Replace '/' in printed paths with SEP\n  -M, --max-columns NUM       Omit lines longer than NUM bytes (0 disables)\n      --max-columns-preview   Print a preview for lines exceeding --max-columns\n  -A, --after-context NUM     Print NUM lines after each match\n  -B, --before-context NUM    Print NUM lines before each match\n  -C, --context NUM           Print NUM lines before and after each match\n      --trim                  Trim leading ASCII whitespace on printed lines\n      --context-separator SEP Print SEP between non-adjacent context groups\n      --no-context-separator  Omit the context group separator\n      --color WHEN            never, always, auto, or ansi\n      --line-buffered         Flush stdout after each output chunk\n      --block-buffered        Buffer stdout in 64 KiB blocks\n      --field-match-separator SEP\n      --field-context-separator SEP\n      --hyperlink-format FMT  none, default (OSC-8 file:// paths), or a terminal's target\n      --no-messages           Suppress file error messages\n  -h, --help                  Print this help message and exit 0\n  -V, --version               Print version and exit 0";

// apps/bgrep/cli/parse.blood:734
pub fn help_text() -> String {
    format!("{}\n{}", VERSION_TEXT, HELP_TEXT)
}
