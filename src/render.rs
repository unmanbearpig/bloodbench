use super::{Mode, Options, Output};
use base64::{Engine, engine::general_purpose::STANDARD};
use blood_regex::Hit;
use serde_json::{Value, json};
use std::io::Write;

fn text(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(s) => json!({"text":s}),
        Err(_) => json!({"bytes":STANDARD.encode(bytes)}),
    }
}
fn event(out: &mut Vec<u8>, kind: &str, data: Value) {
    serde_json::to_writer(&mut *out, &json!({"type":kind,"data":data})).unwrap();
    out.push(10)
}
pub fn stats(out: &Output) -> Value {
    json!({"matched_lines":out.lines,"matches":out.matches,"bytes_searched":out.searched,"bytes_printed":out.bytes.len()})
}
pub(super) struct Printer<'a> {
    o: &'a Options,
    path: &'a [u8],
    filename: bool,
    pub number: bool,
    eol: &'static [u8],
}
impl<'a> Printer<'a> {
    pub fn new(o: &'a Options, path: &'a [u8], filename: bool, number: bool) -> Self {
        Self {
            o,
            path,
            filename: o.filename.unwrap_or(filename),
            number: o.number.unwrap_or(number || o.column),
            eol: if o.null_data {
                b"\0"
            } else if o.regex.crlf {
                b"\r\n"
            } else {
                b"\n"
            },
        }
    }
    pub fn needs_hits(&self) -> bool {
        let o = self.o;
        o.only
            || o.replacement.is_some()
            || o.column
            || o.stats
            || o.color == Some(true)
            || matches!(o.mode, Mode::Matches | Mode::Json)
    }
    pub fn group(&self, out: &mut Output) {
        if self.o.mode != Mode::Lines || self.o.quiet {
            return;
        }
        let sep = self.o.separator.as_deref().unwrap_or("--");
        if !self.o.no_separator {
            out.bytes.extend_from_slice(sep.as_bytes());
            out.bytes.extend_from_slice(self.eol)
        }
    }
    pub fn line(
        &self,
        out: &mut Output,
        record: &[u8],
        offset: usize,
        line: usize,
        matched: bool,
        hits: &[Hit],
    ) {
        let o = self.o;
        if matched {
            out.lines += 1;
            out.matches += if o.invert || hits.is_empty() {
                1
            } else {
                hits.len()
            };
        }
        if o.quiet || !matches!(o.mode, Mode::Lines | Mode::Json) {
            return;
        }
        if o.mode == Mode::Json {
            if out.bytes.is_empty() {
                event(&mut out.bytes, "begin", json!({"path":text(self.path)}))
            }
            let subs:Vec<_>=hits.iter().map(|h|{
                let mut v=json!({"match":text(&record[h.span.clone()]),"start":h.span.start,"end":h.span.end});
                if let Some(r)=&h.replacement{v["replacement"]=text(r)}v
            }).collect();
            event(
                &mut out.bytes,
                if matched { "match" } else { "context" },
                json!({"path":text(self.path),"line_number":line,"absolute_offset":offset,"lines":text(record),"submatches":subs}),
            );
            return;
        }
        let dest = &mut out.bytes;
        if dest.is_empty() && o.heading && self.filename {
            dest.extend_from_slice(self.path);
            dest.extend_from_slice(self.eol)
        }
        let body = record
            .strip_suffix(&[if o.null_data { 0 } else { 10 }])
            .unwrap_or(record);
        let body = if o.regex.crlf {
            body.strip_suffix(b"\r").unwrap_or(body)
        } else {
            body
        };
        let sep = if matched {
            o.field.as_deref().unwrap_or(":").as_bytes()
        } else {
            b"-"
        };
        let emit =
            |dest: &mut Vec<u8>, s: &[u8], col: Option<usize>, byte: usize, actual_len: usize| {
                if self.filename && !o.heading {
                    dest.extend_from_slice(self.path);
                    dest.extend_from_slice(if o.null { b"\0" } else { sep })
                }
                if self.number {
                    write!(dest, "{line}").unwrap();
                    dest.extend_from_slice(sep)
                }
                if o.column
                    && let Some(c) = col
                {
                    write!(dest, "{}", c + 1).unwrap();
                    dest.extend_from_slice(sep)
                }
                if o.offset {
                    write!(dest, "{byte}").unwrap();
                    dest.extend_from_slice(sep)
                }
                let trimmed = if o.trim { s.trim_ascii_start() } else { s };
                let skipped = s.len() - trimmed.len();
                if o.width != 0 && actual_len - skipped > o.width {
                    if o.preview {
                        dest.extend_from_slice(&trimmed[..o.width.min(trimmed.len())]);
                        let more = hits
                            .iter()
                            .filter(|h| h.span.start >= skipped + o.width)
                            .count();
                        write!(dest, " [... {more} more matches]").unwrap()
                    } else if !matched {
                        dest.extend_from_slice(b"[Omitted long context line]")
                    } else if !o.only && (o.replacement.is_some() || o.column) {
                        write!(dest, "[Omitted long line with {} matches]", hits.len()).unwrap()
                    } else {
                        dest.extend_from_slice(b"[Omitted long matching line]")
                    }
                } else {
                    dest.extend_from_slice(trimmed)
                }
                dest.extend_from_slice(self.eol);
            };
        if o.only && !hits.is_empty() && (matched != o.invert) {
            let mut delta = 0isize;
            for h in hits {
                let s = h.replacement.as_deref().unwrap_or(&record[h.span.clone()]);
                let col = h.span.start.saturating_add_signed(delta);
                emit(dest, s, Some(col), offset + col, s.len());
                delta += s.len() as isize - h.span.len() as isize;
            }
            return;
        }
        let mut buf = vec![];
        let rendered = if (o.replacement.is_some() || o.color == Some(true)) && !hits.is_empty() {
            let mut pos = 0;
            for h in hits {
                let start = h.span.start.min(body.len());
                buf.extend_from_slice(&body[pos..start]);
                if o.color == Some(true) {
                    buf.extend_from_slice(b"\x1b[0m\x1b[1m\x1b[31m")
                }
                buf.extend_from_slice(h.replacement.as_deref().unwrap_or(&record[h.span.clone()]));
                if o.color == Some(true) {
                    buf.extend_from_slice(b"\x1b[0m")
                }
                pos = h.span.end.min(body.len())
            }
            buf.extend_from_slice(&body[pos..]);
            buf.as_slice()
        } else {
            body
        };
        let len = rendered.len() + record.len() - body.len();
        if o.vimgrep && !hits.is_empty() {
            let mut delta = 0isize;
            for h in hits {
                let column = h.span.start.saturating_add_signed(delta);
                emit(dest, rendered, Some(column), offset + column, len);
                if let Some(v) = &h.replacement {
                    delta += v.len() as isize - h.span.len() as isize
                }
            }
        } else {
            emit(
                dest,
                rendered,
                hits.first().map(|h| h.span.start),
                offset,
                len,
            )
        }
    }
    pub fn finish(&self, out: &mut Output) {
        let o = self.o;
        out.matched = if o.mode == Mode::Without {
            out.lines == 0
        } else {
            out.lines > 0
        };
        if o.quiet {
            return;
        }
        match o.mode {
            Mode::With | Mode::Without if out.matched => {
                out.bytes.extend_from_slice(self.path);
                out.bytes
                    .extend_from_slice(if o.null { b"\0" } else { self.eol })
            }
            Mode::Count | Mode::Matches if out.matched || o.zero => {
                if self.filename {
                    out.bytes.extend_from_slice(self.path);
                    out.bytes
                        .extend_from_slice(if o.null { b"\0" } else { b":" })
                }
                let n = if o.only || o.mode == Mode::Matches {
                    out.matches
                } else {
                    out.lines
                };
                write!(out.bytes, "{n}").unwrap();
                out.bytes.extend_from_slice(self.eol)
            }
            Mode::Json if !out.bytes.is_empty() => {
                let s = stats(out);
                event(
                    &mut out.bytes,
                    "end",
                    json!({"path":text(self.path),"binary_offset":null,"stats":s}),
                )
            }
            _ => (),
        }
    }
}
