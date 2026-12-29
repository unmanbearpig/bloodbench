// Ported from apps/bgrep/pattern.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/pattern.blood:8
#[inline]
pub fn scalar_is_upper_val(mut sc: u32) -> bool {
    if ((sc >= 0x110000u32) || ((sc >= 0xD800u32) && (sc <= 0xDFFFu32))) {
        return false;
    };
    let mut c: BChar = BChar { value: sc };
    ((std_text_upper_char(&(c)) == c) && (std_text_lower_char(c) != c))
}

// apps/bgrep/pattern.blood:15
#[inline]
pub fn scalar_is_upper(mut pat: &str, mut at: usize) -> (bool, usize) {
    let mut c: u8 = (pat).as_bytes()[at];
    if (c < 128u8) {
        (((c >= b'A') && (c <= b'Z')), 1)
    } else {
        (
            scalar_is_upper_val((pat).scalar_at(at)),
            std_text_scalar_len(c),
        )
    }
}

// apps/bgrep/pattern.blood:26
pub fn has_upper_pcre_literal(mut pat: &str) -> bool {
    let mut i: usize = 0;
    while (i < (*pat).len()) {
        let mut c: u8 = (pat).as_bytes()[i];
        if (c == b'\\') {
            if ((i + 1) >= (*pat).len()) {
                break;
            };
            let mut nb: u8 = (pat).as_bytes()[(i + 1)];
            i += (1
                + (if (nb >= 128u8) {
                    std_text_scalar_len(nb)
                } else {
                    1
                }));
            continue;
        };
        let (up, step) = scalar_is_upper(pat, i);
        if up {
            return true;
        };
        i += step;
    }
    false
}

// apps/bgrep/pattern.blood:45
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct CaseScope {
    pub x_mode: bool,
}

// apps/bgrep/pattern.blood:48
pub fn case_hex_scalar(
    mut pat: &str,
    mut start: usize,
    mut max_digits: usize,
) -> (u32, usize, usize) {
    let mut i: usize = start;
    let mut v: u32 = 0u32;
    let mut count: usize = 0;
    while (i < (*pat).len()) && (count < max_digits) {
        let Some(d) = (std_enc_hex_nibble((pat).as_bytes()[i])) else {
            break;
        };
        v = ((v << 4u32) | (d as u32));
        count += 1;
        i += 1;
    }
    (v, i, count)
}

// apps/bgrep/pattern.blood:63
#[inline]
pub fn case_names_no_literal(mut b: u8) -> bool {
    ((((((((((b == b'd') || (b == b'D')) || (b == b'w')) || (b == b'W')) || (b == b's'))
        || (b == b'S'))
        || (((((((b == b'b') || (b == b'B')) || (b == b'A')) || (b == b'z')) || (b == b'Z'))
            || (b == b'G'))
            || (b == b'K')))
        || ((((((b == b'R') || (b == b'X')) || (b == b'h')) || (b == b'H')) || (b == b'v'))
            || (b == b'V')))
        || ((((((b == b'n') || (b == b'r')) || (b == b't')) || (b == b'f')) || (b == b'a'))
            || (b == b'e')))
        || (((b == b'N') || (b == b'C')) || ((b >= b'0') && (b <= b'9'))))
}

// apps/bgrep/pattern.blood:73
pub fn case_escape_upper(mut pat: &str, mut at: usize) -> (bool, usize) {
    let mut n: usize = (*pat).len();
    if ((at + 1) >= n) {
        return (false, n);
    };
    let mut b: u8 = (pat).as_bytes()[(at + 1)];
    if (b == b'Q') {
        let mut i: usize = (at + 2);
        while (i < n) {
            if ((pat).as_bytes()[i] == b'\\')
                && ((i + 1) < n)
                && ((pat).as_bytes()[(i + 1)] == b'E')
            {
                return (false, (i + 2));
            };
            let (up, step) = scalar_is_upper(pat, i);
            if up {
                return (true, (i + step));
            };
            i += step;
        }
        return (false, n);
    };
    if ((b == b'p') || (b == b'P')) {
        if ((at + 2) < n) && ((pat).as_bytes()[(at + 2)] == b'{') {
            let mut i: usize = (at + 3);
            while (i < n) && ((pat).as_bytes()[i] != b'}') {
                i += 1;
            }
            return (false, if (i < n) { (i + 1) } else { n });
        };
        return (false, if ((at + 3) < n) { (at + 3) } else { n });
    };
    if (((b == b'x') || (b == b'u')) || (b == b'U')) {
        let mut fixed: usize = if (b == b'x') {
            2
        } else if (b == b'u') {
            4
        } else {
            8
        };
        if ((at + 2) < n) && ((pat).as_bytes()[(at + 2)] == b'{') {
            let (v, end, count) = case_hex_scalar(pat, (at + 3), 8);
            if (count > 0) && (end < n) && ((pat).as_bytes()[end] == b'}') {
                return (scalar_is_upper_val(v), (end + 1));
            };
            return (false, if (end < n) { end } else { n });
        };
        let (v, end, count) = case_hex_scalar(pat, (at + 2), fixed);
        return (((count == fixed) && scalar_is_upper_val(v)), end);
    };
    if case_names_no_literal(b) {
        return (false, (at + 2));
    };
    let (up, step) = scalar_is_upper(pat, (at + 1));
    (up, ((at + 1) + step))
}

// apps/bgrep/pattern.blood:115
pub fn case_class_upper(mut pat: &str, mut at: usize) -> (bool, usize) {
    let mut n: usize = (*pat).len();
    let mut i: usize = (at + 1);
    let mut depth: usize = 1;
    let mut found: bool = false;
    if (i < n) && ((pat).as_bytes()[i] == b'^') {
        i += 1;
    };
    if (i < n) && ((pat).as_bytes()[i] == b']') {
        i += 1;
    };
    while (i < n) {
        let mut c: u8 = (pat).as_bytes()[i];
        if (c == b'\\') {
            let (up, next) = case_escape_upper(pat, i);
            if up {
                found = true;
            };
            i = next;
        } else if (c == b'[') {
            let mut inner: u8 = if ((i + 1) < n) {
                (pat).as_bytes()[(i + 1)]
            } else {
                0u8
            };
            if (((inner == b':') || (inner == b'.')) || (inner == b'=')) {
                let mut j: usize = (i + 2);
                while ((j + 1) < n)
                    && !(((pat).as_bytes()[j] == inner) && ((pat).as_bytes()[(j + 1)] == b']'))
                {
                    j += 1;
                }
                i = if ((j + 1) < n) { (j + 2) } else { n };
            } else {
                depth += 1;
                i += 1;
            };
        } else if (c == b']') {
            depth -= 1;
            i += 1;
            if (depth == 0) {
                return (found, i);
            };
        } else {
            let (up, step) = scalar_is_upper(pat, i);
            if up {
                found = true;
            };
            i += step;
        };
    }
    (found, n)
}

// apps/bgrep/pattern.blood:153
#[inline]
pub fn case_flag_char(mut b: u8) -> bool {
    ((((((((b == b'i') || (b == b'm')) || (b == b's')) || (b == b'u')) || (b == b'x'))
        || (b == b'U'))
        || (b == b'R'))
        || (b == b'-'))
}

// apps/bgrep/pattern.blood:161
pub fn regex_has_upper_literal(mut pat: &str) -> bool {
    let mut n: usize = (*pat).len();
    let mut stack: Vec<CaseScope> = Vec::<CaseScope>::new();
    let mut x_mode: bool = false;
    let mut i: usize = 0;
    while (i < n) {
        let mut c: u8 = (pat).as_bytes()[i];
        if x_mode && (c == b'#') {
            let mut j: usize = (i + 1);
            while (j < n) && ((pat).as_bytes()[j] != NL) {
                j += 1;
            }
            i = if (j < n) { (j + 1) } else { n };
        } else if (c == b'\\') {
            let (up, next) = case_escape_upper(pat, i);
            if up {
                return true;
            };
            i = next;
        } else if (c == b'[') {
            let (up, next) = case_class_upper(pat, i);
            if up {
                return true;
            };
            i = next;
        } else if (c == b')') {
            if ((stack).len() > 0) {
                let mut f: CaseScope = (stack).pop().expect("nonempty buffer");
                x_mode = f.x_mode;
            };
            i += 1;
        } else if (c == b'(') && ((i + 1) < n) && ((pat).as_bytes()[(i + 1)] == b'?') {
            let mut kind: u8 = if ((i + 2) < n) {
                (pat).as_bytes()[(i + 2)]
            } else {
                0u8
            };
            if (kind == b'#') {
                let mut j: usize = (i + 3);
                while (j < n) && ((pat).as_bytes()[j] != b')') {
                    j += 1;
                }
                i = if (j < n) { (j + 1) } else { n };
            } else if (kind == b'P') && ((i + 3) < n) && ((pat).as_bytes()[(i + 3)] == b'<') {
                (stack).push(CaseScope { x_mode: x_mode });
                let mut j: usize = (i + 4);
                while (j < n) && ((pat).as_bytes()[j] != b'>') {
                    j += 1;
                }
                i = if (j < n) { (j + 1) } else { n };
            } else if (kind == b'<')
                && ((i + 3) < n)
                && ((pat).as_bytes()[(i + 3)] != b'=')
                && ((pat).as_bytes()[(i + 3)] != b'!')
            {
                (stack).push(CaseScope { x_mode: x_mode });
                let mut j: usize = (i + 3);
                while (j < n) && ((pat).as_bytes()[j] != b'>') {
                    j += 1;
                }
                i = if (j < n) { (j + 1) } else { n };
            } else if (kind == b'<') {
                (stack).push(CaseScope { x_mode: x_mode });
                i = if ((i + 4) < n) { (i + 4) } else { n };
            } else if case_flag_char(kind) {
                let mut j: usize = (i + 2);
                let mut negate: bool = false;
                let mut next_x: bool = x_mode;
                while (j < n) {
                    let mut f: u8 = (pat).as_bytes()[j];
                    if (f == b'-') {
                        negate = true;
                        j += 1;
                    } else if (f == b'x') {
                        next_x = !(negate);
                        j += 1;
                    } else if case_flag_char(f) {
                        j += 1;
                    } else {
                        break;
                    };
                }
                if (j < n) && ((pat).as_bytes()[j] == b':') {
                    (stack).push(CaseScope { x_mode: x_mode });
                    x_mode = next_x;
                    i = (j + 1);
                } else {
                    x_mode = next_x;
                    i = if (j < n) { (j + 1) } else { n };
                };
            } else {
                (stack).push(CaseScope { x_mode: x_mode });
                i = if ((i + 3) < n) { (i + 3) } else { n };
            };
        } else if (c == b'(') {
            (stack).push(CaseScope { x_mode: x_mode });
            i += 1;
        } else {
            let (up, step) = scalar_is_upper(pat, i);
            if up {
                return true;
            };
            i += step;
        };
    }
    false
}

// apps/bgrep/pattern.blood:240
pub fn has_upper_literal(mut pat: &str, mut fixed: bool, mut engine: RegexEngine) -> bool {
    if !(fixed) {
        if let RegexEngine::Pcre2 = (engine) {
            return has_upper_pcre_literal(pat);
        };
        if needs_regex(pat) {
            if let RegexEngine::Auto = (engine) {
                return match (|| -> Result<_, rx_Refused> {
                    Ok({
                        (((rx_analyze_runtime(pat))?).has_upper_literal
                            || regex_has_upper_literal(pat))
                    })
                })() {
                    Ok(value) => value,
                    Err(rx_Refused { .. }) => {
                        if rx_needs_pcre(pat) {
                            has_upper_pcre_literal(pat)
                        } else {
                            true
                        }
                    }
                };
            };
            return match (|| -> Result<_, rx_Refused> {
                Ok({
                    (((rx_analyze_runtime(pat))?).has_upper_literal || regex_has_upper_literal(pat))
                })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => true,
            };
        };
    };
    let mut i: usize = 0;
    while (i < (*pat).len()) {
        let (up, step) = scalar_is_upper(pat, i);
        if up {
            return true;
        };
        i += step;
    }
    false
}

// apps/bgrep/pattern.blood:264
pub fn resolve_case(
    mut mode: CaseMode,
    mut patterns: &[String],
    mut fixed: bool,
    mut engine: RegexEngine,
) -> bool {
    match mode {
        CaseMode::Sensitive => false,
        CaseMode::Insensitive => true,
        CaseMode::Smart => {
            for p in (patterns).iter().cloned() {
                if has_upper_literal(&(p), fixed, engine) {
                    return false;
                };
            }
            true
        }
    }
}

// apps/bgrep/pattern.blood:276
pub fn combine_regex(mut patterns: &[String]) -> String {
    let mut cap: usize = 0;
    for p in (patterns).iter().cloned() {
        cap += (p.len() + 5);
    }
    let mut out: String = String::with_capacity(cap);
    for i in 0..patterns.len() {
        if (i > 0) {
            std_text_push_byte(&mut (out), b'|');
        };
        (out).push_str("(?:");
        (out).push_str(&((patterns)[i]));
        std_text_push_byte(&mut (out), b')');
    }
    out.to_owned()
}

// apps/bgrep/pattern.blood:290
pub fn escape_regex(mut s: &str) -> String {
    let mut out: String = String::with_capacity(((*s).len() + 4));
    let mut run_start: usize = 0;
    for i in 0..(*s).len() {
        let mut c: u8 = (s).as_bytes()[i];
        if (c < 128u8) && is_regex_meta(c) {
            if (i > run_start) {
                (out).push_str(&(&(s)[run_start..i]));
            };
            std_text_push_byte(&mut (out), b'\\');
            std_text_push_byte(&mut (out), c);
            run_start = (i + 1);
        };
    }
    if (run_start < (*s).len()) {
        (out).push_str(&(&(s)[run_start..(*s).len()]));
    };
    out.to_owned()
}

// apps/bgrep/pattern.blood:307
pub fn wrap_line_regexp(mut patterns: &[String], mut fixed: bool) -> String {
    let mut out: String = String::with_capacity(32);
    (out).push_str("^(?:");
    for i in 0..patterns.len() {
        if (i > 0) {
            std_text_push_byte(&mut (out), b'|');
        };
        let mut p: String = if fixed {
            escape_regex(&((patterns)[i]))
        } else {
            ((patterns)[i]).to_owned()
        };
        if (patterns.len() > 1) {
            (out).push_str("(?:");
            (out).push_str(&(p));
            std_text_push_byte(&mut (out), b')');
        } else {
            (out).push_str(&(p));
        };
    }
    (out).push_str(")$");
    out.to_owned()
}
