#![forbid(unsafe_code)]
mod options;
mod render;
use blood_regex::{Hit, Matcher};
use memchr::memchr;
pub use options::{Mode, Options};
use std::ops::Range;

#[derive(Default)]
pub struct Output {
    pub bytes: Vec<u8>,
    pub matched: bool,
    pub lines: usize,
    pub matches: usize,
    pub searched: usize,
}

pub struct Search {
    pub options: Options,
    matcher: Matcher,
}
impl Search {
    pub fn new(o: Options) -> Result<Self, String> {
        let matcher = if o.patterns.is_empty() {
            Matcher::new(&["[a&&b]".into()], Default::default())?
        } else {
            Matcher::new(&o.patterns, o.regex)?
        };
        Ok(Self {
            options: o,
            matcher,
        })
    }
    pub fn search(
        &self,
        path: &[u8],
        data: &[u8],
        filename: bool,
        number: bool,
    ) -> Result<Output, String> {
        let o = &self.options;
        let mut out = Output {
            searched: data.len(),
            ..Output::default()
        };
        let mut printer = render::Printer::new(o, path, filename, number);
        if o.limit == Some(0) {
            return Ok(out);
        }
        if o.regex.multiline {
            self.multiline(data, &mut printer, &mut out)?;
        } else if !o.invert && !o.null_data && o.before == 0 && o.after == 0 && !o.passthru {
            // Skip rejected lines entirely. Count skipped terminators only for numbered output.
            let mut prev = 0;
            let mut line = 1;
            let mut err = None;
            self.matcher.visit_lines(data, |range| {
                if printer.number || o.mode == Mode::Json {
                    line += memchr::memchr_iter(b'\n', &data[prev..range.start]).count()
                }
                prev = range.start;
                let record = &data[range.clone()];
                let mut hits = vec![];
                if printer.needs_hits() {
                    match self.line_hits(record) {
                        Ok(v) => hits = v,
                        Err(e) => {
                            err = Some(e);
                            return false;
                        }
                    }
                }
                printer.line(&mut out, record, range.start, line, true, &hits);
                !o.quiet
                    && !matches!(o.mode, Mode::With | Mode::Without)
                    && out.lines < o.limit.unwrap_or(usize::MAX)
            })?;
            if let Some(e) = err {
                return Err(e);
            }
        } else {
            self.context(data, &mut printer, &mut out)?;
        }
        printer.finish(&mut out);
        Ok(out)
    }
    fn line_hits(&self, record: &[u8]) -> Result<Vec<Hit>, String> {
        let o = &self.options;
        let term = if o.null_data { 0 } else { 10 };
        let line = record.strip_suffix(&[term]).unwrap_or(record);
        let line = if o.regex.crlf {
            line.strip_suffix(b"\r").unwrap_or(line)
        } else {
            line
        };
        let mut hits = self.matcher.hits(line, o.replacement.as_deref())?;
        if record.len() == line.len() {
            hits.retain(|m| m.span.start != record.len());
        }
        Ok(hits)
    }
    fn context(
        &self,
        data: &[u8],
        printer: &mut render::Printer<'_>,
        out: &mut Output,
    ) -> Result<(), String> {
        use std::collections::VecDeque;
        let o = &self.options;
        let term = if o.null_data { 0 } else { 10 };
        let mut pending = VecDeque::new();
        let mut offset = 0;
        let mut after = 0;
        let mut previous = None;
        let mut remaining = o.limit.unwrap_or(usize::MAX);
        for (index, record) in data.split_inclusive(|b| *b == term).enumerate() {
            let body = record.strip_suffix(&[term]).unwrap_or(record);
            let matched = (remaining > 0 || after > 0) && (self.matcher.is_match(body)? ^ o.invert);
            if matched && remaining > 0 {
                remaining -= 1;
                after = o.after;
                let start = index - pending.len();
                if previous.is_some_and(|last| last + 1 < start) && (o.before != 0 || o.after != 0)
                {
                    printer.group(out)
                }
                for (i, off, line) in pending.drain(..) {
                    let hits = if o.invert {
                        self.line_hits(line)?
                    } else {
                        vec![]
                    };
                    printer.line(out, line, off, i + 1, false, &hits);
                }
            } else if after > 0 {
                after -= 1
            } else if !o.passthru {
                if remaining == 0 {
                    break;
                }
                if o.before > 0 {
                    pending.push_back((index, offset, record));
                    if pending.len() > o.before {
                        pending.pop_front();
                    }
                }
                offset += record.len();
                continue;
            }
            let hits = if matched != o.invert && printer.needs_hits() {
                self.line_hits(record)?
            } else {
                vec![]
            };
            printer.line(out, record, offset, index + 1, matched, &hits);
            previous = Some(index);
            offset += record.len();
            if matched && (o.quiet || matches!(o.mode, Mode::With | Mode::Without)) {
                break;
            }
        }
        Ok(())
    }
    fn multiline(
        &self,
        data: &[u8],
        printer: &mut render::Printer<'_>,
        out: &mut Output,
    ) -> Result<(), String> {
        let o = &self.options;
        let term = if o.null_data { 0 } else { 10 };
        let mut lines = vec![];
        let mut from = 0;
        for line in data.split_inclusive(|b| *b == term) {
            lines.push(from..from + line.len());
            from += line.len()
        }
        let mut match_count = 0;
        let mut groups: Vec<Vec<Hit>> = (0..lines.len()).map(|_| vec![]).collect();
        let mut selected = vec![false; lines.len()];
        let mut hits = self.matcher.hits(data, o.replacement.as_deref())?;
        if !o.invert {
            hits.truncate(o.limit.unwrap_or(usize::MAX));
        }
        if o.mode == Mode::Lines
            && !o.only
            && !o.invert
            && o.replacement.is_some()
            && !o.passthru
            && o.before == 0
            && o.after == 0
        {
            // Adjacent matching records form a single replacement region. A replacement
            // can remove, add, or move line terminators within that region.
            let mut at = 0;
            while at < hits.len() {
                let first = lines.partition_point(|l| l.end <= hits[at].span.start);
                if first == lines.len() {
                    break;
                }
                let mut end = lines[first].end;
                let mut pos = lines[first].start;
                let mut buf = vec![];
                while at < hits.len()
                    && (hits[at].span.start < end
                        || (end < data.len() && !data[end..hits[at].span.start].contains(&term)))
                {
                    let hit = &hits[at];
                    buf.extend_from_slice(&data[pos..hit.span.start]);
                    buf.extend_from_slice(hit.replacement.as_ref().unwrap());
                    pos = hit.span.end;
                    let idx = lines
                        .partition_point(|l| l.end < pos || l.end <= hit.span.start)
                        .min(lines.len() - 1);
                    end = end.max(lines[idx].end);
                    at += 1;
                }
                buf.extend_from_slice(&data[pos..end]);
                let mut off = lines[first].start;
                for (i, line) in buf.split_inclusive(|b| *b == term).enumerate() {
                    printer.line(out, line, off, first + i + 1, true, &[]);
                    off += line.len()
                }
            }
            return Ok(());
        }
        for hit in hits {
            let start = lines.partition_point(|l| l.end <= hit.span.start);
            if start == lines.len() {
                continue;
            }
            match_count += 1;
            let last = lines.partition_point(|l| l.end < hit.span.end).max(start);
            if o.only
                && let Some(replacement) = hit.replacement
            {
                let span = hit.span.start - lines[start].start..hit.span.start - lines[start].start;
                groups[start].push(Hit {
                    span,
                    replacement: Some(replacement),
                });
                selected[start] = true;
                continue;
            }
            for i in start..=last {
                let Range { start: lo, end: hi } = lines[i];
                let end = hi - usize::from(data[hi - 1] == term);
                let l = hit.span.start.max(lo);
                let r = hit.span.end.min(end);
                if o.only && l >= r {
                    continue;
                }
                selected[i] = true;
                groups[i].push(Hit {
                    span: l.min(end) - lo..r.saturating_sub(lo),
                    replacement: hit.replacement.clone(),
                })
            }
        }
        if !o.invert && matches!(o.mode, Mode::Count | Mode::Matches) {
            out.lines = match_count.min(o.limit.unwrap_or(usize::MAX));
            out.matches = out.lines;
            return Ok(());
        }
        let mut show = vec![o.passthru; lines.len()];
        let mut limit = if o.invert {
            o.limit.unwrap_or(usize::MAX)
        } else {
            usize::MAX
        };
        for (i, sel) in selected.iter_mut().enumerate() {
            *sel = (*sel ^ o.invert) && limit > 0;
            if *sel {
                limit -= 1;
                show[i.saturating_sub(o.before)..=i.saturating_add(o.after).min(lines.len() - 1)]
                    .fill(true);
            }
        }
        let mut last = None;
        for (i, l) in lines.into_iter().enumerate() {
            if !show[i] {
                continue;
            }
            if last.is_some_and(|x| x + 1 < i) && (o.before > 0 || o.after > 0) {
                printer.group(out)
            }
            printer.line(
                out,
                &data[l.clone()],
                l.start,
                i + 1,
                selected[i],
                if o.invert { &[] } else { &groups[i] },
            );
            last = Some(i);
        }
        Ok(())
    }
}

pub fn binary_offset(data: &[u8]) -> Option<usize> {
    memchr(0, &data[..data.len().min(65536)])
}
