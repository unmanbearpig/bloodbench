//! Translate the subset of Blood syntax that differs from the backend.
pub fn properties(pattern: &str) -> String {
    let mut s = pattern;
    let mut out = String::new();
    while !s.is_empty() {
        if let Some(rest) = s.strip_prefix(r"\\") {
            out.push_str(r"\\");
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("[]-")
            && !rest.starts_with(']')
        {
            out.push_str(r"[\]-");
            s = rest;
            continue;
        }
        if (s.starts_with(r"\p{") || s.starts_with(r"\P{"))
            && let Some(end) = s.find('}')
        {
            let prop = &s[3..end];
            let neg = s.starts_with(r"\P") ^ prop.starts_with('^');
            let name = prop.trim_start_matches('^');
            out.push_str(if neg { r"\P{" } else { r"\p{" });
            out.push_str(if name == "L&" { "LC" } else { name });
            out.push('}');
            s = &s[end + 1..];
            continue;
        }
        // Blood's ASCII shorthand classes test a scalar, including for complements.
        if let Some(rest) = s.strip_prefix("(?-u)")
            && matches!(rest, r"\W" | r"\S" | r"\D")
        {
            out.push_str(match rest {
                r"\W" => "[^A-Za-z0-9_]",
                r"\D" => "[^0-9]",
                _ => r"[^\x09-\x0d ]",
            });
            break;
        }
        let c = s.chars().next().unwrap();
        out.push(c);
        s = &s[c.len_utf8()..];
    }
    out
}
pub fn pcre(pattern: &str) -> String {
    let mut out = String::new();
    let mut ascii = false;
    let mut stack = vec![];
    let mut s = pattern;
    while !s.is_empty() {
        if let Some(rest) = s.strip_prefix("(?-u)") {
            ascii = true;
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("(?-u:") {
            stack.push(ascii);
            ascii = true;
            out.push_str("(?:");
            s = rest;
            continue;
        }
        let c = s.chars().next().unwrap();
        s = &s[c.len_utf8()..];
        match c {
            '(' => stack.push(ascii),
            ')' => ascii = stack.pop().unwrap_or(false),
            '\\' => {
                if let Some(next) = s.chars().next() {
                    out.push(c);
                    out.push(if ascii && next == 'X' { 'C' } else { next });
                    s = &s[next.len_utf8()..];
                    continue;
                }
            }
            _ => (),
        }
        out.push(c);
    }
    out
}
