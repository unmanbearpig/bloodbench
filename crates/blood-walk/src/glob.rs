//! Compile a walk glob into one byte automaton. A slash inside a bracket
//! class still cannot match a separator unless flat matching was requested.
use regex::bytes::{Regex, RegexBuilder};
use std::fmt::Write;
pub struct Glob(Regex);
fn byte(out: &mut String, b: u8) {
    write!(out, "\\x{b:02x}").unwrap()
}
fn class(s: &[u8], flat: bool) -> Option<(String, usize)> {
    let negative = matches!(s.first(), Some(b'!' | b'^'));
    let mut i = usize::from(negative);
    let start = i;
    let mut body = String::new();
    while i < s.len() {
        match s[i] {
            b']' if i > start => {
                let mut re = format!("[{}{body}]", if negative { "^" } else { "" });
                if !flat {
                    re = format!("[{re}&&[^/]]")
                }
                return Some((re, i + 1));
            }
            b'[' if s.get(i + 1) == Some(&b':') => {
                let end = s[i..].windows(2).position(|w| w == b":]")? + i + 2;
                let name = std::str::from_utf8(&s[i..end]).ok()?;
                body.push_str(name);
                i = end;
                continue;
            }
            b'\\' => {
                i += 1;
                byte(&mut body, *s.get(i)?)
            }
            b'-' if i > start && s.get(i + 1) != Some(&b']') => body.push('-'),
            b => byte(&mut body, b),
        }
        i += 1
    }
    None
}
fn pattern(s: &[u8], flat: bool, depth: usize) -> Result<(String, usize), String> {
    if depth > 32 {
        return Err("glob nesting limit exceeded".into());
    }
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        i += 1;
        match c {
            b'\\' => {
                if let Some(&b) = s.get(i) {
                    byte(&mut out, b);
                    i += 1
                } else {
                    out.push_str("[a&&b]")
                }
            }
            b'?' => out.push_str(if flat { "." } else { "[^/]" }),
            b'*' => {
                let start = i - 1;
                while s.get(i) == Some(&b'*') {
                    i += 1
                }
                let recursive = i - start >= 2 && (start == 0 || s[start - 1] == b'/');
                if !flat && recursive && s.get(i) == Some(&b'/') {
                    out.push_str("(?:.*/)?");
                    i += 1
                } else if flat || (recursive && i == s.len()) {
                    out.push_str(".*")
                } else {
                    out.push_str("[^/]*")
                }
            }
            b'[' => {
                if let Some((re, n)) = class(&s[i..], flat) {
                    out.push_str(&re);
                    i += n
                } else {
                    byte(&mut out, c)
                }
            }
            b',' | b'}' if depth != 0 => return Ok((out, i - 1)),
            b'{' => {
                if !s[i..].contains(&b'}') {
                    byte(&mut out, c);
                    continue;
                }
                let mut opts = Vec::new();
                let mut pos = i;
                loop {
                    let (alt, n) = pattern(&s[pos..], flat, depth + 1)?;
                    pos += n;
                    if !alt.is_empty() {
                        opts.push(alt)
                    }
                    match s.get(pos) {
                        Some(b',') => pos += 1,
                        Some(b'}') if !opts.is_empty() => {
                            out.push_str(&format!("(?:{})", opts.join("|")));
                            i = pos + 1;
                            break;
                        }
                        _ => {
                            byte(&mut out, c);
                            break;
                        }
                    }
                }
            }
            b => byte(&mut out, b),
        }
    }
    Ok((out, i))
}
impl Glob {
    pub fn new(input: &str, case_insensitive: bool, flat: bool) -> Result<Self, String> {
        let (p, _) = pattern(input.as_bytes(), flat, 0)?;
        let make = |p: &str| {
            RegexBuilder::new(p)
                .unicode(false)
                .dot_matches_new_line(true)
                .case_insensitive(case_insensitive)
                .build()
        };
        match make(&format!(r"\A(?:{p})\z")) {
            Ok(r) => Ok(Self(r)),
            Err(regex::Error::Syntax(e)) if e.contains("invalid character class range") => {
                Ok(Self(make("[a&&b]").unwrap()))
            }
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn matches(&self, name: &[u8]) -> bool {
        self.0.is_match(name)
    }
}
