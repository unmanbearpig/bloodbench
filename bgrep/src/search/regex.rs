// Ported from apps/bgrep/search/regex.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/search/regex.blood:6
pub fn regex_spans_line(mut m: &rx_Matcher, mut line: &[u8]) -> Vec<Submatch> {
    let mut spans: Vec<rx_Span> = rx_find_all_bytes_raw(&(*m), line);
    let mut out: Vec<Submatch> = Vec::<Submatch>::with_capacity((spans).len());
    for k in 0..(spans).len() {
        let mut sp: rx_Span = (spans)[k];
        (out).push(Submatch {
            start: sp.lo,
            end: sp.hi,
        });
    }
    out.clone()
}

// apps/bgrep/search/regex.blood:17
pub fn regex_pike_spans_line(mut m: &rx_Matcher, mut line: &[u8]) -> Vec<Submatch> {
    let mut spans: Vec<rx_Span> = rx_pike_find_all_bytes_raw(&(*m), line);
    let mut out: Vec<Submatch> = Vec::<Submatch>::with_capacity((spans).len());
    for k in 0..(spans).len() {
        let mut sp: rx_Span = (spans)[k];
        (out).push(Submatch {
            start: sp.lo,
            end: sp.hi,
        });
    }
    out.clone()
}

// apps/bgrep/search/regex.blood:29
#[inline]
pub fn regex_line_is_match(
    mut slice: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
) -> bool {
    if rx_Matcher_has_flat_dfa(&(*m)) {
        return rx_is_match_bytes(&(*m), slice);
    };
    match ascii_m.as_ref() {
        Some(am) => {
            if std_bytes_is_ascii(slice) {
                rx_is_match_bytes(&(am), slice)
            } else {
                rx_is_match_bytes(&(*m), slice)
            }
        }
        None => rx_is_match_bytes(&(*m), slice),
    }
}

// apps/bgrep/search/regex.blood:39
#[inline]
pub fn regex_line_spans(
    mut slice: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
) -> Vec<Submatch> {
    if rx_Matcher_has_flat_dfa(&(*m)) {
        return regex_spans_line(&(*m), slice);
    };
    match ascii_m.as_ref() {
        Some(am) => {
            if std_bytes_is_ascii(slice) {
                regex_spans_line(&(am), slice)
            } else {
                regex_spans_line(&(*m), slice)
            }
        }
        None => regex_spans_line(&(*m), slice),
    }
}

// apps/bgrep/search/regex.blood:48
pub const ANCHOR_MIN_LINE: usize = 1024;

// apps/bgrep/search/regex.blood:50
pub fn anchor_usable(mut slice: &[u8], mut aw: &AnchorWindow) -> bool {
    ((slice.len() >= ANCHOR_MIN_LINE)
        && ((!((*aw).lit_has_sk) || !((*aw).fold)) || !(data_has_ascii_fold_twin(slice))))
}

// apps/bgrep/search/regex.blood:55
#[inline(always)]
pub fn next_anchor_window(
    mut slice: &[u8],
    mut aw: &AnchorWindow,
    mut lit: &[u8],
    mut search: &mut usize,
    mut preset: &mut usize,
) -> Option<(usize, usize)> {
    let mut p: usize = if ((*preset) != NO_POS) {
        let mut v: usize = (*preset);
        (*preset) = NO_POS;
        v
    } else {
        find_lit_probe(slice, (*search), slice.len(), lit, (*aw).fold, (*aw).probe)
    };
    if ((p >= slice.len()) || (lit.len() > (slice.len() - p))) {
        return None;
    };
    let mut win_lo: usize = p;
    while (win_lo > (*search)) && ByteSet256_allows((*aw).before, (slice)[(win_lo - 1)]) {
        win_lo -= 1;
    }
    let mut win_hi: usize = (p + lit.len());
    if (win_hi > slice.len()) {
        win_hi = slice.len();
    };
    while (win_hi < slice.len()) && ByteSet256_allows((*aw).all, (slice)[win_hi]) {
        win_hi += 1;
    }
    (*search) = if (win_hi < slice.len()) {
        (win_hi + 1)
    } else {
        slice.len()
    };
    Some((win_lo, win_hi))
}

// apps/bgrep/search/regex.blood:71
pub fn anchor_line_is_match_from(
    mut slice: &[u8],
    mut aw: &AnchorWindow,
    mut first_hit: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
) -> bool {
    let mut lit: &[u8] = ((*aw).lit).as_slice();
    let mut search: usize = 0;
    let mut preset: usize = first_hit;
    while (search < slice.len()) {
        match next_anchor_window(slice, &(*aw), lit, &mut (search), &mut (preset)) {
            Some(w) => {
                let (win_lo, win_hi) = w;
                if regex_line_is_match(&(&(slice)[win_lo..win_hi]), &(*m), &(*ascii_m)) {
                    return true;
                };
            }
            None => return false,
        };
    }
    false
}

// apps/bgrep/search/regex.blood:88
pub fn anchor_line_spans_from(
    mut slice: &[u8],
    mut aw: &AnchorWindow,
    mut first_hit: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut pike_spans: bool,
) -> Vec<Submatch> {
    let mut lit: &[u8] = ((*aw).lit).as_slice();
    let mut out: Vec<Submatch> = Vec::<Submatch>::new();
    let mut search: usize = 0;
    let mut preset: usize = first_hit;
    while (search < slice.len()) {
        match next_anchor_window(slice, &(*aw), lit, &mut (search), &mut (preset)) {
            Some(w) => {
                let (win_lo, win_hi) = w;
                let mut sub_sl: &[u8] = (&(slice)[win_lo..win_hi]);
                let mut part: Vec<Submatch> = if pike_spans {
                    regex_pike_spans_line(&(*m), sub_sl)
                } else {
                    regex_line_spans(sub_sl, &(*m), &(*ascii_m))
                };
                for k in 0..(part).len() {
                    (out).push(Submatch {
                        start: (((part)[k]).start + win_lo),
                        end: (((part)[k]).end + win_lo),
                    });
                }
            }
            None => break,
        };
    }
    out.clone()
}

// apps/bgrep/search/regex.blood:115
#[inline]
pub fn regex_line_is_match_anchored(
    mut slice: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut first_hit: usize,
) -> bool {
    if (slice.len() >= ANCHOR_MIN_LINE) {
        if let Some(aw) = (anchor.as_ref()) {
            if anchor_usable(slice, &(aw)) {
                return anchor_line_is_match_from(slice, &(aw), first_hit, &(*m), &(*ascii_m));
            };
        };
    };
    regex_line_is_match(slice, &(*m), &(*ascii_m))
}

// apps/bgrep/search/regex.blood:130
#[inline]
pub fn record_regex_line(
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut line_cap: usize,
    mut counted_at: &mut usize,
    mut number: &mut usize,
    mut out: &mut Vec<LineMatch>,
) -> bool {
    let mut te: usize = crlf_text_end(data, start, line_end, flags.crlf);
    let mut slice: &[u8] = (&(data)[start..te]);
    let mut has_nl: bool = (line_end < data.len());
    if (slice.len() >= ANCHOR_MIN_LINE) {
        if let Some(aw) = (anchor.as_ref()) {
            if anchor_usable(slice, &(aw)) {
                if flags.spans {
                    let mut subs: Vec<Submatch> = anchor_line_spans_from(
                        slice,
                        &(aw),
                        flags.anchor_hit,
                        &(*m),
                        &(*ascii_m),
                        flags.pike_spans,
                    );
                    if ((subs).len() == 0) {
                        return false;
                    };
                    trim_eof_empty_span(&mut (subs), slice.len(), has_nl);
                    (*number) = ((*number) + advance_line_no(data, (*counted_at), start, line_cap));
                    (*counted_at) = start;
                    let mut full_end: usize = if has_nl { (line_end + 1) } else { line_end };
                    (*out).push(LineMatch {
                        number: (*number),
                        start: start,
                        text_end: te,
                        full_end: full_end,
                        matches: subs.clone(),
                    });
                    return reached_limit((*out).len(), limit);
                };
                if !(anchor_line_is_match_from(slice, &(aw), flags.anchor_hit, &(*m), &(*ascii_m)))
                {
                    return false;
                };
                (*number) = ((*number) + advance_line_no(data, (*counted_at), start, line_cap));
                (*counted_at) = start;
                let mut full_end: usize = if has_nl { (line_end + 1) } else { line_end };
                (*out).push(LineMatch {
                    number: (*number),
                    start: start,
                    text_end: te,
                    full_end: full_end,
                    matches: Vec::<Submatch>::new(),
                });
                return reached_limit((*out).len(), limit);
            };
        };
    };
    let mut use_ascii: bool = if rx_Matcher_has_flat_dfa(&(*m)) {
        false
    } else if let Some(_) = (ascii_m.as_ref()) {
        std_bytes_is_ascii(slice)
    } else {
        false
    };
    let mut subs: Vec<Submatch> = Vec::<Submatch>::new();
    if flags.spans && !(flags.pike_spans) {
        subs = if use_ascii {
            match ascii_m.as_ref() {
                Some(am) => regex_spans_line(&(am), slice),
                None => Vec::<Submatch>::new(),
            }
        } else {
            regex_spans_line(&(*m), slice)
        };
        if ((subs).len() == 0) {
            return false;
        };
    } else {
        let mut matched: bool = if use_ascii {
            match ascii_m.as_ref() {
                Some(am) => rx_is_match_bytes(&(am), slice),
                None => false,
            }
        } else {
            rx_is_match_bytes(&(*m), slice)
        };
        if !(matched) {
            return false;
        };
        if flags.spans {
            subs = regex_pike_spans_line(&(*m), slice);
        };
    };
    if flags.spans {
        trim_eof_empty_span(&mut (subs), slice.len(), has_nl);
    };
    (*number) = ((*number) + advance_line_no(data, (*counted_at), start, line_cap));
    (*counted_at) = start;
    let mut full_end: usize = if has_nl { (line_end + 1) } else { line_end };
    (*out).push(LineMatch {
        number: (*number),
        start: start,
        text_end: te,
        full_end: full_end,
        matches: subs.clone(),
    });
    reached_limit((*out).len(), limit)
}

// apps/bgrep/search/regex.blood:197
#[inline]
pub fn record_regex_tail(
    mut data: &[u8],
    mut from: usize,
    mut p: usize,
    mut line_end: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut line_cap: usize,
    mut counted_at: &mut usize,
    mut number: &mut usize,
    mut out: &mut Vec<LineMatch>,
) -> bool {
    let mut te: usize = crlf_text_end(data, p, line_end, flags.crlf);
    let mut tail: &[u8] = (&(data)[p..te]);
    let mut has_nl: bool = (line_end < data.len());
    if flags.pike_spans {
        if !(regex_line_is_match(tail, &(*m), &(*ascii_m))) {
            return false;
        };
        let mut start: usize = if ((p == from) || ((data)[(p - 1)] == NL)) {
            p
        } else {
            line_begin(data, p)
        };
        let mut line_te: usize = crlf_text_end(data, start, line_end, flags.crlf);
        let mut subs: Vec<Submatch> = regex_pike_spans_line(&(*m), &(&(data)[start..line_te]));
        if ((subs).len() == 0) {
            return false;
        };
        trim_eof_empty_span(&mut (subs), (line_te - start), has_nl);
        (*number) = ((*number) + advance_line_no(data, (*counted_at), start, line_cap));
        (*counted_at) = start;
        let mut full_end: usize = if has_nl { (line_end + 1) } else { line_end };
        (*out).push(LineMatch {
            number: (*number),
            start: start,
            text_end: line_te,
            full_end: full_end,
            matches: subs.clone(),
        });
        return reached_limit((*out).len(), limit);
    };
    let mut subs: Vec<Submatch> = if flags.spans {
        regex_line_spans(tail, &(*m), &(*ascii_m))
    } else {
        Vec::<Submatch>::new()
    };
    let mut ok: bool = if flags.spans {
        ((subs).len() > 0)
    } else {
        regex_line_is_match(tail, &(*m), &(*ascii_m))
    };
    if !(ok) {
        return false;
    };
    let mut start: usize = if ((p == from) || ((data)[(p - 1)] == NL)) {
        p
    } else {
        line_begin(data, p)
    };
    let mut line_te: usize = crlf_text_end(data, start, line_end, flags.crlf);
    let mut off: usize = (p - start);
    if flags.spans && (off > 0) {
        for sub in (subs).iter_mut() {
            (*sub) = Submatch {
                start: ((*sub).start + off),
                end: ((*sub).end + off),
            };
        }
    };
    if flags.spans {
        trim_eof_empty_span(&mut (subs), (line_te - start), has_nl);
    };
    (*number) = ((*number) + advance_line_no(data, (*counted_at), start, line_cap));
    (*counted_at) = start;
    let mut full_end: usize = if has_nl { (line_end + 1) } else { line_end };
    (*out).push(LineMatch {
        number: (*number),
        start: start,
        text_end: line_te,
        full_end: full_end,
        matches: subs.clone(),
    });
    reached_limit((*out).len(), limit)
}

// apps/bgrep/search/regex.blood:235
#[inline(always)]
pub fn suffix_check_ok(mut data: &[u8], mut pos: usize, mut sc: SuffixCheck) -> bool {
    if ((pos > (data).len()) || (((data).len() - pos) < (sc.min_len as usize))) {
        return false;
    };
    let mut i: usize = 0usize;
    let mut n: usize = (sc.n as usize);
    while (i < n) {
        let mut b: u8 = (data)[(pos + ((sc.offs)[i] as usize))];
        if ((b < (sc.los)[i]) || (b > (sc.his)[i])) {
            return false;
        };
        i += 1usize;
    }
    true
}

// apps/bgrep/search/regex.blood:250
pub fn drive_regex_prefix_anchored<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut am: &rx_Matcher,
    mut hint: &[u8],
    mut skip: usize,
    mut suffix_check: Option<SuffixCheck>,
    mut alt_req_plan: &Option<AltPlan>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    let mut mlen: usize = (hint).len();
    if ((((budget_spent(limit) || (mlen < 2usize)) || (skip > mlen)) || ((data).len() < mlen))
        || (std_bytes_find_byte(&(hint), 0usize, mlen, NL) < mlen))
    {
        return ();
    };
    let mut pr: LitScanProbe = make_lit_probe(hint, false);
    if !(pr.has_pair) {
        return ();
    };
    let mut starts: usize = (((data).len() - mlen) + 1usize);
    let mut k1: usize = pr.k1;
    let mut k2: usize = pr.k2;
    let mut c1: u8 = pr.c1;
    let mut c2: u8 = pr.c2;
    let mut a: &[u8] = (&(data)[k1..(k1 + starts)]);
    let mut b: &[u8] = (&(data)[k2..(k2 + starts)]);
    if (((a).len() != starts) || ((b).len() != starts)) {
        return ();
    };
    let mut use_rare: bool =
        ((starts >= 256usize) && (((rx_BYTE_FREQ)[(c1 as usize)] as usize) <= 64usize));
    let mut at: usize = 0usize;
    let mut events: usize = 0usize;
    let mut lit_fp: usize = 0usize;
    let mut re_miss: usize = 0usize;
    let mut reprobes: u8 = 0u8;
    while (at < starts) {
        let mut hit: usize = if use_rare {
            next_byte_hit256(a, at, c1)
        } else {
            next_pair_hit128(a, b, at, c1, c2)
        };
        if (hit >= starts) {
            return ();
        };
        if !(lit_holds(data, hit, hint)) {
            lit_fp += 1usize;
            if (mlen >= 3usize)
                && (((reprobes == 0u8) && (lit_fp >= 16usize))
                    || ((reprobes == 1u8) && (lit_fp >= 64usize)))
            {
                for mm in 0usize..mlen {
                    if (mm != k1) && (mm != k2) && ((data)[(hit + mm)] != (hint)[mm]) {
                        if (reprobes == 0u8) {
                            k2 = mm;
                            c2 = (hint)[mm];
                            b = (&(data)[k2..(k2 + starts)]);
                        } else {
                            k1 = mm;
                            c1 = (hint)[mm];
                            a = (&(data)[k1..(k1 + starts)]);
                        };
                        use_rare = false;
                        break;
                    };
                }
                reprobes += 1u8;
            };
            at = (hit + 1usize);
        } else {
            let mut matched: bool = match suffix_check {
                Some(sc) => {
                    (suffix_check_ok(data, (hit + skip), sc)
                        && (sc.exact
                            || rx_is_match_bytes(&(*am), &(&(data)[(hit + skip)..(data).len()]))))
                }
                None => rx_is_match_bytes(&(*am), &(&(data)[(hit + skip)..(data).len()])),
            };
            if matched {
                at = MatchSink::on_span(&mut (*sink), data, hit, (hit + mlen), false, limit);
                if (at >= starts) {
                    return ();
                };
            } else {
                re_miss += 1usize;
                at = (hit + 1usize);
                if (re_miss >= 64usize)
                    && (at < (re_miss * 512usize))
                    && (matches!((*alt_req_plan), Some(_)))
                {
                    drive_regex_lines_from(
                        data,
                        line_begin(data, hit),
                        &(*m),
                        &(*ascii_m),
                        &(*anchor),
                        &(vec![]),
                        &(*alt_req_plan),
                        false,
                        flags,
                        limit,
                        &mut (*sink),
                    );
                    return ();
                };
            };
        };
        if use_rare {
            events += 1usize;
            if (events >= 4usize) && ((at >> 11usize) < events) {
                use_rare = false;
            };
        };
    }
}

// apps/bgrep/search/regex.blood:302
pub fn drive_regex_prefix<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut hint: &[u8],
    mut slice: LineSlice,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
    mut alt_req_plan: &Option<AltPlan>,
) -> () {
    if (budget_spent(limit) || (std_bytes_find_byte(&(hint), 0, hint.len(), NL) < hint.len())) {
        return ();
    };
    let mut pr: LitScanProbe = make_lit_probe(hint, flags.fold);
    let mut from: usize = 0;
    let mut hits: usize = 0usize;
    while (from < data.len()) {
        let mut p: usize = if !(flags.fold) && pr.has_pair {
            find_exact_adaptive(data, from, data.len(), hint, &mut (pr))
        } else {
            find_lit_probe(data, from, data.len(), hint, flags.fold, pr)
        };
        if (p >= data.len()) {
            break;
        };
        let mut line_end: usize = std_bytes_find_byte(&(data), (p + hint.len()), data.len(), NL);
        if (matches!(slice, LineSlice::Tail)) && !((*m).anchored) && !(flags.word) {
            if MatchSink::on_regex_tail(
                &mut (*sink),
                data,
                from,
                p,
                line_end,
                &(*m),
                &(*ascii_m),
                flags,
                limit,
            ) {
                break;
            };
        } else {
            let mut start: usize = line_begin(data, p);
            if !((matches!(slice, LineSlice::Anchored)) && (p > start))
                && MatchSink::on_regex_line(
                    &mut (*sink),
                    data,
                    start,
                    line_end,
                    &(*m),
                    &(*ascii_m),
                    &(*anchor),
                    flags,
                    limit,
                )
            {
                break;
            };
        };
        if (line_end >= data.len()) {
            break;
        };
        from = (line_end + 1);
        hits += 1usize;
        if (hits >= 64usize) && (from < (hits * 512usize)) && (matches!((*alt_req_plan), Some(_))) {
            drive_regex_lines_from(
                data,
                from,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                &(vec![]),
                &(*alt_req_plan),
                false,
                flags,
                limit,
                &mut (*sink),
            );
            return ();
        };
    }
}

// apps/bgrep/search/regex.blood:328
pub fn drive_regex_prefilter<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut aw: &Option<AnchorWindow>,
    mut pf: rx_Prefilter,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    match pf {
        rx_Prefilter::None => {
            drive_regex_all(data, &(*m), &(*ascii_m), &(*aw), flags, limit, &mut (*sink))
        }
        rx_Prefilter::Pair {
            first: first,
            b2: b2,
            fold2: fold2,
            gap: gap,
            min_after2: min_after2,
            prev2: prev2,
            next2: next2,
        } => {
            if (((first.min_before > data.len()) || (gap > (data.len() - first.min_before)))
                || (min_after2 >= ((data.len() - first.min_before) - gap)))
            {
                return ();
            };
            let mut last_p: usize = (((data.len() - 1) - gap) - min_after2);
            let mut from: usize = first.min_before;
            while (from <= last_p) {
                let mut p: usize = next_pair_hit(
                    data, from, last_p, first, b2, fold2, gap, min_after2, prev2, next2,
                );
                if (p >= data.len()) {
                    break;
                };
                let mut start: usize = line_begin(data, p);
                if ((p - start) < first.min_before) {
                    from = (p + 1);
                    continue;
                };
                let mut line_end: usize = std_bytes_find_byte(&(data), p, data.len(), NL);
                if ((line_end - p) > (gap + min_after2))
                    && MatchSink::on_regex_line(
                        &mut (*sink),
                        data,
                        start,
                        line_end,
                        &(*m),
                        &(*ascii_m),
                        &(*aw),
                        flags,
                        limit,
                    )
                {
                    break;
                };
                if (line_end >= data.len()) {
                    break;
                };
                from = (line_end + 1);
            }
        }
        rx_Prefilter::Byte {
            anchor: anchor,
            has_after: has_after,
            after_b: after_b,
            after_fold: after_fold,
            after_gap: after_gap,
        } => {
            if ((anchor.min_before > data.len())
                || (anchor.min_after >= (data.len() - anchor.min_before)))
            {
                return ();
            };
            let mut last_p: usize = ((data.len() - 1) - anchor.min_after);
            let mut from: usize = anchor.min_before;
            while (from <= last_p) {
                let mut p: usize = next_byte_hit(data, from, last_p, anchor);
                if (p >= data.len()) {
                    break;
                };
                let mut start: usize = line_begin(data, p);
                if ((p - start) < anchor.min_before) {
                    from = (p + 1);
                    continue;
                };
                let mut line_end: usize = std_bytes_find_byte(&(data), p, data.len(), NL);
                let mut ok: bool = ((line_end - p) > anchor.min_after);
                if ok && has_after {
                    ok = ((after_gap < (line_end - p))
                        && ((if after_fold {
                            std_bytes_find_byte2(
                                &(data),
                                (p + after_gap),
                                line_end,
                                after_b,
                                (after_b - 32u8),
                            )
                        } else {
                            std_bytes_find_byte(&(data), (p + after_gap), line_end, after_b)
                        }) < line_end));
                };
                if ok
                    && MatchSink::on_regex_line(
                        &mut (*sink),
                        data,
                        start,
                        line_end,
                        &(*m),
                        &(*ascii_m),
                        &(*aw),
                        flags,
                        limit,
                    )
                {
                    break;
                };
                if (line_end >= data.len()) {
                    break;
                };
                from = (line_end + 1);
            }
        }
    };
}

// apps/bgrep/search/regex.blood:381
pub trait PairScanner {
    fn is_whole(arg0: &Self) -> bool;
    fn next_hit(arg0: &Self, arg1: &[u8], arg2: usize) -> usize;
}
impl PairScanner for DotPair {
    fn is_whole(arg0: &Self) -> bool {
        DotPair_is_whole(*arg0)
    }
    fn next_hit(arg0: &Self, arg1: &[u8], arg2: usize) -> usize {
        DotPair_next_hit(*arg0, arg1, arg2)
    }
}
impl PairScanner for ClassPair {
    fn is_whole(arg0: &Self) -> bool {
        ClassPair_is_whole(*arg0)
    }
    fn next_hit(arg0: &Self, arg1: &[u8], arg2: usize) -> usize {
        ClassPair_next_hit(*arg0, arg1, arg2)
    }
}

// apps/bgrep/search/regex.blood:387
#[inline]
pub fn DotPair_is_whole(mut p: DotPair) -> bool {
    p.whole
}

// apps/bgrep/search/regex.blood:388
#[inline]
pub fn DotPair_next_hit(mut p: DotPair, mut data: &[u8], mut from: usize) -> usize {
    scan_dot_pair_hit(data, from, p)
}

// apps/bgrep/search/regex.blood:392
#[inline]
pub fn ClassPair_is_whole(mut p: ClassPair) -> bool {
    p.whole
}

// apps/bgrep/search/regex.blood:393
#[inline]
pub fn ClassPair_next_hit(mut p: ClassPair, mut data: &[u8], mut from: usize) -> usize {
    scan_class_pair_hit(data, from, p)
}

// apps/bgrep/search/regex.blood:399
#[inline(always)]
pub fn drive_regex_pair<S: MatchSink, P: PairScanner>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut aw: &Option<AnchorWindow>,
    mut pair: &P,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut n: usize = (data).len();
    let mut exact: bool =
        (((PairScanner::is_whole(&(*pair)) && !(flags.spans)) && !(flags.word)) && !(flags.crlf));
    let mut from: usize = 0usize;
    while (from < n) {
        let mut p: usize = PairScanner::next_hit(&(*pair), data, from);
        if (p >= n) {
            break;
        };
        if exact {
            let mut nxt: usize =
                MatchSink::on_span(&mut (*sink), data, p, (p + 1usize), false, limit);
            if (nxt >= n) {
                break;
            };
            from = nxt;
        } else {
            let mut start: usize = line_begin(data, p);
            let mut line_end: usize = std_bytes_find_byte(&(data), p, n, NL);
            if MatchSink::on_regex_line(
                &mut (*sink),
                data,
                start,
                line_end,
                &(*m),
                &(*ascii_m),
                &(*aw),
                flags,
                limit,
            ) {
                break;
            };
            if (line_end >= n) {
                break;
            };
            from = (line_end + 1usize);
        };
    }
}

// apps/bgrep/search/regex.blood:425
pub fn drive_regex_dot_pair<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut aw: &Option<AnchorWindow>,
    mut dp: DotPair,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    drive_regex_pair(
        data,
        &(*m),
        &(*ascii_m),
        &(*aw),
        &(dp),
        flags,
        limit,
        &mut (*sink),
    );
}

// apps/bgrep/search/regex.blood:431
pub fn drive_regex_class_pair<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut aw: &Option<AnchorWindow>,
    mut cp: ClassPair,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    drive_regex_pair(
        data,
        &(*m),
        &(*ascii_m),
        &(*aw),
        &(cp),
        flags,
        limit,
        &mut (*sink),
    );
}

// apps/bgrep/search/regex.blood:436
pub fn drive_regex_all<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut at: usize = 0;
    while (at < data.len()) {
        let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), NL);
        if MatchSink::on_regex_line(
            &mut (*sink),
            data,
            at,
            end,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            flags,
            limit,
        ) {
            break;
        };
        if (end >= data.len()) {
            break;
        };
        at = (end + 1);
    }
}

// apps/bgrep/search/regex.blood:450
#[inline]
pub fn next_hint_pos(
    mut data: &[u8],
    mut cursor: usize,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut cached: &mut Vec<usize>,
    mut fold: bool,
    mut mode: &mut u8,
    mut fp_streak: &mut usize,
) -> usize {
    if let Some(hp) = (hint_plan.as_ref())
        && !(hp.each)
    {
        return match alt_next_dispatch(data, cursor, &(hp), false, &mut (*mode), &mut (*fp_streak))
        {
            Some(sm) => sm.start,
            None => data.len(),
        };
    };
    let mut best: usize = data.len();
    for i in 0..(*hints).len() {
        let mut at: usize = (*cached)[i];
        if ((at == NO_POS) || (at < cursor)) {
            at = find_lit(data, cursor, data.len(), &(((*hints)[i]).as_slice()), fold);
            (*cached)[i] = at;
        };
        if (at < best) {
            best = at;
        };
    }
    best
}

// apps/bgrep/search/regex.blood:470
pub fn drive_regex_lines<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut tail_ok: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    drive_regex_lines_from(
        data,
        0usize,
        &(*m),
        &(*ascii_m),
        &(*anchor),
        &(*hints),
        &(*hint_plan),
        tail_ok,
        flags,
        limit,
        &mut (*sink),
    );
}

// apps/bgrep/search/regex.blood:474
pub fn drive_regex_lines_from<S: MatchSink>(
    mut data: &[u8],
    mut start_cursor: usize,
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut tail_ok: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut use_plan: bool = (if let Some(hp) = (hint_plan.as_ref())
        && !(hp.each)
    {
        true
    } else {
        false
    });
    let mut cached: Vec<usize> = Vec::<usize>::new();
    if !(use_plan) {
        for _i in 0..(*hints).len() {
            (cached).push(NO_POS);
        }
    };
    let mut cursor: usize = start_cursor;
    let mut mode: u8 = 0u8;
    let mut fp_streak: usize = 0;
    while (cursor < data.len()) {
        let mut best: usize = next_hint_pos(
            data,
            cursor,
            &(*hints),
            &(*hint_plan),
            &mut (cached),
            flags.fold,
            &mut (mode),
            &mut (fp_streak),
        );
        if (best >= data.len()) {
            break;
        };
        let mut line_end: usize = std_bytes_find_byte(&(data), best, data.len(), NL);
        if tail_ok {
            if MatchSink::on_regex_tail(
                &mut (*sink),
                data,
                cursor,
                best,
                line_end,
                &(*m),
                &(*ascii_m),
                flags,
                limit,
            ) {
                break;
            };
        } else {
            let mut start: usize = line_begin(data, best);
            if MatchSink::on_regex_line(
                &mut (*sink),
                data,
                start,
                line_end,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                flags,
                limit,
            ) {
                break;
            };
        };
        if (line_end >= data.len()) {
            break;
        };
        cursor = (line_end + 1);
    }
}

// apps/bgrep/search/regex.blood:499
pub fn drive_regex_lines_adaptive<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut alt_req_plan: &Option<AltPlan>,
    mut tail_ok: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut alt_ok: bool = (if let Some(ap) = (alt_req_plan.as_ref())
        && !(ap.each)
    {
        true
    } else {
        false
    });
    if !(alt_ok) {
        drive_regex_lines(
            data,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            &(*hints),
            &(*hint_plan),
            tail_ok,
            flags,
            limit,
            &mut (*sink),
        );
        return ();
    };
    let mut use_plan: bool = (if let Some(hp) = (hint_plan.as_ref())
        && !(hp.each)
    {
        true
    } else {
        false
    });
    let mut cached: Vec<usize> = Vec::<usize>::new();
    if !(use_plan) {
        for _i in 0..(*hints).len() {
            (cached).push(NO_POS);
        }
    };
    let mut cursor: usize = 0usize;
    let mut mode: u8 = 0u8;
    let mut fp_streak: usize = 0usize;
    let mut hits: usize = 0usize;
    let mut pri_bph: usize = 0usize;
    while (cursor < data.len()) {
        let mut best: usize = next_hint_pos(
            data,
            cursor,
            &(*hints),
            &(*hint_plan),
            &mut (cached),
            flags.fold,
            &mut (mode),
            &mut (fp_streak),
        );
        if (best >= data.len()) {
            return ();
        };
        let mut line_end: usize = std_bytes_find_byte(&(data), best, data.len(), NL);
        if tail_ok {
            if MatchSink::on_regex_tail(
                &mut (*sink),
                data,
                cursor,
                best,
                line_end,
                &(*m),
                &(*ascii_m),
                flags,
                limit,
            ) {
                return ();
            };
        } else {
            let mut start: usize = line_begin(data, best);
            if MatchSink::on_regex_line(
                &mut (*sink),
                data,
                start,
                line_end,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                flags,
                limit,
            ) {
                return ();
            };
        };
        if (line_end >= data.len()) {
            return ();
        };
        cursor = (line_end + 1);
        hits += 1usize;
        if (hits >= 64usize) && (cursor < (hits * 512usize)) {
            pri_bph = (cursor / hits);
            break;
        };
    }
    if (cursor >= data.len()) {
        return ();
    };
    let mut trial_start: usize = cursor;
    let mut alt_hits: usize = 0usize;
    let mut alt_mode: u8 = 0u8;
    let mut alt_fp: usize = 0usize;
    let mut empty_hints: Vec<Vec<u8>> = vec![];
    let mut alt_flags: MatchFlags = MatchFlags {
        fold: false,
        ..flags
    };
    let mut keep_alt: bool = true;
    while (cursor < data.len()) {
        let mut best: usize = next_hint_pos(
            data,
            cursor,
            &(empty_hints),
            &(*alt_req_plan),
            &mut (cached),
            false,
            &mut (alt_mode),
            &mut (alt_fp),
        );
        if (best >= data.len()) {
            return ();
        };
        let mut line_end: usize = std_bytes_find_byte(&(data), best, data.len(), NL);
        let mut start: usize = line_begin(data, best);
        if MatchSink::on_regex_line(
            &mut (*sink),
            data,
            start,
            line_end,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            alt_flags,
            limit,
        ) {
            return ();
        };
        if (line_end >= data.len()) {
            return ();
        };
        cursor = (line_end + 1);
        alt_hits += 1usize;
        let mut span: usize = (cursor - trial_start);
        if (alt_hits >= 64usize) {
            keep_alt = ((span * 4usize) >= ((pri_bph * alt_hits) * 5usize));
            break;
        };
        if (span >= (64usize * 512usize)) {
            break;
        };
    }
    if (cursor >= data.len()) {
        return ();
    };
    if keep_alt {
        drive_regex_lines_from(
            data,
            cursor,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            &(vec![]),
            &(*alt_req_plan),
            false,
            alt_flags,
            limit,
            &mut (*sink),
        );
    } else {
        drive_regex_lines_from(
            data,
            cursor,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            &(*hints),
            &(*hint_plan),
            tail_ok,
            flags,
            limit,
            &mut (*sink),
        );
    };
}

// apps/bgrep/search/regex.blood:569
pub fn want_whole_ascii_check(
    mut uni_m: &rx_Matcher,
    mut asc_m: &rx_Matcher,
    mut hints: &Vec<Vec<u8>>,
    mut fold: bool,
) -> bool {
    if ((*hints).len() > 0) {
        if fold && any_needs_uni_fold(&(*hints)) {
            return true;
        };
        return (((((*hints).len() == 1usize) && (((*hints)[0]).len() == 1usize))
            && !(matches!((*uni_m).prefilter, rx_Prefilter::Pair { .. })))
            && (matches!((*asc_m).prefilter, rx_Prefilter::Pair { .. })));
    };
    match (*uni_m).prefilter {
        rx_Prefilter::None => true,
        rx_Prefilter::Byte { .. } => {
            matches!((*asc_m).prefilter, rx_Prefilter::Pair { .. })
        }
        rx_Prefilter::Pair { .. } => false,
    }
}

// apps/bgrep/search/regex.blood:581
pub fn drive_regex_whole_buf<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if budget_spent(limit) {
        return ();
    };
    let mut direct: bool = (!(flags.spans) && (matches!((*anchor), None)));
    let mut cursor: usize = 0;
    while (cursor < data.len()) {
        match rx_find_bytes(&(*m), &(&(data)[cursor..data.len()])) {
            None => break,
            Some(sp) => {
                let mut hit_at: usize = (cursor + sp.lo);
                if direct {
                    let mut next: usize = MatchSink::on_span(
                        &mut (*sink),
                        data,
                        hit_at,
                        (cursor + sp.hi),
                        false,
                        limit,
                    );
                    if (next >= data.len()) {
                        break;
                    };
                    cursor = next;
                } else {
                    let mut start: usize = line_begin(data, hit_at);
                    let mut line_end: usize =
                        std_bytes_find_byte(&(data), (cursor + sp.hi), data.len(), NL);
                    if MatchSink::on_regex_line(
                        &mut (*sink),
                        data,
                        start,
                        line_end,
                        &(*m),
                        &(*ascii_m),
                        &(*anchor),
                        flags,
                        limit,
                    ) {
                        break;
                    };
                    if (line_end >= data.len()) {
                        break;
                    };
                    cursor = (line_end + 1);
                };
            }
        };
    }
}

// apps/bgrep/search/regex.blood:608
pub fn drive_regex_dispatch<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut alt_req_plan: &Option<AltPlan>,
    mut use_hints: bool,
    mut slice: LineSlice,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut whole_buf_ok: bool,
    mut sink: &mut S,
) -> () {
    if use_hints {
        if ((*hints).len() == 1) {
            let mut h: &[u8] = ((*hints)[0]).as_slice();
            if ((h).len() == 1usize) {
                if let rx_Prefilter::Pair { .. } = ((*m).prefilter) {
                    drive_regex_prefilter(
                        data,
                        &(*m),
                        &(*ascii_m),
                        &(*anchor),
                        (*m).prefilter,
                        flags,
                        limit,
                        &mut (*sink),
                    );
                    return ();
                };
                if let rx_Prefilter::Byte {
                    anchor: pa,
                    has_after: has_after,
                    ..
                } = ((*m).prefilter)
                {
                    let mut hint_f: usize = if flags.fold {
                        freq_fold((h)[0])
                    } else {
                        ((rx_BYTE_FREQ)[((h)[0] as usize)] as usize)
                    };
                    let mut pf_f: usize = if pa.fold {
                        freq_fold(pa.b)
                    } else {
                        ((rx_BYTE_FREQ)[(pa.b as usize)] as usize)
                    };
                    if ((pf_f < hint_f) || ((pf_f == hint_f) && has_after)) {
                        drive_regex_prefilter(
                            data,
                            &(*m),
                            &(*ascii_m),
                            &(*anchor),
                            (*m).prefilter,
                            flags,
                            limit,
                            &mut (*sink),
                        );
                        return ();
                    };
                };
            };
            drive_regex_prefix(
                data,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                h,
                slice,
                flags,
                limit,
                &mut (*sink),
                &(*alt_req_plan),
            );
            return ();
        };
        if let Some(_) = (alt_req_plan.as_ref()) {
            drive_regex_lines_adaptive(
                data,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                &(*hints),
                &(*hint_plan),
                &(*alt_req_plan),
                matches!(slice, LineSlice::Tail),
                flags,
                limit,
                &mut (*sink),
            );
        } else {
            drive_regex_lines(
                data,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                &(*hints),
                &(*hint_plan),
                matches!(slice, LineSlice::Tail),
                flags,
                limit,
                &mut (*sink),
            );
        };
        return ();
    };
    if let Some(aw) = (anchor.as_ref()) {
        if ((aw.lit).len() >= 2)
            && ((!(aw.lit_has_sk) || !(aw.fold)) || !(data_has_ascii_fold_twin(data)))
        {
            let mut lit: &[u8] = (aw.lit).as_slice();
            let mut from: usize = 0;
            while (from < data.len()) {
                let mut p: usize = find_lit_probe(data, from, data.len(), lit, aw.fold, aw.probe);
                if (p >= data.len()) {
                    break;
                };
                let mut start: usize = line_begin(data, p);
                let mut line_end: usize =
                    std_bytes_find_byte(&(data), (p + lit.len()), data.len(), NL);
                let mut te: usize = crlf_text_end(data, start, line_end, flags.crlf);
                let mut ahit: usize = if ((p + lit.len()) <= te) {
                    (p - start)
                } else {
                    NO_POS
                };
                let mut hflags: MatchFlags = MatchFlags {
                    anchor_hit: ahit,
                    ..flags
                };
                if MatchSink::on_regex_line(
                    &mut (*sink),
                    data,
                    start,
                    line_end,
                    &(*m),
                    &(*ascii_m),
                    &(*anchor),
                    hflags,
                    limit,
                ) {
                    break;
                };
                if (line_end >= data.len()) {
                    break;
                };
                from = (line_end + 1);
            }
            return ();
        };
    };
    if whole_buf_ok
        && !(flags.crlf)
        && rx_Matcher_has_teddy(&(*m))
        && rx_Matcher_teddy_is_full(&(*m))
    {
        drive_regex_whole_buf(
            data,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            flags,
            limit,
            &mut (*sink),
        );
        return ();
    };
    if !(matches!((*m).prefilter, rx_Prefilter::None)) {
        drive_regex_prefilter(
            data,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            (*m).prefilter,
            flags,
            limit,
            &mut (*sink),
        );
        return ();
    };
    if whole_buf_ok && !(flags.crlf) {
        drive_regex_whole_buf(
            data,
            &(*m),
            &(*ascii_m),
            &(*anchor),
            flags,
            limit,
            &mut (*sink),
        );
        return ();
    };
    drive_regex_all(
        data,
        &(*m),
        &(*ascii_m),
        &(*anchor),
        flags,
        limit,
        &mut (*sink),
    );
}

// apps/bgrep/search/regex.blood:673
pub fn drive_regex_block<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut anchor: &Option<AnchorWindow>,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut alt_req_plan: &Option<AltPlan>,
    mut slice: LineSlice,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut whole_buf_ok: bool,
    mut sink: &mut S,
) -> () {
    let mut has_hints: bool = ((*hints).len() > 0);
    if whole_buf_ok
        && !(flags.crlf)
        && rx_Matcher_has_teddy(&(*m))
        && rx_Matcher_teddy_is_full(&(*m))
    {
        if (!(has_hints) || (flags.fold && any_needs_uni_fold(&(*hints)))) {
            drive_regex_whole_buf(
                data,
                &(*m),
                &(*ascii_m),
                &(*anchor),
                flags,
                limit,
                &mut (*sink),
            );
            return ();
        };
    };
    if !(flags.pike_spans)
        && let Some(am) = ascii_m.as_ref()
    {
        if want_whole_ascii_check(&(*m), &(am), &(*hints), flags.fold) && std_bytes_is_ascii(data) {
            drive_regex_dispatch(
                data,
                &(am),
                &(None),
                &(*anchor),
                &(*hints),
                &(*hint_plan),
                &(*alt_req_plan),
                has_hints,
                slice,
                flags,
                limit,
                (whole_buf_ok && rx_Matcher_has_flat_dfa(am)),
                &mut (*sink),
            );
            return ();
        };
    };
    let mut uni_hints_ok: bool = (has_hints
        && ((!(flags.fold) || !(any_needs_uni_fold(&(*hints))))
            || (all_needles_ascii(&(*hints)) && !(data_has_ascii_fold_twin(data)))));
    drive_regex_dispatch(
        data,
        &(*m),
        &(*ascii_m),
        &(*anchor),
        &(*hints),
        &(*hint_plan),
        &(*alt_req_plan),
        uni_hints_ok,
        slice,
        flags,
        limit,
        whole_buf_ok,
        &mut (*sink),
    );
}

// apps/bgrep/search/regex.blood:692
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AtomSet {
    pub ok: bool,
    pub non_ascii: bool,
    pub lo: usize,
    pub hi: usize,
}

// apps/bgrep/search/regex.blood:695
#[inline]
pub fn aset_add(mut s: &mut AtomSet, mut b: u8, mut fold: bool) -> () {
    if (b < 64u8) {
        (*s).lo = ((*s).lo | (1usize << (b as usize)));
    } else if (b < 128u8) {
        let mut lb: u8 = if fold && (b >= b'A') && (b <= b'Z') {
            (b | 32u8)
        } else {
            b
        };
        let mut ub: u8 = if fold && (b >= b'a') && (b <= b'z') {
            (b - 32u8)
        } else {
            b
        };
        if fold && ((lb == b's') || (lb == b'k')) {
            (*s).non_ascii = true;
        };
        (*s).hi =
            (((*s).hi | (1usize << ((lb - 64u8) as usize))) | (1usize << ((ub - 64u8) as usize)));
    };
}

// apps/bgrep/search/regex.blood:705
pub fn aset_from_class(mut q: &str, mut start: usize, mut end: usize, mut fold: bool) -> AtomSet {
    let mut bad: AtomSet = AtomSet {
        ok: false,
        non_ascii: true,
        lo: 0usize,
        hi: 0usize,
    };
    let mut s: AtomSet = AtomSet {
        ok: true,
        non_ascii: false,
        lo: 0usize,
        hi: 0usize,
    };
    let mut neg: bool = ((q).as_bytes()[start] == b'^');
    let mut k: usize = if neg { (start + 1usize) } else { start };
    while (k < end) {
        let mut bc: u8 = (q).as_bytes()[k];
        if (bc == b'[') && ((k + 1usize) < end) && ((q).as_bytes()[(k + 1usize)] == b':') {
            return bad;
        };
        let mut b: u8 = bc;
        if (bc == b'\\') {
            if ((k + 1usize) >= end) {
                return bad;
            };
            let mut ec: u8 = (q).as_bytes()[(k + 1usize)];
            if (ec == b'd') {
                s.lo = (s.lo | 0x03FF_0000_0000_0000usize);
                s.non_ascii = true;
                k += 2usize;
                continue;
            };
            if (ec == b'w') {
                s.lo = (s.lo | 0x03FF_0000_0000_0000usize);
                s.hi = (s.hi | 0x07FF_FFFE_87FF_FFFEusize);
                s.non_ascii = true;
                k += 2usize;
                continue;
            };
            if (ec >= 32u8) && (ec < 127u8) && is_regex_meta(ec) {
                b = ec;
                k += 1usize;
            } else {
                return bad;
            };
        } else if (bc >= 128u8) {
            return bad;
        };
        if ((k + 2usize) < end)
            && ((q).as_bytes()[(k + 1usize)] == b'-')
            && ((q).as_bytes()[(k + 2usize)] != b']')
        {
            let mut hi_b: u8 = (q).as_bytes()[(k + 2usize)];
            if (((hi_b == b'\\') || (hi_b >= 128u8)) || (hi_b < b)) {
                return bad;
            };
            let mut x: u8 = b;
            {
                loop {
                    aset_add(&mut (s), x, fold);
                    if (x == hi_b) {
                        break;
                    };
                    x += 1u8;
                }
            };
            k += 3usize;
        } else {
            aset_add(&mut (s), b, fold);
            k += 1usize;
        };
    }
    if neg {
        s.lo = (s.lo ^ 0xFFFF_FFFF_FFFF_FFFFusize);
        s.hi = (s.hi ^ 0xFFFF_FFFF_FFFF_FFFFusize);
        s.non_ascii = true;
    };
    s
}

// apps/bgrep/search/regex.blood:738
pub fn pattern_needs_pike_spans(mut q: &str) -> bool {
    pattern_needs_pike_spans_fold(q, false)
}

// apps/bgrep/search/regex.blood:742
pub fn pattern_needs_pike_spans_fold(mut q: &str, mut init_fold: bool) -> bool {
    let mut no_set: AtomSet = AtomSet {
        ok: false,
        non_ascii: true,
        lo: 0usize,
        hi: 0usize,
    };
    let mut i: usize = 0;
    let mut depth: usize = 0;
    let mut in_fold: bool = init_fold;
    let mut fold_dirty: bool = false;
    let mut saw_var_quant: bool = false;
    let mut prev_unbounded: bool = false;
    let mut prev_set: AtomSet = no_set;
    let mut tail_phase: u8 = 0u8;
    let mut tail_lo: usize = 0usize;
    let mut tail_hi: usize = 0usize;
    while (i < (*q).len()) {
        let mut c: u8 = (q).as_bytes()[i];
        if (c == b'|') {
            return true;
        };
        if ((c == b'^') || (c == b'$')) {
            if (tail_phase > 0u8) {
                return true;
            };
            i += 1;
            continue;
        };
        if (c == b'(') {
            if ((i + 1) < (*q).len()) && ((q).as_bytes()[(i + 1)] == b'?') {
                if ((i + 2) >= (*q).len()) {
                    return true;
                };
                let mut nxt: u8 = (q).as_bytes()[(i + 2)];
                if (nxt == b':') {
                    depth += 1;
                    i += 3;
                    continue;
                };
                let mut k: usize = (i + 2);
                let mut saw_flag: bool = false;
                while (k < (*q).len()) {
                    let mut fc: u8 = (q).as_bytes()[k];
                    if ((((fc == b'i') || (fc == b's')) || (fc == b'u')) || (fc == b'-')) {
                        if (fc == b'i') {
                            in_fold = true;
                        };
                        if (fc == b'-') {
                            fold_dirty = true;
                        };
                        saw_flag = true;
                        k += 1;
                    } else {
                        break;
                    };
                }
                if saw_flag && (k < (*q).len()) && ((q).as_bytes()[k] == b')') {
                    i = (k + 1);
                    continue;
                };
                if saw_flag && (k < (*q).len()) && ((q).as_bytes()[k] == b':') {
                    fold_dirty = true;
                    depth += 1;
                    i = (k + 1);
                    continue;
                };
                return true;
            };
            depth += 1;
            i += 1;
            continue;
        };
        if (c == b')') {
            if (depth == 0) {
                return true;
            };
            depth -= 1;
            i += 1;
            if (i < (*q).len()) {
                let mut qch: u8 = (q).as_bytes()[i];
                if ((((qch == b'*') || (qch == b'+')) || (qch == b'?')) || (qch == b'{')) {
                    return true;
                };
            };
            continue;
        };
        if (c == b'\\') && ((i + 1) < (*q).len()) {
            let mut ec: u8 = (q).as_bytes()[(i + 1)];
            if ((((((ec == b'A') || (ec == b'z')) || (ec == b'b')) || (ec == b'B'))
                || (ec == b'<'))
                || (ec == b'>'))
            {
                if (tail_phase > 0u8) {
                    return true;
                };
                i += 2;
                continue;
            };
        };
        let mut cur_set: AtomSet = no_set;
        if (c == b'[') {
            let mut k: usize = (i + 1);
            if (k < (*q).len()) && ((q).as_bytes()[k] == b'^') {
                k += 1;
            };
            let mut cs: usize = k;
            let mut closed: bool = false;
            while (k < (*q).len()) {
                let mut bc: u8 = (q).as_bytes()[k];
                if (bc == b'\\') {
                    k += if ((k + 1) < (*q).len()) { 2 } else { 1 };
                    continue;
                };
                if (bc == b'[') && ((k + 1) < (*q).len()) && ((q).as_bytes()[(k + 1)] == b':') {
                    k += 2;
                    while ((k + 1) < (*q).len())
                        && !(((q).as_bytes()[k] == b':') && ((q).as_bytes()[(k + 1)] == b']'))
                    {
                        k += 1;
                    }
                    k += if ((k + 1) < (*q).len()) { 2 } else { 1 };
                    continue;
                };
                if (bc == b']') && (k > cs) {
                    closed = true;
                    k += 1;
                    break;
                };
                k += 1;
            }
            if !(closed) {
                return true;
            };
            if !(fold_dirty) {
                cur_set = aset_from_class(q, (i + 1usize), (k - 1usize), in_fold);
            };
            i = k;
        } else if (c == b'\\') {
            if ((i + 1) >= (*q).len()) {
                return true;
            };
            let mut ec: u8 = (q).as_bytes()[(i + 1)];
            if (((ec == b'p') || (ec == b'P'))
                || (((((ec == b'x') || (ec == b'u')) || (ec == b'U')) && ((i + 2) < (*q).len()))
                    && ((q).as_bytes()[(i + 2)] == b'{')))
            {
                if ((i + 2) >= (*q).len()) {
                    return true;
                };
                if ((q).as_bytes()[(i + 2)] == b'{') {
                    let mut k: usize = (i + 3);
                    while (k < (*q).len()) && ((q).as_bytes()[k] != b'}') {
                        k += 1;
                    }
                    if (k >= (*q).len()) {
                        return true;
                    };
                    i = (k + 1);
                } else {
                    i += 3;
                };
            } else if (((ec == b'x') || (ec == b'u')) || (ec == b'U')) {
                let mut need: usize = if (ec == b'x') {
                    4
                } else if (ec == b'u') {
                    6
                } else {
                    10
                };
                if ((i + need) > (*q).len()) {
                    return true;
                };
                i += need;
            } else if (ec >= 49u8) && (ec <= 57u8) {
                return true;
            } else {
                if !(fold_dirty) {
                    if (ec == b'd') {
                        cur_set = AtomSet {
                            ok: true,
                            non_ascii: true,
                            lo: 0x03FF_0000_0000_0000usize,
                            hi: 0usize,
                        };
                    } else if (ec == b'w') {
                        cur_set = AtomSet {
                            ok: true,
                            non_ascii: true,
                            lo: 0x03FF_0000_0000_0000usize,
                            hi: 0x07FF_FFFE_87FF_FFFEusize,
                        };
                    } else if (ec >= 32u8) && (ec < 127u8) && is_regex_meta(ec) {
                        let mut tmp: AtomSet = AtomSet {
                            ok: true,
                            non_ascii: false,
                            lo: 0usize,
                            hi: 0usize,
                        };
                        aset_add(&mut (tmp), ec, false);
                        cur_set = tmp;
                    };
                };
                i += 2;
            };
        } else if ((((c == b'*') || (c == b'+')) || (c == b'?')) || (c == b'{')) {
            return true;
        } else if (c >= 128u8) {
            i += std_text_scalar_len(c);
        } else {
            if !(fold_dirty) && (c != b'.') {
                let mut tmp: AtomSet = AtomSet {
                    ok: true,
                    non_ascii: false,
                    lo: 0usize,
                    hi: 0usize,
                };
                aset_add(&mut (tmp), c, in_fold);
                cur_set = tmp;
            };
            i += 1;
        };
        let mut cur_var: bool = false;
        let mut cur_unbounded: bool = false;
        let mut cur_min: usize = 1usize;
        if (i < (*q).len()) {
            let mut qc: u8 = (q).as_bytes()[i];
            if (((qc == b'*') || (qc == b'+')) || (qc == b'?')) {
                cur_var = true;
                cur_unbounded = (qc != b'?');
                if (qc != b'+') {
                    cur_min = 0usize;
                };
                i += 1;
                if (i < (*q).len()) {
                    let mut mc: u8 = (q).as_bytes()[i];
                    if ((((mc == b'?') || (mc == b'+')) || (mc == b'*')) || (mc == b'{')) {
                        return true;
                    };
                };
            } else if (qc == b'{') {
                let mut k: usize = (i + 1);
                let mut min_v: usize = 0;
                let mut saw_min: bool = false;
                while (k < (*q).len()) && ((q).as_bytes()[k] >= b'0') && ((q).as_bytes()[k] <= b'9')
                {
                    saw_min = true;
                    if (min_v < 1000000) {
                        min_v = ((min_v * 10) + (((q).as_bytes()[k] - 48u8) as usize));
                    };
                    k += 1;
                }
                if (k < (*q).len()) && ((q).as_bytes()[k] == b',') {
                    k += 1;
                    let mut max_v: usize = 0;
                    let mut saw_max: bool = false;
                    while (k < (*q).len())
                        && ((q).as_bytes()[k] >= b'0')
                        && ((q).as_bytes()[k] <= b'9')
                    {
                        saw_max = true;
                        if (max_v < 1000000) {
                            max_v = ((max_v * 10) + (((q).as_bytes()[k] - 48u8) as usize));
                        };
                        k += 1;
                    }
                    cur_var = ((!(saw_max) || !(saw_min)) || (max_v != min_v));
                    cur_unbounded = !(saw_max);
                };
                if (((k >= (*q).len()) || ((q).as_bytes()[k] != b'}')) || !(saw_min)) {
                    return true;
                };
                cur_min = min_v;
                i = (k + 1);
                if (i < (*q).len()) {
                    let mut mc: u8 = (q).as_bytes()[i];
                    if ((((mc == b'?') || (mc == b'+')) || (mc == b'*')) || (mc == b'{')) {
                        return true;
                    };
                };
            };
        };
        if (tail_phase == 2u8) {
            return true;
        };
        if (tail_phase == 1u8) {
            if cur_unbounded
                && cur_set.ok
                && !(cur_set.non_ascii)
                && ((cur_set.lo | tail_lo) == tail_lo)
                && ((cur_set.hi | tail_hi) == tail_hi)
            {
                tail_phase = 2u8;
            } else {
                return true;
            };
        } else if saw_var_quant
            && !((((prev_set.ok && cur_set.ok) && (!(prev_set.non_ascii) || !(cur_set.non_ascii)))
                && ((prev_set.lo & cur_set.lo) == 0usize))
                && ((prev_set.hi & cur_set.hi) == 0usize))
        {
            if prev_unbounded
                && prev_set.ok
                && !(prev_set.non_ascii)
                && !(cur_var)
                && (cur_min >= 1usize)
                && cur_set.ok
                && !(cur_set.non_ascii)
                && ((cur_set.lo | prev_set.lo) == prev_set.lo)
                && ((cur_set.hi | prev_set.hi) == prev_set.hi)
            {
                tail_phase = 1u8;
                tail_lo = prev_set.lo;
                tail_hi = prev_set.hi;
            } else {
                return true;
            };
        };
        saw_var_quant = cur_var;
        prev_unbounded = cur_unbounded;
        prev_set = cur_set;
    }
    ((depth != 0) || (tail_phase == 1u8))
}

// apps/bgrep/search/regex.blood:894
pub fn pcre_spans_line_scratch(
    mut m: &rx_PcreMatcher,
    mut line: &[u8],
    mut start_at: usize,
    mut has_nl: bool,
    mut sc: &mut rx_PcreScratch,
    mut matched: &mut bool,
) -> Result<Vec<Submatch>, Errno> {
    Ok({
        let mut out: Vec<Submatch> = Vec::<Submatch>::new();
        let mut pos: usize = start_at;
        let mut has_last_ne: bool = false;
        let mut last_ne_end: usize = 0;
        {
            loop {
                let mut sp_opt: Option<rx_Span> = match (|| -> Result<_, rx_MatchLimitExceeded> {
                    Ok({ (rx_PcreMatcher_try_find_at_scratch(&(*m), line, pos, &mut (*sc)))? })
                })() {
                    Ok(value) => value,
                    Err(rx_MatchLimitExceeded {}) => {
                        return Err(Errno {
                            code: ERR_PCRE_MATCH_LIMIT,
                        });
                    }
                };
                match sp_opt {
                    None => break,
                    Some(sp) => {
                        let mut hi: usize = if (sp.hi < sp.lo) { sp.lo } else { sp.hi };
                        if (sp.lo == hi) {
                            if has_last_ne && (sp.lo == last_ne_end) {
                                if (pos >= line.len()) {
                                    break;
                                };
                                pos += 1;
                                continue;
                            };
                            if (sp.lo == line.len()) && !(has_nl) && (line.len() > 0) {
                                (*matched) = true;
                                break;
                            };
                            (out).push(Submatch {
                                start: sp.lo,
                                end: hi,
                            });
                            (*matched) = true;
                            let mut base: usize = if (hi > pos) { hi } else { pos };
                            if (base >= line.len()) {
                                break;
                            };
                            pos = (base + 1);
                        } else {
                            (out).push(Submatch {
                                start: sp.lo,
                                end: hi,
                            });
                            (*matched) = true;
                            has_last_ne = true;
                            last_ne_end = hi;
                            if (hi > pos) {
                                pos = hi;
                            } else {
                                if (pos >= line.len()) {
                                    break;
                                };
                                pos += 1;
                            };
                        };
                    }
                };
            }
        };
        out.clone()
    })
}

// apps/bgrep/search/regex.blood:950
#[inline]
pub fn pcre_try_find_line(
    mut m: &rx_PcreMatcher,
    mut line: &[u8],
    mut start_at: usize,
    mut sc: &mut rx_PcreScratch,
) -> Result<Option<rx_Span>, Errno> {
    Ok({
        match (|| -> Result<_, rx_MatchLimitExceeded> {
            Ok({ (rx_PcreMatcher_try_find_at_scratch(&(*m), line, start_at, &mut (*sc)))? })
        })() {
            Ok(value) => value,
            Err(rx_MatchLimitExceeded {}) => {
                return Err(Errno {
                    code: ERR_PCRE_MATCH_LIMIT,
                });
            }
        }
    })
}

// apps/bgrep/search/regex.blood:959
pub fn drive_pcre_block<S: MatchSink>(
    mut data: &[u8],
    mut m: &rx_PcreMatcher,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> Result<(), Errno> {
    Ok({
        if (budget_spent(limit) || (data.len() == 0)) {
            return Ok(());
        };
        let mut matched_lines: usize = 0;
        if rx_PcreMatcher_has_buf_prefilter(&(*m), flags.crlf) {
            let mut needs_sc: bool = rx_PcreMatcher_buf_prefilter_needs_scratch(&(*m));
            let mut next_p: usize = if !(needs_sc) {
                rx_PcreMatcher_find_buf_candidate_fast(&(*m), data, 0, flags.crlf)
            } else {
                0
            };
            if !(needs_sc) && (next_p >= data.len()) {
                return Ok(());
            };
            let mut sc: rx_PcreScratch = rx_PcreMatcher_scratch(&(*m));
            let mut is_start: bool = rx_PcreMatcher_buf_candidate_is_start(&(*m));
            let mut from: usize = 0;
            let mut have_first: bool = !(needs_sc);
            while (from < data.len()) {
                let mut p: usize = if have_first {
                    have_first = false;
                    next_p
                } else if !(needs_sc) {
                    rx_PcreMatcher_find_buf_candidate_fast(&(*m), data, from, flags.crlf)
                } else {
                    rx_PcreMatcher_find_buf_candidate(&(*m), data, from, flags.crlf, &mut (sc))
                };
                if (p >= data.len()) {
                    return Ok(());
                };
                let mut start: usize = line_begin(data, p);
                let mut line_end: usize = std_bytes_find_byte(&(data), p, data.len(), NL);
                let mut full_end: usize = if (line_end < data.len()) {
                    (line_end + 1)
                } else {
                    line_end
                };
                let mut has_nl: bool = (full_end > line_end);
                let mut te: usize = crlf_text_end(data, start, line_end, flags.crlf);
                let mut line: &[u8] = (&(data)[start..te]);
                if rx_PcreMatcher_line_passes_prefilter(&(*m), line) {
                    let mut start_at: usize = if is_start && (p >= start) && (p <= te) {
                        (p - start)
                    } else {
                        0
                    };
                    if flags.spans {
                        let mut line_hit: bool = false;
                        let mut subs: Vec<Submatch> = (pcre_spans_line_scratch(
                            &(*m),
                            line,
                            start_at,
                            has_nl,
                            &mut (sc),
                            &mut (line_hit),
                        ))?;
                        if ((subs).len() > 0) {
                            for k in 0..(subs).len() {
                                let mut sm: Submatch = (subs)[k];
                                let _ = MatchSink::on_span(
                                    &mut (*sink),
                                    data,
                                    (start + sm.start),
                                    (start + sm.end),
                                    true,
                                    limit,
                                );
                            }
                            matched_lines += 1;
                            if reached_limit(matched_lines, limit) {
                                return Ok(());
                            };
                        } else if line_hit {
                            let _ =
                                MatchSink::on_span(&mut (*sink), data, start, start, false, limit);
                            matched_lines += 1;
                            if reached_limit(matched_lines, limit) {
                                return Ok(());
                            };
                        };
                    } else if let Some(sp) =
                        ((pcre_try_find_line(&(*m), line, start_at, &mut (sc)))?)
                    {
                        let mut nxt: usize = MatchSink::on_span(
                            &mut (*sink),
                            data,
                            (start + sp.lo),
                            (start + sp.hi),
                            false,
                            limit,
                        );
                        matched_lines += 1;
                        if (reached_limit(matched_lines, limit) || (nxt >= data.len())) {
                            return Ok(());
                        };
                    };
                };
                if (full_end == line_end) && (line_end == data.len()) {
                    return Ok(());
                };
                from = full_end;
            }
            return Ok(());
        };
        let mut sc: rx_PcreScratch = rx_PcreMatcher_scratch(&(*m));
        let mut min_line: usize = rx_PcreMatcher_min_line_bytes(&(*m));
        let mut at: usize = 0;
        while (at < data.len()) {
            let mut line_end: usize = std_bytes_find_byte(&(data), at, data.len(), NL);
            let mut full_end: usize = if (line_end < data.len()) {
                (line_end + 1)
            } else {
                line_end
            };
            let mut has_nl: bool = (full_end > line_end);
            let mut te: usize = crlf_text_end(data, at, line_end, flags.crlf);
            let mut line: &[u8] = (&(data)[at..te]);
            if (line.len() >= min_line) {
                if flags.spans {
                    let mut line_hit: bool = false;
                    let mut subs: Vec<Submatch> = (pcre_spans_line_scratch(
                        &(*m),
                        line,
                        0,
                        has_nl,
                        &mut (sc),
                        &mut (line_hit),
                    ))?;
                    if ((subs).len() > 0) {
                        for k in 0..(subs).len() {
                            let mut sm: Submatch = (subs)[k];
                            let _ = MatchSink::on_span(
                                &mut (*sink),
                                data,
                                (at + sm.start),
                                (at + sm.end),
                                true,
                                limit,
                            );
                        }
                        matched_lines += 1;
                        if reached_limit(matched_lines, limit) {
                            return Ok(());
                        };
                    } else if line_hit {
                        let _ = MatchSink::on_span(&mut (*sink), data, at, at, false, limit);
                        matched_lines += 1;
                        if reached_limit(matched_lines, limit) {
                            return Ok(());
                        };
                    };
                } else if let Some(sp) = ((pcre_try_find_line(&(*m), line, 0, &mut (sc)))?) {
                    let mut nxt: usize = MatchSink::on_span(
                        &mut (*sink),
                        data,
                        (at + sp.lo),
                        (at + sp.hi),
                        false,
                        limit,
                    );
                    matched_lines += 1;
                    if (reached_limit(matched_lines, limit) || (nxt >= data.len())) {
                        return Ok(());
                    };
                };
            };
            if (full_end == line_end) && (line_end == data.len()) {
                break;
            };
            at = full_end;
        }
    })
}
