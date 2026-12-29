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

// PCRE2 requires captures sharing a branch-reset slot to share a name.
// Blood permits aliases. Keep the first name in the pattern, record the others for -r.
pub fn branch_aliases(pattern: &str) -> (String, Vec<(String, usize)>) {
    use std::collections::HashMap;
    let mut names = HashMap::new();
    let mut aliases = vec![];
    let mut group = 0usize;
    let mut stack: Vec<Option<(usize, usize)>> = Vec::new();
    let mut out = String::new();
    let mut rest = pattern;
    let mut class = false;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        out.push(c);
        if c == '\\' {
            if let Some(e) = rest.chars().next() {
                out.push(e);
                rest = &rest[e.len_utf8()..]
            }
            continue;
        }
        if class {
            if c == ']' {
                class = false
            }
            continue;
        }
        match c {
            '[' => class = true,
            '(' => {
                let reset = rest.starts_with("?|");
                stack.push(reset.then_some((group, group)));
                if reset {
                    out.push_str("?|");
                    rest = &rest[2..];
                    continue;
                }
                if !rest.starts_with('?') {
                    group += 1;
                    continue;
                }
                if let Some(t) = rest.strip_prefix("?<").or_else(|| rest.strip_prefix("?P<"))
                    && let Some((name, tail)) = t.split_once('>')
                    && name.chars().all(|x| x.is_alphanumeric() || x == '_')
                {
                    group += 1;
                    let canon = names.entry(group).or_insert(name);
                    aliases.push((name.to_owned(), group));
                    out.push_str(&format!("?<{canon}>"));
                    rest = tail
                }
            }
            '|' => {
                if let Some(Some((base, max))) = stack.last_mut() {
                    *max = (*max).max(group);
                    group = *base
                }
            }
            ')' => {
                if let Some(Some((_, max))) = stack.pop() {
                    group = group.max(max)
                }
            }
            _ => (),
        }
    }
    (out, aliases)
}
