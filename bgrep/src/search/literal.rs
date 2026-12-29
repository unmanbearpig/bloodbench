// Ported from apps/bgrep/search/literal.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/search/literal.blood:9
pub trait MatchSink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize;
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> ();
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool;
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool;
}
impl MatchSink for HumanSink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize {
        HumanSink_on_span(arg0, arg1, arg2, arg3, arg4, arg5)
    }
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> () {
        HumanSink_on_empty(arg0, arg1, arg2, arg3, arg4)
    }
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        HumanSink_on_regex_line(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        HumanSink_on_regex_tail(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
}
impl MatchSink for CollectSink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize {
        CollectSink_on_span(arg0, arg1, arg2, arg3, arg4, arg5)
    }
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> () {
        CollectSink_on_empty(arg0, arg1, arg2, arg3, arg4)
    }
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        CollectSink_on_regex_line(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        CollectSink_on_regex_tail(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
}
impl MatchSink for CountSink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize {
        CountSink_on_span(arg0, arg1, arg2, arg3, arg4, arg5)
    }
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> () {
        CountSink_on_empty(arg0, arg1, arg2, arg3, arg4)
    }
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        CountSink_on_regex_line(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        CountSink_on_regex_tail(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
}
impl MatchSink for OnlyMatchSink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize {
        OnlyMatchSink_on_span(arg0, arg1, arg2, arg3, arg4, arg5)
    }
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> () {
        OnlyMatchSink_on_empty(arg0, arg1, arg2, arg3, arg4)
    }
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        OnlyMatchSink_on_regex_line(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        OnlyMatchSink_on_regex_tail(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
}
impl MatchSink for InvertHumanSink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize {
        InvertHumanSink_on_span(arg0, arg1, arg2, arg3, arg4, arg5)
    }
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> () {
        InvertHumanSink_on_empty(arg0, arg1, arg2, arg3, arg4)
    }
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        InvertHumanSink_on_regex_line(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        InvertHumanSink_on_regex_tail(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
}
#[cfg(test)]
impl MatchSink for AdaptiveSpySink {
    fn on_span(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: bool,
        arg5: Option<usize>,
    ) -> usize {
        AdaptiveSpySink_on_span(arg0, arg1, arg2, arg3, arg4, arg5)
    }
    fn on_empty(arg0: &mut Self, arg1: &[u8], arg2: bool, arg3: bool, arg4: Option<usize>) -> () {
        AdaptiveSpySink_on_empty(arg0, arg1, arg2, arg3, arg4)
    }
    fn on_regex_line(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: &rx_Matcher,
        arg5: &Option<rx_Matcher>,
        arg6: &Option<AnchorWindow>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        AdaptiveSpySink_on_regex_line(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
    fn on_regex_tail(
        arg0: &mut Self,
        arg1: &[u8],
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: &rx_Matcher,
        arg6: &Option<rx_Matcher>,
        arg7: MatchFlags,
        arg8: Option<usize>,
    ) -> bool {
        AdaptiveSpySink_on_regex_tail(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
}

// apps/bgrep/search/literal.blood:20
#[inline(always)]
pub fn find_nl_in(mut data: &[u8], mut from: usize, mut to: usize) -> usize {
    if ((from >= to) || (to > (data).len())) {
        return to;
    };
    let mut s: &[u8] = (&(data)[from..to]);
    let mut len: usize = (s).len();
    let mut at: usize = 0usize;
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    while ((len - at) >= 32usize) {
        let mut m: u32 = ((Lane::<32>::load(s, at)).eqv(vnl)).bitmask();
        if (m != 0u32) {
            return ((from + at) + ((m as usize).trailing_zeros() as usize));
        };
        at += 32usize;
    }
    if (at < len) {
        if (len >= 32usize) {
            let mut base: usize = (len - 32usize);
            let mut m: usize = (((Lane::<32>::load(s, base)).eqv(vnl)).bitmask() as usize);
            let mut bits: usize = (m >> (at - base));
            if (bits != 0usize) {
                return ((from + at) + ((bits).trailing_zeros() as usize));
            };
            return to;
        } else if (to >= 32usize) {
            let mut base: usize = (to - 32usize);
            let mut m: usize = (((Lane::<32>::load(data, base)).eqv(vnl)).bitmask() as usize);
            let mut bits: usize = (m >> ((from + at) - base));
            if (bits != 0usize) {
                return ((from + at) + ((bits).trailing_zeros() as usize));
            };
            return to;
        };
        while (at < len) {
            if ((s)[at] == NL) {
                return (from + at);
            };
            at += 1usize;
        }
    };
    to
}

// apps/bgrep/search/literal.blood:55
#[inline(always)]
pub fn count_nl_between(mut data: &[u8], mut from: usize, mut to: usize) -> usize {
    if ((from >= to) || (to > (data).len())) {
        return 0usize;
    };
    let mut s: &[u8] = (&(data)[from..to]);
    let mut len: usize = (s).len();
    if (len >= 8192usize) {
        return count_byte_avx2(s, NL);
    };
    let mut at: usize = 0usize;
    let mut n: usize = 0usize;
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    if (len >= 64usize) {
        let mut limit64: usize = (len - 64usize);
        while (at <= limit64) {
            let mut m0: u32 = ((Lane::<32>::load(s, at)).eqv(vnl)).bitmask();
            let mut m1: u32 = ((Lane::<32>::load(s, (at + 32usize))).eqv(vnl)).bitmask();
            n += (((m0 as usize) | ((m1 as usize) << 32usize)).count_ones() as usize);
            at += 64usize;
        }
    };
    while ((len - at) >= 32usize) {
        let mut m: u32 = ((Lane::<32>::load(s, at)).eqv(vnl)).bitmask();
        n += ((m).count_ones() as usize);
        at += 32usize;
    }
    if (at < len) {
        if (len >= 32usize) {
            let mut base: usize = (len - 32usize);
            let mut m: usize = (((Lane::<32>::load(s, base)).eqv(vnl)).bitmask() as usize);
            n += ((m >> (at - base)).count_ones() as usize);
        } else if (to >= 32usize) {
            let mut base: usize = (to - 32usize);
            let mut m: usize = (((Lane::<32>::load(data, base)).eqv(vnl)).bitmask() as usize);
            n += ((m >> ((from + at) - base)).count_ones() as usize);
        } else {
            while (at < len) {
                if ((s)[at] == NL) {
                    n += 1usize;
                };
                at += 1usize;
            }
        };
    };
    n
}

// apps/bgrep/search/literal.blood:95
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct CountSink {
    pub count: usize,
}

// apps/bgrep/search/literal.blood:101
#[inline]
pub fn CountSink_on_span(
    mut s: &mut CountSink,
    mut data: &[u8],
    mut _at: usize,
    mut end: usize,
    mut _spans: bool,
    mut limit: Option<usize>,
) -> usize {
    (*s).count = ((*s).count + 1);
    if reached_limit((*s).count, limit) {
        return data.len();
    };
    let mut line_end: usize = find_nl_in(data, end, data.len());
    if (line_end >= data.len()) {
        data.len()
    } else {
        (line_end + 1)
    }
}

// apps/bgrep/search/literal.blood:108
pub fn CountSink_on_empty(
    mut s: &mut CountSink,
    mut data: &[u8],
    mut _spans: bool,
    mut _byte_mode: bool,
    mut limit: Option<usize>,
) -> () {
    (*s).count = ((*s).count + clamp_limit(count_lines(data), limit));
}

// apps/bgrep/search/literal.blood:113
#[inline]
pub fn CountSink_on_regex_line(
    mut s: &mut CountSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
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
    (*s).count = ((*s).count + 1);
    reached_limit((*s).count, limit)
}

// apps/bgrep/search/literal.blood:121
#[inline]
pub fn CountSink_on_regex_tail(
    mut s: &mut CountSink,
    mut data: &[u8],
    mut _from: usize,
    mut p: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> bool {
    let mut te: usize = crlf_text_end(data, p, line_end, flags.crlf);
    if !(regex_line_is_match(&(&(data)[p..te]), &(*m), &(*ascii_m))) {
        return false;
    };
    (*s).count = ((*s).count + 1);
    reached_limit((*s).count, limit)
}

// apps/bgrep/search/literal.blood:132
#[derive(Clone, Debug, PartialEq)]
pub struct HumanSink {
    pub out: Bytes,
    pub path: Bytes,
    pub sep_byte: u8,
    pub sep: Bytes,
    pub path_sep_added: bool,
    pub show_path: bool,
    pub show_line: bool,
    pub trim: bool,
    pub counted_at: usize,
    pub number: usize,
    pub matched_lines: usize,
    pub last_full_end: usize,
}

// apps/bgrep/search/literal.blood:158
#[inline(always)]
pub fn push_u64_sep_direct(
    mut out: &mut Bytes,
    mut x: usize,
    mut sep: u8,
    mut with_sep: bool,
) -> () {
    let mut fast_cap: usize = if with_sep {
        10_000_000usize
    } else {
        100_000_000usize
    };
    if (x < fast_cap) {
        let mut w: usize = if with_sep { (sep as usize) } else { 0usize };
        let mut n: usize = if with_sep { 1usize } else { 0usize };
        let mut v: usize = x;
        {
            loop {
                let mut q: usize = (v / 10usize);
                w = ((w << 8usize) | (48usize + (v - (q * 10usize))));
                n += 1usize;
                if (q == 0usize) {
                    break;
                };
                v = q;
            }
        };
        let mut base: usize = (*out).len();
        (*out).push_u64_le(w);
        (*out).truncate((base + n));
        return ();
    };
    (*out).push_u64(x);
    if with_sep {
        (*out).push(sep);
    };
}

// apps/bgrep/search/literal.blood:183
#[inline]
pub fn push_u64_direct(mut out: &mut Bytes, mut x: usize) -> () {
    push_u64_sep_direct(&mut (*out), x, 0u8, false);
}

// apps/bgrep/search/literal.blood:189
pub fn owned_text(mut text: &str) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity((*text).len());
    (out).extend_from_slice((text).as_bytes());
    out.clone()
}

// apps/bgrep/search/literal.blood:196
#[inline]
pub fn push_sep(mut out: &mut Bytes, mut sep: &str) -> () {
    if ((*sep).len() == 1) {
        (*out).push((sep).as_bytes()[0]);
    } else {
        (*out).extend_from_slice((sep).as_bytes());
    };
}

// apps/bgrep/search/literal.blood:208
#[inline]
pub fn push_human_line_body(mut out: &mut Bytes, mut line: &[u8], mut trim: bool) -> () {
    if trim {
        let mut body_end: usize = if (line.len() > 0) && ((line)[(line.len() - 1)] == NL) {
            (line.len() - 1)
        } else {
            line.len()
        };
        let mut start: usize = 0;
        while (start < body_end) && is_trim_ws((line)[start]) {
            start += 1;
        }
        (*out).extend_from_slice(&(&(line)[start..line.len()]));
        if ((line.len() == 0) || ((line)[(line.len() - 1)] != NL)) {
            (*out).push(NL);
        };
        return ();
    };
    (*out).extend_from_slice(line);
    if ((line.len() == 0) || ((line)[(line.len() - 1)] != NL)) {
        (*out).push(NL);
    };
}

// apps/bgrep/search/literal.blood:226
#[inline]
pub fn emit_human_line(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut sep: &str,
    mut show_path: bool,
    mut show_line: bool,
    mut number: usize,
    mut line: &[u8],
    mut trim: bool,
) -> () {
    if show_path {
        (*out).extend_from_slice(path);
        push_sep(&mut (*out), sep);
    };
    if show_line {
        push_u64_direct(&mut (*out), number);
        push_sep(&mut (*out), sep);
    };
    push_human_line_body(&mut (*out), line, trim);
}

// apps/bgrep/search/literal.blood:239
#[inline]
pub fn human_record(
    mut s: &mut HumanSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut limit: Option<usize>,
) -> bool {
    let mut line_no: usize = (*s).number;
    if (*s).show_line && (start > (*s).counted_at) {
        line_no = (line_no + count_nl_between(data, (*s).counted_at, start));
    };
    let mut full_end: usize = if (line_end < data.len()) {
        (line_end + 1)
    } else {
        line_end
    };
    if (*s).show_line {
        (*s).counted_at = full_end;
        (*s).number = if (full_end > line_end) {
            (line_no + 1)
        } else {
            line_no
        };
    };
    if (*s).show_path && !((*s).path_sep_added) {
        (*s).path_sep_added = true;
        if ((*s).sep_byte != 0u8) {
            ((*s).path).push((*s).sep_byte);
        } else {
            let mut sep: &[u8] = ((*s).sep).as_slice();
            ((*s).path).extend_from_slice(sep);
        };
    };
    let mut line: &[u8] = (&(data)[start..full_end]);
    if (*s).show_path {
        ((*s).out).extend_from_slice(&(((*s).path).as_slice()));
    };
    if (*s).show_line {
        if ((*s).sep_byte != 0u8) {
            push_u64_sep_direct(&mut ((*s).out), line_no, (*s).sep_byte, true);
        } else {
            push_u64_direct(&mut ((*s).out), line_no);
            ((*s).out).extend_from_slice(&(((*s).sep).as_slice()));
        };
    };
    if (*s).trim {
        push_human_line_body(&mut ((*s).out), line, true);
    } else {
        ((*s).out).extend_from_slice(line);
        if (line_end >= data.len()) {
            ((*s).out).push(NL);
        };
    };
    (*s).matched_lines = ((*s).matched_lines + 1);
    (*s).last_full_end = full_end;
    reached_limit((*s).matched_lines, limit)
}

// apps/bgrep/search/literal.blood:283
#[inline(always)]
pub fn HumanSink_on_span(
    mut s: &mut HumanSink,
    mut data: &[u8],
    mut at: usize,
    mut end: usize,
    mut _spans: bool,
    mut limit: Option<usize>,
) -> usize {
    let mut start: usize = if (at == (*s).last_full_end) {
        at
    } else {
        line_begin(data, at)
    };
    let mut line_end: usize = find_nl_in(data, end, data.len());
    if !((*s).show_line) && !((*s).show_path) && !((*s).trim) {
        let mut full_end: usize = if (line_end < data.len()) {
            (line_end + 1)
        } else {
            line_end
        };
        ((*s).out).extend_from_slice(&(&(data)[start..full_end]));
        if (line_end >= data.len()) {
            ((*s).out).push(NL);
        };
        (*s).matched_lines += 1;
        (*s).last_full_end = full_end;
        return if (reached_limit((*s).matched_lines, limit) || (line_end >= data.len())) {
            data.len()
        } else {
            full_end
        };
    };
    if (human_record(&mut (*s), data, start, line_end, limit) || (line_end >= data.len())) {
        data.len()
    } else {
        (line_end + 1)
    }
}

// apps/bgrep/search/literal.blood:296
pub fn HumanSink_on_empty(
    mut s: &mut HumanSink,
    mut data: &[u8],
    mut _spans: bool,
    mut _byte_mode: bool,
    mut limit: Option<usize>,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut at: usize = 0;
    while (at < data.len()) {
        let mut end: usize = find_nl_in(data, at, data.len());
        let mut full_end: usize = if (end < data.len()) { (end + 1) } else { end };
        if (*s).show_path {
            let mut shown: &[u8] = ((*s).path).as_slice();
            ((*s).out).extend_from_slice(shown);
            if ((*s).sep_byte != 0u8) {
                ((*s).out).push((*s).sep_byte);
            } else {
                let mut sep: &[u8] = ((*s).sep).as_slice();
                ((*s).out).extend_from_slice(sep);
            };
        };
        if (*s).show_line {
            push_u64_direct(&mut ((*s).out), (*s).number);
            if ((*s).sep_byte != 0u8) {
                ((*s).out).push((*s).sep_byte);
            } else {
                let mut sep: &[u8] = ((*s).sep).as_slice();
                ((*s).out).extend_from_slice(sep);
            };
        };
        let mut line: &[u8] = (&(data)[at..full_end]);
        push_human_line_body(&mut ((*s).out), line, (*s).trim);
        (*s).matched_lines = ((*s).matched_lines + 1);
        (*s).last_full_end = full_end;
        if (*s).show_line {
            (*s).counted_at = full_end;
            if (full_end > end) {
                (*s).number = ((*s).number + 1);
            };
        };
        if (reached_limit((*s).matched_lines, limit) || ((full_end == end) && (end == data.len())))
        {
            break;
        };
        at = full_end;
    }
}

// apps/bgrep/search/literal.blood:335
#[inline]
pub fn HumanSink_on_regex_line(
    mut s: &mut HumanSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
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
    human_record(&mut (*s), data, start, line_end, limit)
}

// apps/bgrep/search/literal.blood:342
#[inline]
pub fn HumanSink_on_regex_tail(
    mut s: &mut HumanSink,
    mut data: &[u8],
    mut from: usize,
    mut p: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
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
    human_record(&mut (*s), data, start, line_end, limit)
}

// apps/bgrep/search/literal.blood:352
#[derive(Clone, Debug, PartialEq)]
pub struct OnlyMatchSink {
    pub out: Bytes,
    pub path: Bytes,
    pub sep_byte: u8,
    pub sep: Bytes,
    pub path_sep_added: bool,
    pub show_path: bool,
    pub show_line: bool,
    pub counted_at: usize,
    pub number: usize,
    pub matched_lines: usize,
    pub matches: usize,
    pub last_line_end: usize,
    pub last_full_end: usize,
    pub has_open: bool,
    pub full: bool,
    pub spans_buf: Vec<rx_Span>,
}

// apps/bgrep/search/literal.blood:361
#[inline]
pub fn om_push_prefix(mut s: &mut OnlyMatchSink) -> () {
    if (*s).show_path {
        if !((*s).path_sep_added) {
            (*s).path_sep_added = true;
            if ((*s).sep_byte != 0u8) {
                ((*s).path).push((*s).sep_byte);
            } else {
                ((*s).path).extend_from_slice(&(((*s).sep).as_slice()));
            };
        };
        ((*s).out).extend_from_slice(&(((*s).path).as_slice()));
    };
    if (*s).show_line {
        if ((*s).sep_byte != 0u8) {
            push_u64_sep_direct(&mut ((*s).out), (*s).number, (*s).sep_byte, true);
        } else {
            push_u64_direct(&mut ((*s).out), (*s).number);
            ((*s).out).extend_from_slice(&(((*s).sep).as_slice()));
        };
    };
}

// apps/bgrep/search/literal.blood:376
#[inline]
pub fn om_regex_slice(
    mut s: &mut OnlyMatchSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut slice: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> bool {
    ((*s).spans_buf).clear();
    let mut used_anchor: bool = false;
    if (slice.len() >= ANCHOR_MIN_LINE) {
        if let Some(aw) = ((*anchor).clone())
            && anchor_usable(slice, &(aw))
        {
            used_anchor = true;
            let mut subs: Vec<Submatch> = anchor_line_spans_from(
                slice,
                &(aw),
                flags.anchor_hit,
                &(*m),
                &(*ascii_m),
                flags.pike_spans,
            );
            for k in 0usize..(subs).len() {
                ((*s).spans_buf).push(rx_Span {
                    lo: ((subs)[k]).start,
                    hi: ((subs)[k]).end,
                });
            }
        };
    };
    if !(used_anchor) {
        if flags.pike_spans {
            if !(regex_line_is_match(slice, &(*m), &(*ascii_m))) {
                return false;
            };
            let mut psp: Vec<rx_Span> = rx_pike_find_all_bytes_raw(&(*m), slice);
            for k in 0usize..(psp).len() {
                ((*s).spans_buf).push((psp)[k]);
            }
        } else if !(rx_Matcher_has_flat_dfa(&(*m)))
            && let Some(am) = ascii_m.as_ref()
            && std_bytes_is_ascii(slice)
        {
            rx_Matcher_find_all_bytes_into(am, slice, &mut s.spans_buf);
        } else {
            rx_Matcher_find_all_bytes_into(&(*m), slice, &mut ((*s).spans_buf));
        };
    };
    let mut n: usize = ((*s).spans_buf).len();
    if (n == 0usize) {
        return false;
    };
    if (*s).show_line && (start > (*s).counted_at) {
        (*s).number += count_nl_between(data, (*s).counted_at, start);
        (*s).counted_at = start;
    };
    for k in 0usize..n {
        let mut sp: rx_Span = ((*s).spans_buf)[k];
        if ((*s).show_path || (*s).show_line) {
            om_push_prefix(&mut (*s));
        };
        ((*s).out).extend_from_slice(&(&(slice)[sp.lo..sp.hi]));
        ((*s).out).push(NL);
    }
    (*s).matched_lines += 1usize;
    (*s).matches += n;
    (*s).last_line_end = line_end;
    (*s).last_full_end = if (line_end < data.len()) {
        (line_end + 1usize)
    } else {
        line_end
    };
    (*s).has_open = true;
    reached_limit((*s).matched_lines, limit)
}

// apps/bgrep/search/literal.blood:413
#[inline]
pub fn OnlyMatchSink_on_span(
    mut s: &mut OnlyMatchSink,
    mut data: &[u8],
    mut at: usize,
    mut end: usize,
    mut _spans: bool,
    mut limit: Option<usize>,
) -> usize {
    if !((*s).show_path) && !((*s).show_line) && (matches!(limit, None)) {
        (*s).matched_lines = 1usize;
        (*s).matches += 1usize;
        ((*s).out).extend_from_slice(&(&(data)[at..end]));
        ((*s).out).push(NL);
        return end;
    };
    if (!((*s).has_open) || (at > (*s).last_line_end)) {
        if (*s).full {
            return data.len();
        };
        let mut start: usize = if (*s).has_open && (at == (*s).last_full_end) {
            at
        } else {
            line_begin(data, at)
        };
        if (*s).show_line && (start > (*s).counted_at) {
            (*s).number += count_nl_between(data, (*s).counted_at, start);
            (*s).counted_at = start;
        };
        (*s).last_line_end = find_nl_in(data, end, data.len());
        (*s).last_full_end = if ((*s).last_line_end < data.len()) {
            ((*s).last_line_end + 1usize)
        } else {
            (*s).last_line_end
        };
        (*s).has_open = true;
        (*s).matched_lines += 1usize;
        if reached_limit((*s).matched_lines, limit) {
            (*s).full = true;
        };
    };
    if ((*s).show_path || (*s).show_line) {
        om_push_prefix(&mut (*s));
    };
    (*s).matches += 1usize;
    ((*s).out).extend_from_slice(&(&(data)[at..end]));
    ((*s).out).push(NL);
    end
}

// apps/bgrep/search/literal.blood:430
pub fn OnlyMatchSink_on_empty(
    mut _s: &mut OnlyMatchSink,
    mut _data: &[u8],
    mut _spans: bool,
    mut _byte_mode: bool,
    mut _limit: Option<usize>,
) -> () {
    ();
}

// apps/bgrep/search/literal.blood:432
#[inline]
pub fn OnlyMatchSink_on_regex_line(
    mut s: &mut OnlyMatchSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> bool {
    om_regex_slice(
        &mut (*s),
        data,
        start,
        line_end,
        &(&(data)[start..line_end]),
        &(*m),
        &(*ascii_m),
        &(*anchor),
        flags,
        limit,
    )
}

// apps/bgrep/search/literal.blood:436
#[inline]
pub fn OnlyMatchSink_on_regex_tail(
    mut s: &mut OnlyMatchSink,
    mut data: &[u8],
    mut from: usize,
    mut p: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> bool {
    let mut start: usize = if (flags.pike_spans || (*s).show_line) {
        if ((p == from) || ((data)[(p - 1)] == NL)) {
            p
        } else {
            line_begin(data, p)
        }
    } else {
        p
    };
    om_regex_slice(
        &mut (*s),
        data,
        start,
        line_end,
        &(if flags.pike_spans {
            (&(data)[start..line_end])
        } else {
            (&(data)[p..line_end])
        }),
        &(*m),
        &(*ascii_m),
        &(None),
        flags,
        limit,
    )
}

// apps/bgrep/search/literal.blood:446
#[inline]
pub fn advance_line_no(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut line_cap: usize,
) -> usize {
    if (line_cap == usize::MAX) {
        return 0;
    };
    if (line_cap > 0) && (to > from) && ((to - from) >= 8192) {
        let mut at: usize = from;
        let mut n: usize = 0;
        while (n < line_cap) && (at < to) {
            let mut nl: usize = std_bytes_find_byte(&(data), at, to, NL);
            if (nl >= to) {
                break;
            };
            n += 1;
            at = (nl + 1);
        }
        return n;
    };
    count_byte_avx2(&(&(data)[from..to]), NL)
}

// apps/bgrep/search/literal.blood:462
#[derive(Clone, Debug, PartialEq)]
pub struct CollectSink {
    pub lines: Vec<LineMatch>,
    pub counted_at: usize,
    pub line: usize,
    pub line_end: usize,
    pub number: usize,
    pub line_cap: usize,
    pub crlf: bool,
    pub open: bool,
    pub full: bool,
}

// apps/bgrep/search/literal.blood:474
pub fn CollectSink_new() -> CollectSink {
    CollectSink {
        lines: Vec::<LineMatch>::new(),
        counted_at: 0,
        line: 0,
        line_end: 0,
        number: 1,
        line_cap: 0,
        crlf: false,
        open: false,
        full: false,
    }
}

// apps/bgrep/search/literal.blood:480
#[inline]
pub fn CollectSink_on_span(
    mut s: &mut CollectSink,
    mut data: &[u8],
    mut at: usize,
    mut end: usize,
    mut spans: bool,
    mut limit: Option<usize>,
) -> usize {
    if (!((*s).open) || (at > (*s).line_end)) {
        if (*s).full {
            return data.len();
        };
        let mut start: usize = line_begin(data, at);
        (*s).number = ((*s).number + advance_line_no(data, (*s).counted_at, start, (*s).line_cap));
        (*s).counted_at = start;
        (*s).line = start;
        (*s).line_end = std_bytes_find_byte(&(data), end, data.len(), NL);
        let mut full_end: usize = if ((*s).line_end < data.len()) {
            ((*s).line_end + 1)
        } else {
            (*s).line_end
        };
        ((*s).lines).push(LineMatch {
            number: (*s).number,
            start: start,
            text_end: (*s).line_end,
            full_end: full_end,
            matches: Vec::<Submatch>::new(),
        });
        (*s).open = true;
        if reached_limit(((*s).lines).len(), limit) {
            (*s).full = true;
        };
    };
    if spans {
        (s.lines.last_mut().unwrap().matches).push(Submatch {
            start: (at - (*s).line),
            end: (end - (*s).line),
        });
        end
    } else {
        if ((*s).full || ((*s).line_end >= data.len())) {
            data.len()
        } else {
            ((*s).line_end + 1)
        }
    }
}

// apps/bgrep/search/literal.blood:501
pub fn CollectSink_on_empty(
    mut s: &mut CollectSink,
    mut data: &[u8],
    mut spans: bool,
    mut _byte_mode: bool,
    mut limit: Option<usize>,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut at: usize = 0;
    let mut number: usize = 1;
    while (at < data.len()) {
        let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), NL);
        let mut te: usize = crlf_text_end(data, at, end, (*s).crlf);
        let mut full_end: usize = if (end < data.len()) { (end + 1) } else { end };
        let mut matches: Vec<Submatch> = if spans {
            empty_line_spans(&(&(data)[at..te]), (full_end > end))
        } else {
            Vec::<Submatch>::new()
        };
        ((*s).lines).push(LineMatch {
            number: number,
            start: at,
            text_end: te,
            full_end: full_end,
            matches: matches.clone(),
        });
        if (reached_limit(((*s).lines).len(), limit) || ((full_end == end) && (end == data.len())))
        {
            break;
        };
        at = full_end;
        number = (number + 1);
    }
}

// apps/bgrep/search/literal.blood:516
#[inline]
pub fn CollectSink_on_regex_line(
    mut s: &mut CollectSink,
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> bool {
    record_regex_line(
        data,
        start,
        line_end,
        &(*m),
        &(*ascii_m),
        &(*anchor),
        flags,
        limit,
        (*s).line_cap,
        &mut ((*s).counted_at),
        &mut ((*s).number),
        &mut ((*s).lines),
    )
}

// apps/bgrep/search/literal.blood:521
#[inline]
pub fn CollectSink_on_regex_tail(
    mut s: &mut CollectSink,
    mut data: &[u8],
    mut from: usize,
    mut p: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> bool {
    record_regex_tail(
        data,
        from,
        p,
        line_end,
        &(*m),
        &(*ascii_m),
        flags,
        limit,
        (*s).line_cap,
        &mut ((*s).counted_at),
        &mut ((*s).number),
        &mut ((*s).lines),
    )
}

// apps/bgrep/search/literal.blood:529
pub fn empty_line_spans(mut line: &[u8], mut has_nl: bool) -> Vec<Submatch> {
    let mut out: Vec<Submatch> = Vec::<Submatch>::with_capacity((line.len() + 1));
    let mut pos: usize = 0;
    while (pos < line.len()) {
        (out).push(Submatch {
            start: pos,
            end: pos,
        });
        pos += 1;
    }
    if has_nl {
        (out).push(Submatch {
            start: line.len(),
            end: line.len(),
        });
    };
    out.clone()
}

// apps/bgrep/search/literal.blood:544
pub fn trim_eof_empty_span(
    mut subs: &mut Vec<Submatch>,
    mut body_len: usize,
    mut has_nl: bool,
) -> () {
    if (has_nl || ((*subs).len() == 0)) {
        return ();
    };
    let mut last_idx: usize = ((*subs).len() - 1);
    let mut last: Submatch = (*subs)[last_idx];
    if (last.start == body_len) && (last.end == body_len) {
        (*subs).truncate(last_idx);
    };
}

// apps/bgrep/search/literal.blood:554
pub fn drive_literal_uni_fold<S: MatchSink>(
    mut data: &[u8],
    mut fn_: &FoldNeedle,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    let mut search: usize = 0;
    while (search < data.len()) {
        match find_uni_fold(data, search, data.len(), &(*fn_)) {
            None => break,
            Some(sm) => {
                if flags.word && !(word_ok(data, sm.start, sm.end)) {
                    let mut dec: DecodedScalar = decode_utf8_at(data, sm.start);
                    search = (sm.start + (if (dec.width > 0) { dec.width } else { 1 }));
                    continue;
                };
                search =
                    MatchSink::on_span(&mut (*sink), data, sm.start, sm.end, flags.spans, limit);
            }
        };
    }
}

// apps/bgrep/search/literal.blood:571
pub fn init_uni_fold_cache(mut n: usize) -> Vec<Submatch> {
    let mut cached: Vec<Submatch> = Vec::<Submatch>::with_capacity(n);
    for _i in 0..n {
        (cached).push(Submatch {
            start: NO_POS,
            end: NO_POS,
        });
    }
    cached.clone()
}

// apps/bgrep/search/literal.blood:581
pub fn next_uni_fold_any_view(
    mut data: &[u8],
    mut cursor: usize,
    mut fns: &[FoldNeedle],
    mut cached: &mut Vec<Submatch>,
    mut word: bool,
) -> Option<Submatch> {
    let mut best_start: usize = data.len();
    let mut best_end: usize = 0;
    for i in 0..fns.len() {
        let mut st: usize = ((*cached)[i]).start;
        let mut en: usize = ((*cached)[i]).end;
        if ((st == NO_POS) || (st < cursor)) {
            let mut from: usize = cursor;
            st = data.len();
            en = data.len();
            while (from < data.len()) {
                match find_uni_fold(data, from, data.len(), &((fns)[i])) {
                    None => break,
                    Some(sm) => {
                        if (!(word) || word_ok(data, sm.start, sm.end)) {
                            st = sm.start;
                            en = sm.end;
                            break;
                        };
                        let mut dec: DecodedScalar = decode_utf8_at(data, sm.start);
                        from = (sm.start + (if (dec.width > 0) { dec.width } else { 1 }));
                    }
                };
            }
            (*cached)[i] = Submatch { start: st, end: en };
        };
        if (st < data.len()) && (st < best_start) {
            best_start = st;
            best_end = en;
        };
    }
    if (best_start >= data.len()) {
        None
    } else {
        Some(Submatch {
            start: best_start,
            end: best_end,
        })
    }
}

// apps/bgrep/search/literal.blood:615
pub fn build_fold_needles(mut needles: &Vec<Vec<u8>>) -> Vec<FoldNeedle> {
    let mut out: Vec<FoldNeedle> = Vec::<FoldNeedle>::with_capacity((*needles).len());
    for i in 0..(*needles).len() {
        if let Some(fn_) = (build_fold_needle(&(((*needles)[i]).as_slice()))) {
            (out).push(fn_.clone());
        };
    }
    out.clone()
}

// apps/bgrep/search/literal.blood:623
pub fn all_have_fold_anchor(mut fns: &[FoldNeedle]) -> bool {
    for i in 0..fns.len() {
        if !(((fns)[i]).has_anchor) {
            return false;
        };
    }
    true
}

// apps/bgrep/search/literal.blood:630
pub fn drive_literals_uni_fold_view<S: MatchSink>(
    mut data: &[u8],
    mut fview: &[FoldNeedle],
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if (fview.len() == 0) {
        return ();
    };
    if (fview.len() >= 2) && (fview.len() <= 4) && all_have_fold_anchor(&(fview)) {
        let mut search: usize = 0;
        while (search < data.len()) {
            match find_uni_fold_small(data, search, data.len(), &(fview), flags.word) {
                None => break,
                Some(sm) => {
                    search = MatchSink::on_span(
                        &mut (*sink),
                        data,
                        sm.start,
                        sm.end,
                        flags.spans,
                        limit,
                    );
                }
            };
        }
        return ();
    };
    let mut cached: Vec<Submatch> = init_uni_fold_cache(fview.len());
    let mut search: usize = 0;
    while (search < data.len()) {
        match next_uni_fold_any_view(data, search, &(fview), &mut (cached), flags.word) {
            None => break,
            Some(sm) => {
                search =
                    MatchSink::on_span(&mut (*sink), data, sm.start, sm.end, flags.spans, limit);
            }
        };
    }
}

// apps/bgrep/search/literal.blood:656
pub fn drive_literals_uni_fold<S: MatchSink>(
    mut data: &[u8],
    mut needles: &Vec<Vec<u8>>,
    mut pre: &Vec<FoldNeedle>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    if ((*pre).len() > 0) {
        drive_literals_uni_fold_view(data, &((*pre).as_slice()), flags, limit, &mut (*sink));
        return ();
    };
    let mut built: Vec<FoldNeedle> = build_fold_needles(&(*needles));
    drive_literals_uni_fold_view(data, &((built).as_slice()), flags, limit, &mut (*sink));
}

// apps/bgrep/search/literal.blood:667
pub fn drive_sk_teddy<S: MatchSink>(
    mut data: &[u8],
    mut td: &rx_Teddy,
    mut fns: &Vec<FoldNeedle>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut p: usize = 0usize;
    while (p < data.len()) {
        match rx_Teddy_find_at(&(*td), data, p) {
            None => break,
            Some(mm) => {
                let mut hi: usize = mm.hi;
                if flags.word && !(word_ok(data, mm.lo, hi)) {
                    let mut found: usize = NO_POS;
                    if word_left_ok(data, mm.lo) {
                        for i in 0usize..(*fns).len() {
                            let mut e: usize = uni_fold_end_at(
                                data,
                                mm.lo,
                                data.len(),
                                &((((*fns)[i]).scalars).as_slice()),
                            );
                            if (e != NO_POS) && word_right_ok(data, e) {
                                found = e;
                                break;
                            };
                        }
                    };
                    if (found == NO_POS) {
                        let mut dec: DecodedScalar = decode_utf8_at(data, mm.lo);
                        p = (mm.lo
                            + (if (dec.width > 0usize) {
                                dec.width
                            } else {
                                1usize
                            }));
                        continue;
                    };
                    hi = found;
                };
                p = MatchSink::on_span(&mut (*sink), data, mm.lo, hi, flags.spans, limit);
            }
        };
    }
}

// apps/bgrep/search/literal.blood:698
pub fn drive_literal_ascii_sk<S: MatchSink>(
    mut data: &[u8],
    mut needle: &[u8],
    mut fn_: &FoldNeedle,
    mut pr: LitScanProbe,
    mut want_s: bool,
    mut want_k: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    let mut scalars: &[u32] = ((*fn_).scalars).as_slice();
    let mut search: usize = 0;
    let mut twin: usize = next_ascii_fold_twin_for(data, 1, data.len(), want_s, want_k);
    while (search < data.len()) {
        let mut span_end: usize = if (twin >= data.len()) {
            data.len()
        } else {
            line_begin(data, twin)
        };
        while (search < span_end) {
            let mut at: usize = find_fold_with_probe(data, search, span_end, needle, pr);
            if (at >= span_end) {
                search = span_end;
                break;
            };
            let mut end: usize = (at + needle.len());
            if flags.word && !(word_ok(data, at, end)) {
                search = (at + 1);
                continue;
            };
            search = MatchSink::on_span(&mut (*sink), data, at, end, flags.spans, limit);
        }
        if ((search >= data.len()) || (twin >= data.len())) {
            break;
        };
        let mut le: usize = std_bytes_find_byte(&(data), twin, data.len(), NL);
        if (search <= le) {
            let mut p: usize = search;
            while (p < le) {
                let mut end: usize = uni_fold_end_at(data, p, le, &(scalars));
                if (end != NO_POS) {
                    if flags.word && !(word_ok(data, p, end)) {
                        let mut dec: DecodedScalar = decode_utf8_at(data, p);
                        p = (p + (if (dec.width > 0) { dec.width } else { 1 }));
                        continue;
                    };
                    p = MatchSink::on_span(&mut (*sink), data, p, end, flags.spans, limit);
                    if (p >= data.len()) {
                        return ();
                    };
                } else {
                    let mut dec: DecodedScalar = decode_utf8_at(data, p);
                    p = (p + (if (dec.width > 0) { dec.width } else { 1 }));
                };
            }
            search = if (p > le) {
                p
            } else if (le < data.len()) {
                (le + 1)
            } else {
                data.len()
            };
        };
        if (search < data.len()) && (twin < search) {
            twin = next_ascii_fold_twin_for(data, search, data.len(), want_s, want_k);
        };
    }
}

// apps/bgrep/search/literal.blood:739
pub fn drive_literal_with<S: MatchSink>(
    mut data: &[u8],
    mut needle: &[u8],
    mut pre: &Option<FoldNeedle>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    drive_literal_cached_with(
        data,
        needle,
        &(*pre),
        None,
        false,
        flags,
        limit,
        &mut (*sink),
    );
}

// apps/bgrep/search/literal.blood:746
pub fn drive_literal_cached_with<S: MatchSink>(
    mut data: &[u8],
    mut needle: &[u8],
    mut pre: &Option<FoldNeedle>,
    mut probe: Option<LitScanProbe>,
    mut has_nl_known: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if (needle.len() == 0) {
        if !(flags.word) && !(budget_spent(limit)) {
            MatchSink::on_empty(&mut (*sink), data, flags.spans, flags.ascii_fold, limit);
        };
        return ();
    };
    if budget_spent(limit) {
        return ();
    };
    let mut pr: LitScanProbe = match probe {
        Some(p) => {
            if has_nl_known {
                return ();
            };
            p
        }
        None => {
            if (std_bytes_find_byte(&(needle), 0, needle.len(), NL) < needle.len()) {
                return ();
            };
            make_lit_probe(needle, flags.fold)
        }
    };
    if !(flags.fold) && pr.has_pair {
        drive_exact_pair_plan(data, needle, pr, flags, limit, &mut (*sink));
        return ();
    };
    if flags.fold && !(flags.ascii_fold) && needs_uni_fold(needle) {
        if std_bytes_is_ascii(needle) {
            let (want_s, want_k) = needle_sk_flags(needle);
            match (*pre).clone() {
                Some(fn_) => {
                    drive_literal_ascii_sk(
                        data,
                        needle,
                        &(fn_),
                        pr,
                        want_s,
                        want_k,
                        flags,
                        limit,
                        &mut (*sink),
                    );
                    return ();
                }
                None => {
                    if let Some(fn_) = (build_fold_needle(needle)) {
                        drive_literal_ascii_sk(
                            data,
                            needle,
                            &(fn_),
                            pr,
                            want_s,
                            want_k,
                            flags,
                            limit,
                            &mut (*sink),
                        );
                        return ();
                    }
                }
            };
        } else {
            match (*pre).clone() {
                Some(fn_) => {
                    drive_literal_uni_fold(data, &(fn_), flags, limit, &mut (*sink));
                    return ();
                }
                None => {
                    if let Some(fn_) = (build_fold_needle(needle)) {
                        drive_literal_uni_fold(data, &(fn_), flags, limit, &mut (*sink));
                        return ();
                    }
                }
            };
        };
    };
    let mut search: usize = 0;
    while (search < data.len()) {
        let mut at: usize = find_lit_probe(data, search, data.len(), needle, flags.fold, pr);
        if (at >= data.len()) {
            break;
        };
        let mut end: usize = (at + needle.len());
        if flags.word && !(word_ok(data, at, end)) {
            search = (at + 1);
            continue;
        };
        search = MatchSink::on_span(&mut (*sink), data, at, end, flags.spans, limit);
    }
}
