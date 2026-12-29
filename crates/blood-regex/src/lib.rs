//! Byte-oriented regular expressions with bgrep's adaptive line selection.
#![cfg_attr(not(feature = "unsafe"), forbid(unsafe_code))]
#![deny(unsafe_op_in_unsafe_fn)]
mod compact;
mod prefilter;
mod scan;
mod syntax;
use prefilter::Plan;
pub use prefilter::{Stats, Strategy};
use regex::bytes::{Regex, RegexBuilder};
use std::ops::Range;

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    pub longest: bool,
    pub fixed: bool,
    pub ignore_case: bool,
    pub smart: bool,
    pub word: bool,
    pub whole: bool,
    pub pcre: bool,
    pub auto: bool,
    pub ascii: bool,
    pub crlf: bool,
    pub multiline: bool,
    pub dotall: bool,
}
#[derive(Clone)]
enum Engine {
    Regular(Regex),
    Longest(Regex, Box<regex_automata::dfa::dense::DFA<Vec<u32>>>),
    Pcre(pcre2::bytes::Regex),
}
#[derive(Clone)]
pub struct Matcher {
    engine: Engine,
    plan: Plan,
    table: Option<compact::Table>,
    crlf: bool,
    aliases: Vec<(String, usize)>,
}
pub struct Hit {
    pub span: Range<usize>,
    pub replacement: Option<Vec<u8>>,
}

fn uppercase(p: &str, fixed: bool) -> bool {
    if fixed {
        return p.chars().any(char::is_uppercase);
    }
    if p.contains("[[:upper:]]") {
        return true;
    }
    let mut chars = p.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('x' | 'u' | 'U') => {
                    let digits: String = if chars.next_if_eq(&'{').is_some() {
                        chars.by_ref().take_while(|x| *x != '}').collect()
                    } else {
                        chars.by_ref().take(2).collect()
                    };
                    if u32::from_str_radix(&digits, 16)
                        .ok()
                        .and_then(char::from_u32)
                        .is_some_and(char::is_uppercase)
                    {
                        return true;
                    }
                }
                _ => (),
            },
            '(' if chars.peek() == Some(&'?') => {
                let mut rest = chars.clone();
                rest.next();
                rest.next_if_eq(&'P');
                if rest.next_if_eq(&'<').is_some() && !matches!(rest.peek(), Some('=' | '!')) {
                    for c in rest.by_ref() {
                        if c == '>' {
                            break;
                        }
                    }
                    chars = rest;
                }
            }
            '#' if p.contains("(?x)") => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            _ if ch.is_uppercase() => return true,
            _ => (),
        }
    }
    false
}

impl Matcher {
    pub fn new(patterns: &[String], opt: Options) -> Result<Self, String> {
        if patterns.is_empty() {
            return Err("missing pattern".into());
        }
        let case =
            opt.ignore_case || (opt.smart && !patterns.iter().any(|p| uppercase(p, opt.fixed)));
        let mut source = patterns
            .iter()
            .map(|p| {
                let p = if opt.fixed {
                    regex::escape(p)
                } else {
                    p.clone()
                };
                if patterns.len() == 1 {
                    p
                } else {
                    format!("(?:{p})")
                }
            })
            .collect::<Vec<_>>()
            .join("|");
        if !opt.fixed && !opt.pcre {
            source = syntax::properties(&source);
        }
        if opt.whole {
            source = format!(r"\A(?:{source})\z")
        }
        let mut aliases = vec![];
        if !opt.pcre {
            let body = if opt.word && !opt.whole {
                format!(r"\b{{start-half}}(?:{source})\b{{end-half}}")
            } else {
                source.clone()
            };
            let regular = RegexBuilder::new(&body)
                .case_insensitive(case)
                .multi_line(opt.multiline || opt.crlf)
                .crlf(opt.crlf)
                .unicode(!opt.ascii)
                .dot_matches_new_line(opt.dotall)
                .build();
            match regular {
                Ok(r) => {
                    let hir = regex_syntax::ParserBuilder::new()
                        .case_insensitive(case)
                        .multi_line(opt.multiline || opt.crlf)
                        .unicode(!opt.ascii)
                        .utf8(false)
                        .crlf(opt.crlf)
                        .dot_matches_new_line(opt.dotall)
                        .build()
                        .parse(&body)
                        .map_err(|e| e.to_string())?;
                    let plan = Plan::from_hir(&hir);
                    let table = compact::Table::compile(&hir);
                    let engine = if opt.longest
                        && !["*?", "+?", "??", "}?", "(?U"]
                            .iter()
                            .any(|mark| body.contains(mark))
                    {
                        use regex_automata::{MatchKind, dfa::dense, util::syntax};
                        let dfa = dense::Builder::new()
                            .configure(
                                dense::Config::new()
                                    .match_kind(MatchKind::All)
                                    .unicode_word_boundary(true)
                                    .dfa_size_limit(Some(10 << 20))
                                    .determinize_size_limit(Some(10 << 20)),
                            )
                            .syntax(
                                syntax::Config::new()
                                    .case_insensitive(case)
                                    .multi_line(opt.multiline || opt.crlf)
                                    .crlf(opt.crlf)
                                    .utf8(false)
                                    .unicode(!opt.ascii)
                                    .dot_matches_new_line(opt.dotall),
                            )
                            .build(&body)
                            .map_err(|e| e.to_string())?;
                        Engine::Longest(r, Box::new(dfa))
                    } else {
                        Engine::Regular(r)
                    };
                    return Ok(Self {
                        engine,
                        plan,
                        table,
                        crlf: opt.crlf,
                        aliases,
                    });
                }
                Err(e) if !opt.auto && !body.contains("(?!") => return Err(e.to_string()),
                Err(_) => (),
            }
        }
        let ascii = opt.ascii || source.starts_with("(?-u)");
        source = syntax::pcre(&source);
        if opt.word && !opt.whole {
            source = format!(r"(?<!\w)(?:{source})(?!\w)")
        }
        let mut builder = pcre2::bytes::RegexBuilder::new();
        builder
            .caseless(case)
            .utf(!ascii)
            .ucp(!ascii)
            .multi_line(opt.multiline || opt.crlf)
            .dotall(opt.dotall)
            .crlf(opt.crlf)
            .jit_if_available(true);
        let re = match builder.build(&source) {
            Ok(r) => r,
            Err(_) if source.contains("(?|") => {
                let (rewritten, extra) = syntax::branch_aliases(&source);
                aliases = extra;
                builder.build(&rewritten).map_err(|e| e.to_string())?
            }
            Err(e) => return Err(e.to_string()),
        };
        for (i, name) in re.capture_names().iter().enumerate() {
            if let Some(s) = name {
                aliases.push((s.clone(), i))
            }
        }
        Ok(Self {
            engine: Engine::Pcre(re),
            plan: Plan::default(),
            table: None,
            crlf: opt.crlf,
            aliases,
        })
    }
    pub fn has_compact_dfa(&self) -> bool {
        self.table.is_some()
    }
    pub fn is_match(&self, data: &[u8]) -> Result<bool, String> {
        if let Some(hit) = self.table.as_ref().and_then(|t| t.matches(data)) {
            return Ok(hit);
        }
        match &self.engine {
            Engine::Regular(r) | Engine::Longest(r, _) => Ok(r.is_match(data)),
            Engine::Pcre(r) => r.is_match(data).map_err(|e| e.to_string()),
        }
    }
    pub fn spans(&self, data: &[u8]) -> Result<Vec<Range<usize>>, String> {
        let mut spans = vec![];
        match &self.engine {
            Engine::Longest(r, dfa) => {
                use regex_automata::{Anchored, Input, dfa::Automaton};
                let mut pos = 0;
                while pos <= data.len() {
                    let Some(first) = r.find_at(data, pos) else {
                        break;
                    };
                    let start = first.start();
                    let end = dfa
                        .try_search_fwd(&Input::new(data).range(start..).anchored(Anchored::Yes))
                        .ok()
                        .flatten()
                        .map_or(first.end(), |m| m.offset());
                    if start != end || spans.last().is_none_or(|s: &Range<usize>| s.end != end) {
                        spans.push(start..end)
                    }
                    pos = end + usize::from(end == start);
                    if end == start {
                        while pos < data.len() && data[pos] & 0xc0 == 0x80 {
                            pos += 1
                        }
                    }
                }
            }
            Engine::Regular(r) => spans.extend(r.find_iter(data).map(|m| m.range())),
            Engine::Pcre(r) => {
                for m in r.find_iter(data) {
                    let m = m.map_err(|e| e.to_string())?;
                    spans.push(m.start()..m.end())
                }
            }
        }
        Ok(spans)
    }
    pub fn hits(&self, data: &[u8], replacement: Option<&str>) -> Result<Vec<Hit>, String> {
        let Some(tpl) = replacement else {
            return Ok(self
                .spans(data)?
                .into_iter()
                .map(|span| Hit {
                    span,
                    replacement: None,
                })
                .collect());
        };
        let mut hits = vec![];
        match &self.engine {
            Engine::Longest(_, _) => {
                return Err("longest mode does not track capture groups".into());
            }
            Engine::Regular(r) => {
                for c in r.captures_iter(data) {
                    let mut text = vec![];
                    c.expand(tpl.replace("${}", "$${}").as_bytes(), &mut text);
                    hits.push(Hit {
                        span: c.get(0).unwrap().range(),
                        replacement: Some(text),
                    });
                }
            }
            Engine::Pcre(r) => {
                for c in r.captures_iter(data) {
                    let c = c.map_err(|e| e.to_string())?;
                    let m = c.get(0).unwrap();
                    let mut out = Vec::new();
                    let mut input = tpl.as_bytes();
                    while let Some(i) = memchr::memchr(b'$', input) {
                        out.extend_from_slice(&input[..i]);
                        input = &input[i + 1..];
                        if input.starts_with(b"$") {
                            out.push(b'$');
                            input = &input[1..];
                            continue;
                        }
                        let (name, skip) = if input.starts_with(b"{")
                            && let Some(end) = memchr::memchr(b'}', input)
                        {
                            (&input[1..end], end + 1)
                        } else {
                            let n = input
                                .iter()
                                .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
                                .count();
                            (&input[..n], n)
                        };
                        if skip == 0 {
                            out.push(b'$');
                            continue;
                        }
                        let name = String::from_utf8_lossy(name);
                        let index = name
                            .parse()
                            .ok()
                            .or_else(|| self.aliases.iter().find(|(s, _)| s == &name).map(|x| x.1));
                        if let Some(group) = index.and_then(|i| c.get(i)) {
                            out.extend_from_slice(group.as_bytes())
                        }
                        input = &input[skip..];
                    }
                    out.extend_from_slice(input);
                    hits.push(Hit {
                        span: m.start()..m.end(),
                        replacement: Some(out),
                    });
                }
            }
        }
        Ok(hits)
    }
    /// Ranges include the newline when present. Each call has its own adaptive state.
    pub fn visit_lines(
        &self,
        data: &[u8],
        mut emit: impl FnMut(Range<usize>) -> bool,
    ) -> Result<Stats, String> {
        let mut error = None;
        let stats = self.plan.visit(data, |range| {
            let line = &data[range.clone()];
            let line = line.strip_suffix(b"\n").unwrap_or(line);
            let line = if self.crlf {
                line.strip_suffix(b"\r").unwrap_or(line)
            } else {
                line
            };
            match self.is_match(line) {
                Ok(false) => true,
                Ok(true) => emit(range),
                Err(e) => {
                    error = Some(e);
                    false
                }
            }
        });
        if let Some(e) = error {
            Err(e)
        } else {
            Ok(stats)
        }
    }
    pub fn line_ranges(&self, data: &[u8]) -> Result<(Vec<Range<usize>>, Stats), String> {
        let mut ranges = vec![];
        let stats = self.visit_lines(data, |r| {
            ranges.push(r);
            true
        })?;
        Ok((ranges, stats))
    }
}
