// Ported from apps/bgrep/search/human.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/search/human.blood:8
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct HumanHit {
    pub matched_lines: usize,
    pub last_full_end: usize,
    pub counted_at: usize,
    pub number: usize,
    pub matches: usize,
}

// apps/bgrep/search/human.blood:20
#[inline]
pub fn emit_unmatched_gap(
    mut s: &mut InvertHumanSink,
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
) -> bool {
    if (from >= to) {
        return false;
    };
    if !((*s).trim) && !((*s).show_path) && !((*s).show_line) && (matches!((*s).limit, None)) {
        let mut seg: &[u8] = (&(data)[from..to]);
        let mut nl_c: usize = count_byte_avx2(seg, NL);
        let mut trailing: bool = ((seg)[(seg.len() - 1)] != NL);
        (*s).matched_lines = ((*s).matched_lines + if trailing { (nl_c + 1) } else { nl_c });
        ((*s).out).extend_from_slice(seg);
        if trailing {
            ((*s).out).push(NL);
        };
        (*s).last_full_end = to;
        return false;
    };
    let mut at: usize = from;
    while (at < to) {
        let mut nl: usize = std_bytes_find_byte(&(data), at, to, NL);
        let mut full_end: usize = if (nl < to) { (nl + 1) } else { to };
        if (*s).show_path {
            let mut shown: &[u8] = ((*s).path).as_slice();
            ((*s).out).extend_from_slice(shown);
            let mut sep: &[u8] = ((*s).sep).as_slice();
            ((*s).out).extend_from_slice(sep);
        };
        if (*s).show_line {
            push_u64_direct(&mut ((*s).out), (*s).number);
            let mut sep: &[u8] = ((*s).sep).as_slice();
            ((*s).out).extend_from_slice(sep);
        };
        let mut body_end: usize = if (nl < to) { nl } else { full_end };
        let mut tstart: usize = at;
        if (*s).trim {
            while (tstart < body_end) && is_trim_ws((data)[tstart]) {
                tstart += 1;
            }
        };
        ((*s).out).extend_from_slice(&(&(data)[tstart..full_end]));
        if (full_end == to) && ((data)[(full_end - 1)] != NL) {
            ((*s).out).push(NL);
        };
        (*s).matched_lines = ((*s).matched_lines + 1);
        (*s).last_full_end = full_end;
        if (nl < to) {
            (*s).number = ((*s).number + 1);
        };
        if reached_limit((*s).matched_lines, (*s).limit) {
            return true;
        };
        at = full_end;
    }
    false
}

// apps/bgrep/search/human.blood:66
pub fn scan_invert_byte_avx2(
    mut data: &[u8],
    mut b0: u8,
    mut b1: u8,
    mut path: &[u8],
    mut sep: &str,
    mut show_path: bool,
    mut show_line: bool,
    mut first_line: usize,
    mut limit: Option<usize>,
    mut out_in: Bytes,
) -> (HumanHit, Bytes) {
    let mut out: Bytes = out_in.clone();
    let mut plain_bulk: bool = (!(show_path) && !(show_line));
    let mut has_limit: bool = matches!(limit, Some(_));
    let mut lim_n: usize = match limit {
        None => 0,
        Some(n) => n,
    };
    let mut fold_two: bool = (b0 != b1);
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    let mut vb0: Lane<32> = Lane::<32>::splat(b0);
    let mut vb1: Lane<32> = Lane::<32>::splat(b1);
    let mut line_start: usize = 0;
    let mut run_start: usize = 0;
    let mut in_run: bool = false;
    let mut line_has_hit: bool = false;
    let mut line_no: usize = first_line;
    let mut matched_lines: usize = 0;
    let mut last_full_end: usize = 0;
    let mut pos: usize = 0;
    while ((pos + 32) <= data.len()) {
        let mut v: Lane<32> = Lane::<32>::load(data, pos);
        let mut nl_m: u32 = ((v).eqv(vnl)).bitmask();
        let mut hit_m: usize = ((if fold_two {
            (((v).eqv(vb0)) | ((v).eqv(vb1))).bitmask()
        } else {
            ((v).eqv(vb0)).bitmask()
        }) as usize);
        if (nl_m == 0u32) {
            if (hit_m != 0) {
                line_has_hit = true;
            };
            pos += 32;
            continue;
        };
        let mut prev_bit: usize = 0;
        while (nl_m != 0u32) {
            let mut tz: usize = ((nl_m).trailing_zeros() as usize);
            let mut span_mask: usize = ((1usize << tz) - (1usize << prev_bit));
            let mut hit: bool = (line_has_hit || ((hit_m & span_mask) != 0));
            let mut full_end: usize = ((pos + tz) + 1);
            if !(hit) {
                matched_lines += 1;
                last_full_end = full_end;
                if plain_bulk {
                    if !(in_run) {
                        run_start = line_start;
                        in_run = true;
                    };
                } else {
                    if show_path {
                        (out).extend_from_slice(path);
                        (out).extend_from_slice((sep).as_bytes());
                    };
                    if show_line {
                        push_u64_direct(&mut (out), line_no);
                        (out).extend_from_slice((sep).as_bytes());
                    };
                    (out).extend_from_slice(&(&(data)[line_start..full_end]));
                };
                if has_limit && (matched_lines >= lim_n) {
                    if in_run {
                        (out).extend_from_slice(&(&(data)[run_start..full_end]));
                    };
                    return (
                        HumanHit {
                            matched_lines: matched_lines,
                            last_full_end: last_full_end,
                            counted_at: full_end,
                            number: (line_no + 1),
                            matches: 0usize,
                        },
                        out.clone(),
                    );
                };
            } else if in_run {
                (out).extend_from_slice(&(&(data)[run_start..line_start]));
                in_run = false;
            };
            line_start = full_end;
            line_has_hit = false;
            line_no += 1;
            prev_bit = (tz + 1);
            nl_m = (nl_m & (nl_m - 1u32));
        }
        if (prev_bit < 32) && ((hit_m >> prev_bit) != 0) {
            line_has_hit = true;
        };
        pos += 32;
    }
    while (pos < data.len()) {
        let mut c: u8 = (data)[pos];
        if (c == NL) {
            let mut full_end: usize = (pos + 1);
            if !(line_has_hit) {
                matched_lines += 1;
                last_full_end = full_end;
                if plain_bulk {
                    if !(in_run) {
                        run_start = line_start;
                        in_run = true;
                    };
                } else {
                    if show_path {
                        (out).extend_from_slice(path);
                        (out).extend_from_slice((sep).as_bytes());
                    };
                    if show_line {
                        push_u64_direct(&mut (out), line_no);
                        (out).extend_from_slice((sep).as_bytes());
                    };
                    (out).extend_from_slice(&(&(data)[line_start..full_end]));
                };
                if has_limit && (matched_lines >= lim_n) {
                    if in_run {
                        (out).extend_from_slice(&(&(data)[run_start..full_end]));
                    };
                    return (
                        HumanHit {
                            matched_lines: matched_lines,
                            last_full_end: last_full_end,
                            counted_at: full_end,
                            number: (line_no + 1),
                            matches: 0usize,
                        },
                        out.clone(),
                    );
                };
            } else if in_run {
                (out).extend_from_slice(&(&(data)[run_start..line_start]));
                in_run = false;
            };
            line_start = full_end;
            line_has_hit = false;
            line_no += 1;
        } else if ((c == b0) || (fold_two && (c == b1))) {
            line_has_hit = true;
        };
        pos += 1;
    }
    if (line_start < data.len()) {
        if !(line_has_hit) {
            matched_lines += 1;
            last_full_end = data.len();
            if plain_bulk {
                let mut rs: usize = if in_run { run_start } else { line_start };
                (out).extend_from_slice(&(&(data)[rs..data.len()]));
                (out).push(NL);
                in_run = false;
            } else {
                if show_path {
                    (out).extend_from_slice(path);
                    (out).extend_from_slice((sep).as_bytes());
                };
                if show_line {
                    push_u64_direct(&mut (out), line_no);
                    (out).extend_from_slice((sep).as_bytes());
                };
                (out).extend_from_slice(&(&(data)[line_start..data.len()]));
                (out).push(NL);
            };
        } else if in_run {
            (out).extend_from_slice(&(&(data)[run_start..line_start]));
            in_run = false;
        };
    };
    if in_run {
        (out).extend_from_slice(&(&(data)[run_start..line_start]));
    };
    (
        HumanHit {
            matched_lines: matched_lines,
            last_full_end: last_full_end,
            counted_at: data.len(),
            number: line_no,
            matches: 0usize,
        },
        out.clone(),
    )
}

// apps/bgrep/search/human.blood:214
pub fn count_invert_byte_avx2(mut data: &[u8], mut b0: u8, mut b1: u8) -> usize {
    let mut fold_two: bool = (b0 != b1);
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    let mut vb0: Lane<32> = Lane::<32>::splat(b0);
    let mut vb1: Lane<32> = Lane::<32>::splat(b1);
    let mut line_start: usize = 0;
    let mut line_has_hit: bool = false;
    let mut non_match: usize = 0;
    let mut pos: usize = 0;
    while ((pos + 32) <= data.len()) {
        let mut v: Lane<32> = Lane::<32>::load(data, pos);
        let mut nl_m: u32 = ((v).eqv(vnl)).bitmask();
        let mut hit_m: usize = ((if fold_two {
            (((v).eqv(vb0)) | ((v).eqv(vb1))).bitmask()
        } else {
            ((v).eqv(vb0)).bitmask()
        }) as usize);
        if (nl_m == 0u32) {
            if (hit_m != 0) {
                line_has_hit = true;
            };
            pos += 32;
            continue;
        };
        let mut prev_bit: usize = 0;
        while (nl_m != 0u32) {
            let mut tz: usize = ((nl_m).trailing_zeros() as usize);
            let mut span_mask: usize = ((1usize << tz) - (1usize << prev_bit));
            if !(line_has_hit) && ((hit_m & span_mask) == 0) {
                non_match += 1;
            };
            line_start = ((pos + tz) + 1);
            line_has_hit = false;
            prev_bit = (tz + 1);
            nl_m = (nl_m & (nl_m - 1u32));
        }
        if (prev_bit < 32) && ((hit_m >> prev_bit) != 0) {
            line_has_hit = true;
        };
        pos += 32;
    }
    while (pos < data.len()) {
        let mut c: u8 = (data)[pos];
        if (c == NL) {
            if !(line_has_hit) {
                non_match += 1;
            };
            line_start = (pos + 1);
            line_has_hit = false;
        } else if ((c == b0) || (fold_two && (c == b1))) {
            line_has_hit = true;
        };
        pos += 1;
    }
    if (line_start < data.len()) && !(line_has_hit) {
        non_match += 1;
    };
    non_match
}

// apps/bgrep/search/human.blood:264
pub fn single_byte_invert_pair(mut e: &Engine, mut word: bool) -> Option<(u8, u8)> {
    if word {
        return None;
    };
    match (*e).clone() {
        Engine::Literal {
            needle: needle,
            fold: fold,
            ..
        } => {
            if ((needle).len() != 1) {
                return None;
            };
            let mut b: u8 = (needle)[0];
            if (b == NL) {
                return None;
            };
            if !(fold) {
                return Some((b, b));
            };
            if (b >= 128u8) {
                return None;
            };
            let mut lo: u8 = std_text_ascii_lower(b);
            if ((lo == b's') || (lo == b'k')) {
                return None;
            };
            let mut hi: u8 = if (lo >= b'a') && (lo <= b'z') {
                (lo - 32u8)
            } else {
                lo
            };
            Some((lo, hi))
        }
        _ => None,
    }
}

// apps/bgrep/search/human.blood:283
#[derive(Clone, Debug, PartialEq)]
pub struct InvertHumanSink {
    pub out: Bytes,
    pub path: Bytes,
    pub sep: Bytes,
    pub show_path: bool,
    pub show_line: bool,
    pub trim: bool,
    pub cursor: usize,
    pub number: usize,
    pub matched_lines: usize,
    pub last_full_end: usize,
    pub stopped: bool,
    pub limit: Option<usize>,
}

// apps/bgrep/search/human.blood:301
#[inline]
pub fn invert_skip_line(
    mut s: &mut InvertHumanSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
) -> bool {
    if (*s).stopped {
        return true;
    };
    if (start > (*s).cursor) {
        if {
            let a_2 = (*s).cursor;
            emit_unmatched_gap(&mut (*s), data, a_2, start)
        } {
            (*s).cursor = (*s).last_full_end;
            (*s).stopped = true;
            return true;
        };
    };
    let mut full_end: usize = if (line_end < data.len()) {
        (line_end + 1)
    } else {
        data.len()
    };
    if (full_end > (*s).cursor) {
        if (*s).show_line && (line_end < data.len()) {
            (*s).number += 1;
        };
        (*s).cursor = full_end;
    };
    false
}

// apps/bgrep/search/human.blood:320
#[inline]
pub fn InvertHumanSink_on_span(
    mut s: &mut InvertHumanSink,
    mut data: &[u8],
    mut at: usize,
    mut end: usize,
    mut _spans: bool,
    mut _limit: Option<usize>,
) -> usize {
    let mut start: usize = if (at <= (*s).cursor) {
        (*s).cursor
    } else if (std_bytes_find_byte(&(data), (*s).cursor, at, NL) >= at) {
        (*s).cursor
    } else {
        line_begin(data, at)
    };
    let mut line_end: usize = std_bytes_find_byte(&(data), end, data.len(), NL);
    if invert_skip_line(&mut (*s), data, start, line_end) {
        return data.len();
    };
    (*s).cursor
}

// apps/bgrep/search/human.blood:333
pub fn InvertHumanSink_on_empty(
    mut s: &mut InvertHumanSink,
    mut data: &[u8],
    mut _spans: bool,
    mut _byte_mode: bool,
    mut _limit: Option<usize>,
) -> () {
    if (*s).show_line {
        (*s).number += count_byte_avx2(&(&(data)[(*s).cursor..data.len()]), NL);
    };
    (*s).cursor = data.len();
}

// apps/bgrep/search/human.blood:339
#[inline]
pub fn InvertHumanSink_on_regex_line(
    mut s: &mut InvertHumanSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut _limit: Option<usize>,
) -> bool {
    let mut te: usize = crlf_text_end(data, start, line_end, flags.crlf);
    if !(regex_line_is_match_anchored(
        &(&(data)[start..te]),
        &(*m),
        &(*ascii_m),
        &(*anchor),
        flags.anchor_hit,
    )) {
        return false;
    };
    invert_skip_line(&mut (*s), data, start, line_end)
}

// apps/bgrep/search/human.blood:346
#[inline]
pub fn InvertHumanSink_on_regex_tail(
    mut s: &mut InvertHumanSink,
    mut data: &[u8],
    mut from: usize,
    mut p: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut _limit: Option<usize>,
) -> bool {
    let mut te: usize = crlf_text_end(data, p, line_end, flags.crlf);
    if !(regex_line_is_match(&(&(data)[p..te]), &(*m), &(*ascii_m))) {
        return false;
    };
    let mut start: usize = if ((p == from) || ((data)[(p - 1)] == NL)) {
        p
    } else {
        line_begin(data, p)
    };
    invert_skip_line(&mut (*s), data, start, line_end)
}

// apps/bgrep/search/human.blood:356
pub fn display_path(mut path: &[u8], mut show: bool) -> Bytes {
    if !(show) {
        return Vec::<u8>::new();
    };
    let mut out: Bytes = Vec::<u8>::with_capacity(path.len());
    (out).extend_from_slice(path);
    out.clone()
}

// apps/bgrep/search/human.blood:365
pub fn display_sep(mut sep: &str, mut show: bool) -> Bytes {
    if !(show) {
        return Vec::<u8>::new();
    };
    owned_text(sep)
}

// apps/bgrep/search/human.blood:370
pub fn scan_invert_human_block(
    mut data: &[u8],
    mut path: &[u8],
    mut first_line: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut out: &mut Bytes,
) -> Result<HumanHit, Errno> {
    Ok({
        if !((*opts).trim)
            && let Some(pair) = (single_byte_invert_pair(&(*e), (*opts).word))
        {
            let mut taken: Bytes = (*out).clone();
            (*out) = Vec::<u8>::new();
            let (hit, ret_out) = scan_invert_byte_avx2(
                data,
                pair.0,
                pair.1,
                path,
                &((*opts).field_sep),
                (*opts).with_filename,
                (*opts).line_number,
                first_line,
                limit,
                taken.clone(),
            );
            (*out) = ret_out.clone();
            return Ok(hit);
        };
        let mut flags: MatchFlags = MatchFlags {
            fold: (*opts).ignore_case,
            word: (*opts).word,
            spans: false,
            crlf: (*opts).crlf,
            ascii_fold: query_no_unicode(&(*opts)),
            pike_spans: false,
            anchor_hit: usize::MAX,
        };
        let mut taken: Bytes = (*out).clone();
        (*out) = Vec::<u8>::new();
        let mut isink: InvertHumanSink = InvertHumanSink {
            out: taken.clone(),
            path: display_path(path, (*opts).with_filename),
            sep: display_sep(
                &((*opts).field_sep),
                ((*opts).with_filename || (*opts).line_number),
            ),
            show_path: (*opts).with_filename,
            show_line: (*opts).line_number,
            trim: (*opts).trim,
            cursor: 0,
            number: first_line,
            matched_lines: 0,
            last_full_end: 0,
            stopped: false,
            limit: limit,
        };
        let mut err_code: i32 = match (|| -> Result<_, Errno> {
            Ok({
                let _ = (drive_engine(data, &(*e), flags, None, &mut (isink)))?;
                0
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => code,
        };
        if (err_code != 0) {
            let mut ret_out: Bytes = isink.out.clone();
            (*out) = ret_out.clone();
            return Err(Errno { code: err_code });
        };
        if !(isink.stopped) && (isink.cursor < data.len()) {
            let mut hit_lim: bool = {
                let a_2 = isink.cursor;
                emit_unmatched_gap(&mut (isink), data, a_2, data.len())
            };
            isink.cursor = if hit_lim {
                isink.last_full_end
            } else {
                data.len()
            };
        };
        let mut counted_at: usize = if (*opts).line_number { isink.cursor } else { 0 };
        let mut hit: HumanHit = HumanHit {
            matched_lines: isink.matched_lines,
            last_full_end: isink.last_full_end,
            counted_at: counted_at,
            number: isink.number,
            matches: 0usize,
        };
        let mut ret_out: Bytes = isink.out.clone();
        (*out) = ret_out.clone();
        hit
    })
}

// apps/bgrep/search/human.blood:418
pub fn scan_human_block(
    mut data: &[u8],
    mut path: &[u8],
    mut first_line: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut out: Bytes,
) -> Result<(HumanHit, Bytes), Errno> {
    Ok({
        if (budget_spent(limit) || (data.len() == 0)) {
            return Ok((
                HumanHit {
                    matched_lines: 0,
                    last_full_end: 0,
                    counted_at: 0,
                    number: first_line,
                    matches: 0usize,
                },
                out.clone(),
            ));
        };
        if (*opts).invert {
            let mut inv_out: Bytes = out.clone();
            let mut hit: HumanHit = (scan_invert_human_block(
                data,
                path,
                first_line,
                &(*opts),
                &(*e),
                limit,
                &mut (inv_out),
            ))?;
            return Ok((hit, inv_out.clone()));
        };
        let mut flags: MatchFlags = MatchFlags {
            fold: (*opts).ignore_case,
            word: (*opts).word,
            spans: false,
            crlf: (*opts).crlf,
            ascii_fold: query_no_unicode(&(*opts)),
            pike_spans: false,
            anchor_hit: usize::MAX,
        };
        let mut need_sep: bool = ((*opts).with_filename || (*opts).line_number);
        let mut sep_byte: u8 = if need_sep && ((*opts).field_sep.len() == 1) {
            ((*opts).field_sep).as_bytes()[0]
        } else {
            0u8
        };
        let mut sep_buf: Bytes = if need_sep && (sep_byte == 0u8) {
            display_sep(&((*opts).field_sep), true)
        } else {
            Vec::<u8>::new()
        };
        let mut hs: HumanSink = HumanSink {
            out: out.clone(),
            path: display_path(path, (*opts).with_filename),
            sep_byte: sep_byte,
            sep: sep_buf.clone(),
            show_path: (*opts).with_filename,
            show_line: (*opts).line_number,
            trim: (*opts).trim,
            counted_at: 0,
            number: first_line,
            matched_lines: 0,
            last_full_end: 0,
            path_sep_added: false,
        };
        let _ = (drive_engine(data, &(*e), flags, limit, &mut (hs)))?;
        let mut hit: HumanHit = HumanHit {
            matched_lines: hs.matched_lines,
            last_full_end: hs.last_full_end,
            counted_at: hs.counted_at,
            number: hs.number,
            matches: 0usize,
        };
        (hit, hs.out.clone())
    })
}

// apps/bgrep/search/human.blood:455
pub fn scan_only_match_block_reuse(
    mut data: &[u8],
    mut path_buf: &mut Bytes,
    mut first_line: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut out: &mut Bytes,
) -> Result<HumanHit, Errno> {
    Ok({
        let mut orig_len: usize = (*path_buf).len();
        let mut flags: MatchFlags = MatchFlags {
            fold: (*opts).ignore_case,
            word: (*opts).word,
            spans: true,
            pike_spans: opts_needs_pike_spans(&(*opts), &(*e)),
            crlf: (*opts).crlf,
            ascii_fold: query_no_unicode(&(*opts)),
            anchor_hit: usize::MAX,
        };
        let mut need_sep: bool = ((*opts).with_filename || (*opts).line_number);
        let mut sep_byte: u8 = if need_sep && ((*opts).field_sep.len() == 1) {
            ((*opts).field_sep).as_bytes()[0]
        } else {
            0u8
        };
        let mut sep: Bytes = if need_sep && (sep_byte == 0u8) {
            display_sep(&((*opts).field_sep), true)
        } else {
            Vec::<u8>::new()
        };
        let mut taken_out: Bytes = (*out).clone();
        (*out) = Vec::<u8>::new();
        let mut taken_path: Bytes = (*path_buf).clone();
        (*path_buf) = Vec::<u8>::new();
        let mut oms: OnlyMatchSink = OnlyMatchSink {
            out: taken_out.clone(),
            path: taken_path.clone(),
            sep_byte: sep_byte,
            sep: sep.clone(),
            show_path: (*opts).with_filename,
            show_line: (*opts).line_number,
            counted_at: 0,
            number: first_line,
            matched_lines: 0,
            last_line_end: 0,
            last_full_end: 0,
            has_open: false,
            full: false,
            spans_buf: Vec::<rx_Span>::new(),
            path_sep_added: false,
            matches: 0usize,
        };
        let mut res: Result<(), i32> = match (|| -> Result<_, Errno> {
            Ok({
                let _ = (drive_engine(data, &(*e), flags, limit, &mut (oms)))?;
                Ok(())
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        let mut hit: HumanHit = HumanHit {
            matched_lines: oms.matched_lines,
            last_full_end: oms.last_full_end,
            counted_at: oms.counted_at,
            number: oms.number,
            matches: oms.matches,
        };
        let mut ro: Bytes = oms.out.clone();
        let mut rp: Bytes = oms.path.clone();
        (rp).truncate(orig_len);
        (*out) = ro.clone();
        (*path_buf) = rp.clone();
        match res.clone() {
            Ok(_) => hit,
            Err(code) => return Err(Errno { code: code }),
        }
    })
}

// apps/bgrep/search/human.blood:477
pub fn scan_human_block_reuse(
    mut data: &[u8],
    mut path_buf: &mut Bytes,
    mut first_line: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut out: &mut Bytes,
) -> Result<HumanHit, Errno> {
    Ok({
        if (budget_spent(limit) || (data.len() == 0)) {
            return Ok(HumanHit {
                matched_lines: 0,
                last_full_end: 0,
                counted_at: 0,
                number: first_line,
                matches: 0usize,
            });
        };
        if (*opts).only_matching {
            return Ok((scan_only_match_block_reuse(
                data,
                &mut (*path_buf),
                first_line,
                &(*opts),
                &(*e),
                limit,
                &mut (*out),
            ))?);
        };
        if (*opts).invert {
            return Ok((scan_invert_human_block(
                data,
                &((*path_buf).as_slice()),
                first_line,
                &(*opts),
                &(*e),
                limit,
                &mut (*out),
            ))?);
        };
        let mut orig_path_len: usize = (*path_buf).len();
        let mut flags: MatchFlags = MatchFlags {
            fold: (*opts).ignore_case,
            word: (*opts).word,
            spans: false,
            crlf: (*opts).crlf,
            ascii_fold: query_no_unicode(&(*opts)),
            pike_spans: false,
            anchor_hit: usize::MAX,
        };
        let mut need_sep: bool = ((*opts).with_filename || (*opts).line_number);
        let mut sep_byte: u8 = if need_sep && ((*opts).field_sep.len() == 1) {
            ((*opts).field_sep).as_bytes()[0]
        } else {
            0u8
        };
        let mut sep_buf: Bytes = if need_sep && (sep_byte == 0u8) {
            display_sep(&((*opts).field_sep), true)
        } else {
            Vec::<u8>::new()
        };
        let mut taken_out: Bytes = (*out).clone();
        (*out) = Vec::<u8>::new();
        let mut taken_path: Bytes = (*path_buf).clone();
        (*path_buf) = Vec::<u8>::new();
        let mut hs: HumanSink = HumanSink {
            out: taken_out.clone(),
            path: taken_path.clone(),
            sep_byte: sep_byte,
            sep: sep_buf.clone(),
            show_path: (*opts).with_filename,
            show_line: (*opts).line_number,
            trim: (*opts).trim,
            counted_at: 0,
            number: first_line,
            matched_lines: 0,
            last_full_end: 0,
            path_sep_added: false,
        };
        let mut drive_res: Result<(), i32> = match (|| -> Result<_, Errno> {
            Ok({
                let _ = (drive_engine(data, &(*e), flags, limit, &mut (hs)))?;
                Ok(())
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        let mut hit: HumanHit = HumanHit {
            matched_lines: hs.matched_lines,
            last_full_end: hs.last_full_end,
            counted_at: hs.counted_at,
            number: hs.number,
            matches: 0usize,
        };
        let mut ret_out: Bytes = hs.out.clone();
        let mut ret_path: Bytes = hs.path.clone();
        (ret_path).truncate(orig_path_len);
        (*out) = ret_out.clone();
        (*path_buf) = ret_path.clone();
        match drive_res.clone() {
            Ok(_) => hit,
            Err(code) => return Err(Errno { code: code }),
        }
    })
}

// apps/bgrep/search/human.blood:534
pub fn invert(mut data: &[u8], mut found: &Scan, mut limit: Option<usize>) -> Scan {
    let mut out: Vec<LineMatch> = Vec::<LineMatch>::new();
    if budget_spent(limit) {
        return Scan {
            lines: out.clone(),
            binary: false,
        };
    };
    let mut at: usize = 0;
    let mut number: usize = 1;
    let mut k: usize = 0;
    while (at < data.len()) {
        let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), NL);
        let mut full_end: usize = if (end < data.len()) { (end + 1) } else { end };
        if (k < ((*found).lines).len()) && ((((*found).lines)[k]).number == number) {
            k = (k + 1);
        } else {
            (out).push(LineMatch {
                number: number,
                start: at,
                text_end: end,
                full_end: full_end,
                matches: Vec::<Submatch>::new(),
            });
            if reached_limit((out).len(), limit) {
                break;
            };
        };
        if (full_end == end) && (end == data.len()) {
            break;
        };
        at = full_end;
        number = (number + 1);
    }
    Scan {
        lines: out.clone(),
        binary: false,
    }
}
