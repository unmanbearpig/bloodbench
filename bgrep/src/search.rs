// Ported from apps/bgrep/search.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/search.blood:10
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Submatch {
    pub start: usize,
    pub end: usize,
}

// apps/bgrep/search.blood:11
#[derive(Clone, Debug, PartialEq)]
pub struct LineMatch {
    pub number: usize,
    pub start: usize,
    pub text_end: usize,
    pub full_end: usize,
    pub matches: Vec<Submatch>,
}

// apps/bgrep/search.blood:12
#[derive(Clone, Debug, PartialEq)]
pub struct Scan {
    pub lines: Vec<LineMatch>,
    pub binary: bool,
}

// apps/bgrep/search.blood:16
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MatchFlags {
    pub fold: bool,
    pub word: bool,
    pub spans: bool,
    pub pike_spans: bool,
    pub crlf: bool,
    pub ascii_fold: bool,
    pub anchor_hit: usize,
}

// apps/bgrep/search.blood:20
#[inline]
pub fn crlf_text_end(
    mut data: &[u8],
    mut start: usize,
    mut line_end: usize,
    mut crlf: bool,
) -> usize {
    if crlf && (line_end > start) && ((data)[(line_end - 1)] == 13u8) {
        (line_end - 1)
    } else {
        line_end
    }
}

// apps/bgrep/search.blood:26
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LineSlice {
    Anchored,
    FullLine,
    Tail,
}

// apps/bgrep/search.blood:29
pub const NL: u8 = 10u8;

// apps/bgrep/search.blood:32
pub const NO_POS: usize = usize::MAX;

// apps/bgrep/search.blood:36
#[inline]
pub fn find_nul(mut data: &[u8]) -> usize {
    find_nul_range(data, 0, data.len())
}

// apps/bgrep/search.blood:42
#[inline]
pub fn is_binary(mut data: &[u8]) -> bool {
    (find_nul(data) < data.len())
}

// apps/bgrep/search.blood:49
#[inline]
pub fn line_begin(mut data: &[u8], mut at: usize) -> usize {
    let mut i: usize = at;
    while (i >= 32) {
        let mut base: usize = (i - 32);
        let mut pm: u32 = ((Lane::<32>::load(data, base)).eqv(Lane::splat(NL))).bitmask();
        if (pm != 0u32) {
            return ((base + 32) - ((pm).leading_zeros() as usize));
        };
        i = base;
    }
    while (i > 0) {
        i = (i - 1);
        if ((data)[i] == NL) {
            return (i + 1);
        };
    }
    0
}

// apps/bgrep/search.blood:63
#[inline]
pub fn is_word(mut c: u8) -> bool {
    (((((c >= b'0') && (c <= b'9')) || ((c >= b'A') && (c <= b'Z')))
        || ((c >= b'a') && (c <= b'z')))
        || (c == b'_'))
}

// apps/bgrep/search.blood:69
#[inline]
pub fn word_left_ok(mut data: &[u8], mut start: usize) -> bool {
    if (start == 0) {
        return true;
    };
    let mut b: u8 = (data)[(start - 1)];
    if (b < 128u8) {
        return !(is_word(b));
    };
    let mut dec: DecodedScalar = decode_utf8_before(data, start);
    ((dec.width > 0) && !(rx_is_word_scalar(dec.scalar)))
}

// apps/bgrep/search.blood:79
#[inline]
pub fn word_right_ok(mut data: &[u8], mut end: usize) -> bool {
    if (end >= data.len()) {
        return true;
    };
    let mut b: u8 = (data)[end];
    if (b < 128u8) {
        return !(is_word(b));
    };
    let mut dec: DecodedScalar = decode_utf8_at(data, end);
    ((dec.width > 0) && !(rx_is_word_scalar(dec.scalar)))
}

// apps/bgrep/search.blood:90
#[inline]
pub fn word_ok(mut data: &[u8], mut start: usize, mut end: usize) -> bool {
    (word_left_ok(data, start) && word_right_ok(data, end))
}

// apps/bgrep/search.blood:95
#[inline]
pub fn reached_limit(mut count: usize, mut limit: Option<usize>) -> bool {
    match limit {
        None => false,
        Some(n) => (count >= n),
    }
}

// apps/bgrep/search.blood:100
#[inline]
pub fn budget_spent(mut limit: Option<usize>) -> bool {
    match limit {
        None => false,
        Some(n) => (n == 0),
    }
}

// apps/bgrep/search.blood:104
pub fn any_has_nl(mut needles: &Vec<Vec<u8>>) -> bool {
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (std_bytes_find_byte(&(h), 0, h.len(), NL) < h.len()) {
            return true;
        };
    }
    false
}

// apps/bgrep/search.blood:112
pub fn submatch_total(mut scan: &Scan) -> usize {
    let mut n: usize = 0;
    for i in 0..((*scan).lines).len() {
        n = (n + ((((*scan).lines)[i]).matches).len());
    }
    n
}

// apps/bgrep/search.blood:122
#[inline]
pub fn suppress_zero_span_floor(mut opts: &Options) -> bool {
    ((*opts).json || ((*opts).stats && !(matches!((*opts).mode, Mode::CountMatches))))
}

// apps/bgrep/search.blood:128
pub fn submatch_total_for(mut scan: &Scan, mut suppress_floor: bool) -> usize {
    if suppress_floor {
        return submatch_total(&(*scan));
    };
    let mut n: usize = 0;
    for i in 0..((*scan).lines).len() {
        let mut m: usize = ((((*scan).lines)[i]).matches).len();
        n = (n + (if (m == 0) { 1 } else { m }));
    }
    n
}

// apps/bgrep/search.blood:138
pub fn is_regex_meta(mut c: u8) -> bool {
    ((((((((((((((c == 94u8) || (c == 36u8)) || (c == b'.')) || (c == 42u8))
        || (c == b'+'))
        || (c == 63u8))
        || (c == 40u8))
        || (c == 41u8))
        || (c == b'['))
        || (c == b']'))
        || (c == b'{'))
        || (c == b'}'))
        || (c == 124u8))
        || (c == b'\\'))
}

// apps/bgrep/search.blood:144
pub fn needs_regex(mut query: &str) -> bool {
    for i in 0..(*query).len() {
        if is_regex_meta((query).as_bytes()[i]) {
            return true;
        };
    }
    false
}

// apps/bgrep/search.blood:150
pub fn strip_outer_parens_range(mut query: &str) -> (usize, usize) {
    let mut lo: usize = 0;
    let mut hi: usize = (*query).len();
    {
        loop {
            if ((((hi - lo) < 2) || ((query).as_bytes()[lo] != b'('))
                || ((query).as_bytes()[(hi - 1)] != b')'))
            {
                return (lo, hi);
            };
            let mut inner_start: usize = if ((query).as_bytes()[(lo + 1)] == b'?') {
                if ((hi - lo) >= 4) && ((query).as_bytes()[(lo + 2)] == b':') {
                    (lo + 3)
                } else {
                    return (lo, hi);
                }
            } else {
                (lo + 1)
            };
            let mut depth: usize = 1;
            let mut in_class: bool = false;
            let mut class_start: usize = 0;
            let mut balanced_outer: bool = false;
            let mut i: usize = inner_start;
            while (i < hi) {
                let mut c: u8 = (query).as_bytes()[i];
                if (c == b'\\') {
                    i += if ((i + 1) < hi) { 2 } else { 1 };
                    continue;
                };
                if in_class {
                    if (c == b'[') && ((i + 1) < hi) && ((query).as_bytes()[(i + 1)] == b':') {
                        i += 2;
                        while ((i + 1) < hi)
                            && !(((query).as_bytes()[i] == b':')
                                && ((query).as_bytes()[(i + 1)] == b']'))
                        {
                            i += 1;
                        }
                        i += if ((i + 1) < hi) { 2 } else { 1 };
                        continue;
                    };
                    if (c == b']') && (i > class_start) {
                        in_class = false;
                    };
                    i += 1;
                    continue;
                };
                if (c == b'[') {
                    in_class = true;
                    class_start = if ((i + 1) < hi) && ((query).as_bytes()[(i + 1)] == b'^') {
                        (i + 2)
                    } else {
                        (i + 1)
                    };
                    i += 1;
                    continue;
                };
                if (c == b'(') {
                    depth += 1;
                } else if (c == b')') {
                    depth -= 1;
                    if (depth == 0) {
                        balanced_outer = ((i + 1) == hi);
                        break;
                    };
                };
                i += 1;
            }
            if !(balanced_outer) {
                return (lo, hi);
            };
            lo = inner_start;
            hi = (hi - 1);
        }
    }
}

// apps/bgrep/search.blood:206
pub fn strip_outer_parens(mut query: &str) -> String {
    let (lo, hi) = strip_outer_parens_range(query);
    (&(query)[lo..hi]).to_owned()
}

// apps/bgrep/search.blood:213
pub fn alternatives_literal(mut query: &str) -> bool {
    let mut q: String = strip_outer_parens(query);
    let mut seg: usize = 0;
    for i in 0..q.len() {
        let mut c: u8 = (q).as_bytes()[i];
        if (c == 124u8) {
            if (seg == 0) {
                return false;
            };
            seg = 0;
        } else if is_regex_meta(c) {
            return false;
        } else {
            seg = (seg + 1);
        };
    }
    (seg > 0)
}

// apps/bgrep/search.blood:228
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LitAnchorKind {
    Start,
    End,
    Whole,
}

// apps/bgrep/search.blood:230
#[derive(Clone, Debug, PartialEq)]
pub struct LitAnchor {
    pub kind: LitAnchorKind,
    pub lit: Vec<u8>,
    pub aug: Vec<u8>,
    pub probe: LitScanProbe,
    pub fold: bool,
    pub has_sk: bool,
}

// apps/bgrep/search.blood:239
pub fn try_build_lit_anchor(mut raw_q: &str, mut fold: bool) -> Option<LitAnchor> {
    let (rlo, rhi) = strip_outer_parens_range(raw_q);
    let mut lo: usize = rlo;
    let mut hi: usize = rhi;
    if ((hi - lo) > 4) && (&(raw_q)[lo..hi]).starts_with("(?m)") {
        let (mlo, mhi) = strip_outer_parens_range(&(&(raw_q)[(lo + 4)..hi]));
        let mut base_m: usize = (lo + 4);
        lo = (base_m + mlo);
        hi = (base_m + mhi);
    };
    let mut has_start: bool = false;
    if ((hi - lo) >= 2) && ((raw_q).as_bytes()[lo] == b'^') {
        has_start = true;
        lo += 1;
    } else if ((hi - lo) >= 3)
        && ((raw_q).as_bytes()[lo] == b'\\')
        && ((raw_q).as_bytes()[(lo + 1)] == b'A')
    {
        has_start = true;
        lo += 2;
    };
    let mut has_end: bool = false;
    if ((hi - lo) >= 2) && ((raw_q).as_bytes()[(hi - 1)] == b'$') {
        has_end = true;
        hi -= 1;
    } else if ((hi - lo) >= 3)
        && ((raw_q).as_bytes()[(hi - 2)] == b'\\')
        && ((raw_q).as_bytes()[(hi - 1)] == b'z')
    {
        has_end = true;
        hi -= 2;
    };
    let mut q: String = (raw_q)[lo..hi].to_owned();
    if (((!(has_start) && !(has_end)) || (q.len() == 0)) || needs_regex(&(q))) {
        return None;
    };
    let mut lit: Vec<u8> = (q).as_bytes().to_vec();
    let mut lv: &[u8] = (lit).as_slice();
    if (std_bytes_find_byte(&(lv), 0, lv.len(), NL) < lv.len()) {
        return None;
    };
    if fold && !(std_bytes_is_ascii(lv)) {
        return None;
    };
    let mut kind: LitAnchorKind = if has_start && has_end {
        LitAnchorKind::Whole
    } else if has_end {
        LitAnchorKind::End
    } else {
        LitAnchorKind::Start
    };
    let mut aug: Vec<u8> = Vec::<u8>::with_capacity((lv.len() + 1));
    if let LitAnchorKind::Start = (kind) {
        (aug).push(NL);
        for i in 0..lv.len() {
            (aug).push((lv)[i]);
        }
    } else {
        for i in 0..lv.len() {
            (aug).push((lv)[i]);
        }
        (aug).push(NL);
    };
    let mut probe: LitScanProbe = make_lit_probe(&((aug).as_slice()), fold);
    let (ws, wk) = needle_sk_flags(lv);
    Some(LitAnchor {
        kind: kind,
        lit: lit.clone(),
        aug: aug.clone(),
        probe: probe,
        fold: fold,
        has_sk: (ws || wk),
    })
}

// apps/bgrep/search.blood:286
#[inline]
pub fn drive_lit_anchor<S: MatchSink>(
    mut data: &[u8],
    mut la: &LitAnchor,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if (budget_spent(limit) || (data.len() == 0)) {
        return ();
    };
    let mut lit: &[u8] = ((*la).lit).as_slice();
    let mut aug: &[u8] = ((*la).aug).as_slice();
    let mut n: usize = lit.len();
    if (data.len() < n) {
        return ();
    };
    match (*la).kind {
        LitAnchorKind::Start => {
            let mut from: usize = 0;
            if alt_holds(data, 0, lit, (*la).fold) && (!(flags.word) || word_right_ok(data, n)) {
                from = MatchSink::on_span(&mut (*sink), data, 0, n, flags.spans, limit);
                if (from >= data.len()) {
                    return ();
                };
                if flags.spans {
                    let mut le: usize = std_bytes_find_byte(&(data), n, data.len(), NL);
                    if (le >= data.len()) {
                        return ();
                    };
                    from = le;
                } else if (from > 0) && ((data)[(from - 1)] == NL) {
                    from = (from - 1);
                };
            };
            while ((from + aug.len()) <= data.len()) {
                let mut p: usize =
                    find_lit_probe(data, from, data.len(), aug, (*la).fold, (*la).probe);
                if (p >= data.len()) {
                    break;
                };
                let mut st: usize = (p + 1);
                let mut en: usize = (st + n);
                if flags.word && !(word_right_ok(data, en)) {
                    from = en;
                    continue;
                };
                let mut nxt: usize =
                    MatchSink::on_span(&mut (*sink), data, st, en, flags.spans, limit);
                if (nxt >= data.len()) {
                    break;
                };
                if flags.spans {
                    let mut le: usize = std_bytes_find_byte(&(data), en, data.len(), NL);
                    if (le >= data.len()) {
                        break;
                    };
                    from = le;
                } else {
                    from = if (nxt > 0) && ((data)[(nxt - 1)] == NL) {
                        (nxt - 1)
                    } else {
                        nxt
                    };
                };
            }
        }
        LitAnchorKind::End | LitAnchorKind::Whole => {
            let mut whole: bool = matches!((*la).kind, LitAnchorKind::Whole);
            let mut from: usize = 0;
            while ((from + aug.len()) <= data.len()) {
                let mut p: usize =
                    find_lit_probe(data, from, data.len(), aug, (*la).fold, (*la).probe);
                if (p >= data.len()) {
                    break;
                };
                let mut en: usize = (p + n);
                let mut left_ok: bool = if whole {
                    ((p == 0) || ((data)[(p - 1)] == NL))
                } else {
                    (!(flags.word) || word_left_ok(data, p))
                };
                if !(left_ok) {
                    from = (en + 1);
                    continue;
                };
                let mut nxt: usize =
                    MatchSink::on_span(&mut (*sink), data, p, en, flags.spans, limit);
                if (nxt >= data.len()) {
                    return ();
                };
                from = if (nxt > en) { nxt } else { (en + 1) };
            }
            if ((data)[(data.len() - 1)] != NL) {
                let mut eof_p: usize = (data.len() - n);
                if (eof_p >= from) && alt_holds(data, eof_p, lit, (*la).fold) {
                    let mut left_ok: bool = if whole {
                        ((eof_p == 0) || ((data)[(eof_p - 1)] == NL))
                    } else {
                        (!(flags.word) || word_left_ok(data, eof_p))
                    };
                    if left_ok {
                        let _ = MatchSink::on_span(
                            &mut (*sink),
                            data,
                            eof_p,
                            data.len(),
                            flags.spans,
                            limit,
                        );
                    };
                };
            };
        }
    };
}

// apps/bgrep/search.blood:364
pub fn count_lines(mut data: &[u8]) -> usize {
    if ((data).len() == 0usize) {
        return 0usize;
    };
    let mut nl: usize = count_byte_avx2(data, NL);
    if ((data)[((data).len() - 1usize)] == NL) {
        nl
    } else {
        (nl + 1usize)
    }
}

// apps/bgrep/search.blood:370
pub fn clamp_limit(mut n: usize, mut limit: Option<usize>) -> usize {
    match limit {
        None => n,
        Some(lim) => {
            if (n < lim) {
                n
            } else {
                lim
            }
        }
    }
}

// apps/bgrep/search.blood:379
pub fn drive_engine<S: MatchSink>(
    mut data: &[u8],
    mut e: &Engine,
    mut flags: MatchFlags,
    mut inner: Option<usize>,
    mut sink: &mut S,
) -> Result<bool, Errno> {
    Ok({
        match *e {
            Engine::Regex {
                matcher: ref matcher,
                ascii_matcher: ref ascii_matcher,
                anchor: ref anchor,
                lit_anchor: ref lit_anchor,
                hints: ref hints,
                hint_plan: ref hint_plan,
                req_lits: _,
                req_fold: _,
                hint_fold: hint_fold,
                slice: slice,
                fold: fold,
                has_lazy: _,
                whole_buf_ok: whole_buf_ok,
                non_ascii_req: non_ascii_req,
                dot_pair: dot_pair,
                class_pair: class_pair,
                anchored_matcher: ref anchored_matcher,
                anchored_skip: anchored_skip,
                suffix_check: suffix_check,
                alt_req_plan: ref alt_req_plan,
                min_one: _,
            } => {
                if non_ascii_req && std_bytes_is_ascii(data) {
                    return Ok(false);
                };
                if let Some(la) = (lit_anchor.clone()) {
                    if (!(flags.crlf) || (matches!(la.kind, LitAnchorKind::Start)))
                        && ((!(la.fold) || !(la.has_sk)) || !(data_has_ascii_fold_twin(data)))
                    {
                        drive_lit_anchor(
                            data,
                            &(la),
                            MatchFlags {
                                fold: fold,
                                ..flags
                            },
                            inner,
                            &mut (*sink),
                        );
                        return Ok(false);
                    };
                };
                if let Some(dp) = (dot_pair) {
                    drive_regex_dot_pair(
                        data,
                        &(matcher),
                        &(ascii_matcher),
                        &(anchor),
                        dp,
                        MatchFlags {
                            fold: hint_fold,
                            ..flags
                        },
                        inner,
                        &mut (*sink),
                    );
                    return Ok(false);
                };
                if let Some(cp) = (class_pair) {
                    drive_regex_class_pair(
                        data,
                        &(matcher),
                        &(ascii_matcher),
                        &(anchor),
                        cp,
                        MatchFlags {
                            fold: hint_fold,
                            ..flags
                        },
                        inner,
                        &mut (*sink),
                    );
                    return Ok(false);
                };
                if !(flags.spans)
                    && !(flags.word)
                    && !(flags.crlf)
                    && !(hint_fold)
                    && (matches!(slice, LineSlice::Tail))
                    && ((hints).len() == 1usize)
                {
                    if let Some(am) = (anchored_matcher.clone()) {
                        drive_regex_prefix_anchored(
                            data,
                            &(matcher),
                            &(ascii_matcher),
                            &(anchor),
                            &(am),
                            &(((hints)[0]).as_slice()),
                            anchored_skip,
                            suffix_check,
                            &(alt_req_plan),
                            MatchFlags {
                                fold: hint_fold,
                                ..flags
                            },
                            inner,
                            &mut (*sink),
                        );
                        return Ok(false);
                    };
                };
                drive_regex_block(
                    data,
                    &(matcher),
                    &(ascii_matcher),
                    &(anchor),
                    &(hints),
                    &(hint_plan),
                    &(alt_req_plan),
                    slice,
                    MatchFlags {
                        fold: hint_fold,
                        ..flags
                    },
                    inner,
                    whole_buf_ok,
                    &mut (*sink),
                );
                false
            }
            Engine::Pcre {
                matcher: ref matcher,
                fold: fold,
            } => {
                (drive_pcre_block(
                    data,
                    &(matcher),
                    MatchFlags {
                        fold: fold,
                        ..flags
                    },
                    inner,
                    &mut (*sink),
                ))?;
                false
            }
            Engine::Literal {
                needle: ref needle,
                fold: fold,
                fold_needle: ref fold_needle,
                probe: probe,
                has_nl: has_nl,
            } => {
                let mut nflags: MatchFlags = MatchFlags {
                    fold: fold,
                    ..flags
                };
                match probe {
                    Some(cached_probe) => drive_literal_cached_with(
                        data,
                        &((needle).as_slice()),
                        &(fold_needle),
                        Some(cached_probe),
                        has_nl,
                        nflags,
                        inner,
                        &mut (*sink),
                    ),
                    None => drive_literal_with(
                        data,
                        &((needle).as_slice()),
                        &(fold_needle),
                        nflags,
                        inner,
                        &mut (*sink),
                    ),
                };
                false
            }
            Engine::Literals {
                plan: ref plan,
                fold_needles: ref fold_needles,
                has_empty: has_empty,
                probe: probe,
                has_nl: has_nl,
                sk_teddy: ref sk_teddy,
            } => {
                let mut lflags: MatchFlags = MatchFlags {
                    fold: plan.fold,
                    ..flags
                };
                if has_empty && !(lflags.word) && (!(lflags.spans) || ((plan.needles).len() == 0)) {
                    MatchSink::on_empty(&mut (*sink), data, lflags.spans, lflags.ascii_fold, inner);
                    false
                } else if ((plan.needles).len() == 0) {
                    false
                } else {
                    if ((plan.needles).len() == 1) {
                        let mut one: &[u8] = ((plan.needles)[0]).as_slice();
                        if lflags.fold
                            && !(lflags.ascii_fold)
                            && ((fold_needles).len() == 1)
                            && !(std_bytes_is_ascii(one))
                        {
                            drive_literal_uni_fold(
                                data,
                                &((fold_needles)[0]),
                                lflags,
                                inner,
                                &mut (*sink),
                            );
                        } else {
                            drive_literal_cached_with(
                                data,
                                one,
                                &(None),
                                probe,
                                has_nl,
                                lflags,
                                inner,
                                &mut (*sink),
                            );
                        };
                    } else if plan.fold
                        && !(lflags.ascii_fold)
                        && any_needs_uni_fold(&(plan.needles))
                    {
                        let mut ascii_fast: bool = ((all_needles_ascii(&(plan.needles))
                            && ((matches!(sk_teddy, None)) || ((plan.needles).len() > 4usize)))
                            && !(data_has_ascii_fold_twin(data)));
                        if ascii_fast {
                            drive_alternation_plan(data, &(plan), lflags, inner, &mut (*sink));
                        } else if let Some(td) = (sk_teddy.clone()) {
                            drive_sk_teddy(
                                data,
                                &(td),
                                &(fold_needles),
                                lflags,
                                inner,
                                &mut (*sink),
                            );
                        } else {
                            drive_literals_uni_fold(
                                data,
                                &(plan.needles),
                                &(fold_needles),
                                lflags,
                                inner,
                                &mut (*sink),
                            );
                        };
                    } else {
                        drive_alternation_plan(data, &(plan), lflags, inner, &mut (*sink));
                    };
                    (has_empty && !(lflags.word))
                }
            }
        }
    })
}

// apps/bgrep/search.blood:453
#[inline]
pub fn try_count_exact_literal(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
) -> Option<usize> {
    if (((*opts).word || !(matches!(limit, None))) || ((data).len() < 64usize)) {
        return None;
    };
    let Engine::Literal {
        needle: needle,
        fold: fold,
        probe: probe,
        has_nl: has_nl,
        ..
    } = ((*e).clone())
    else {
        return None;
    };
    if ((needle).len() == 0usize) {
        return None;
    };
    let mut nv: &[u8] = (needle).as_slice();
    let mut matched: usize = if fold {
        if !(std_bytes_is_ascii(nv)) {
            return None;
        };
        if !(query_no_unicode(&(*opts))) && needs_uni_fold(nv) {
            let (want_s, want_k) = needle_sk_flags(nv);
            if (next_ascii_fold_twin_for(data, 1usize, (data).len(), want_s, want_k) < (data).len())
            {
                return None;
            };
        };
        let mut pr: LitScanProbe = match probe {
            Some(p) => {
                if has_nl {
                    return None;
                } else {
                    p
                }
            }
            None => {
                if (std_bytes_find_byte(&(nv), 0usize, (nv).len(), NL) < (nv).len()) {
                    return None;
                } else {
                    make_lit_probe(nv, true)
                }
            }
        };
        count_lit_fold_lines_simd(data, nv, pr)
    } else {
        let mut pr: LitScanProbe = match probe {
            Some(p) => {
                if has_nl {
                    return None;
                } else {
                    p
                }
            }
            None => {
                if (std_bytes_find_byte(&(nv), 0usize, (nv).len(), NL) < (nv).len()) {
                    return None;
                } else {
                    make_lit_probe(nv, false)
                }
            }
        };
        count_literal_lines_simd(data, nv, pr)
    };
    if (*opts).invert {
        let mut total: usize = count_lines(data);
        Some(if (total > matched) {
            (total - matched)
        } else {
            0usize
        })
    } else {
        Some(matched)
    }
}

// apps/bgrep/search.blood:490
pub fn count_block(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
) -> Result<usize, Errno> {
    Ok({
        if (budget_spent(limit) || (data.len() == 0)) {
            return Ok(0);
        };
        if let Some(n) = (try_count_exact_literal(data, &(*opts), &(*e), limit)) {
            return Ok(n);
        };
        if (*opts).invert {
            if let Some(pair) = (single_byte_invert_pair(&(*e), (*opts).word)) {
                return Ok(clamp_limit(
                    count_invert_byte_avx2(data, pair.0, pair.1),
                    limit,
                ));
            };
        };
        let mut inner: Option<usize> = if (*opts).invert { None } else { limit };
        let mut flags: MatchFlags = MatchFlags {
            fold: (*opts).ignore_case,
            word: (*opts).word,
            spans: false,
            crlf: (*opts).crlf,
            ascii_fold: query_no_unicode(&(*opts)),
            pike_spans: false,
            anchor_hit: usize::MAX,
        };
        let mut sink: CountSink = CountSink { count: 0 };
        let _ = (drive_engine(data, &(*e), flags, inner, &mut (sink)))?;
        if (*opts).invert {
            let mut total: usize = count_lines(data);
            let mut non: usize = if (total > sink.count) {
                (total - sink.count)
            } else {
                0
            };
            clamp_limit(non, limit)
        } else {
            sink.count
        }
    })
}

// apps/bgrep/search.blood:511
pub fn opts_needs_pike_spans(mut opts: &Options, mut e: &Engine) -> bool {
    match *e {
        Engine::Regex {
            has_lazy: has_lazy, ..
        } => {
            if has_lazy {
                return true;
            };
            if ((matches!((*opts).replace, Some(_))) || (((*opts).patterns).len() > 1)) {
                return true;
            };
            if (*opts).fixed {
                return false;
            };
            let mut q: String = if (((*opts).patterns).len() == 1) {
                ((*opts).patterns)[0].clone()
            } else {
                (*opts).query.to_owned()
            };
            pattern_needs_pike_spans_fold(&(q), (*opts).ignore_case)
        }
        _ => false,
    }
}

// apps/bgrep/search.blood:524
pub fn scan_block_impl(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
    mut line_cap: usize,
    mut do_invert: bool,
) -> Result<Scan, Errno> {
    Ok({
        let mut inner: Option<usize> = if do_invert { None } else { limit };
        let mut pike_spans: bool = (spans && opts_needs_pike_spans(&(*opts), &(*e)));
        let mut flags: MatchFlags = MatchFlags {
            fold: (*opts).ignore_case,
            word: (*opts).word,
            spans: spans,
            pike_spans: pike_spans,
            crlf: (*opts).crlf,
            ascii_fold: query_no_unicode(&(*opts)),
            anchor_hit: usize::MAX,
        };
        let mut sink: CollectSink = CollectSink_new();
        sink.line_cap = line_cap;
        sink.crlf = (*opts).crlf;
        let mut merge: bool = (drive_engine(data, &(*e), flags, inner, &mut (sink)))?;
        let mut raw: Scan = Scan {
            lines: sink.lines.clone(),
            binary: false,
        };
        let mut base: Scan = if merge {
            merge_empty_lines(data, &(raw), inner, (*opts).crlf)
        } else {
            raw.clone()
        };
        if do_invert {
            invert(data, &(base), limit)
        } else {
            base.clone()
        }
    })
}

// apps/bgrep/search.blood:538
pub fn scan_block(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({ (scan_block_impl(data, &(*opts), &(*e), limit, spans, 0, (*opts).invert))? })
}

// apps/bgrep/search.blood:544
pub fn scan_block_positive(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({ (scan_block_impl(data, &(*opts), &(*e), limit, spans, 0, false))? })
}

// apps/bgrep/search.blood:551
#[inline]
pub fn scan_part(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({
        if (*opts).null_data {
            return Ok((scan_records(data, &(*opts), &(*e), limit, spans))?);
        };
        (scan_block(data, &(*opts), &(*e), limit, spans))?
    })
}

// apps/bgrep/search.blood:558
#[inline]
pub fn scan_part_positive(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({
        if (*opts).null_data {
            return Ok((scan_records_positive(data, &(*opts), &(*e), limit, spans))?);
        };
        (scan_block_positive(data, &(*opts), &(*e), limit, spans))?
    })
}

// apps/bgrep/search.blood:565
#[inline]
pub fn count_part(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
) -> Result<usize, Errno> {
    Ok({
        if (*opts).null_data {
            let mut found: Scan = (scan_records(data, &(*opts), &(*e), limit, false))?;
            return Ok((found.lines).len());
        };
        (count_block(data, &(*opts), &(*e), limit))?
    })
}

// apps/bgrep/search.blood:577
pub fn merge_empty_line_spans(
    mut line: &[u8],
    mut has_nl: bool,
    mut subs: &[Submatch],
) -> Vec<Submatch> {
    let mut out: Vec<Submatch> = Vec::<Submatch>::with_capacity((line.len() + 1));
    let mut pos: usize = 0;
    let mut si: usize = 0;
    let mut has_last_ne: bool = false;
    let mut last_ne_end: usize = 0;
    {
        loop {
            while (si < subs.len()) && (((subs)[si]).start < pos) {
                si += 1;
            }
            if (si < subs.len()) && (((subs)[si]).start == pos) {
                let mut sm: Submatch = (subs)[si];
                (out).push(sm);
                pos = sm.end;
                has_last_ne = true;
                last_ne_end = pos;
                si += 1;
                continue;
            };
            if (pos == line.len()) && !(has_nl) {
                break;
            };
            if (!(has_last_ne) || (pos != last_ne_end)) {
                (out).push(Submatch {
                    start: pos,
                    end: pos,
                });
            };
            if (pos >= line.len()) {
                break;
            };
            pos += 1;
        }
    };
    out.clone()
}

// apps/bgrep/search.blood:606
pub fn merge_empty_lines(
    mut data: &[u8],
    mut non_empty: &Scan,
    mut limit: Option<usize>,
    mut crlf: bool,
) -> Scan {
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
        let mut has_nl: bool = (full_end > end);
        let mut te: usize = crlf_text_end(data, at, end, crlf);
        let mut line: &[u8] = (&(data)[at..te]);
        if (k < ((*non_empty).lines).len()) && ((((*non_empty).lines)[k]).number == number) {
            let mut subs: Vec<Submatch> = merge_empty_line_spans(
                line,
                has_nl,
                &(((((*non_empty).lines)[k]).matches).as_slice()),
            );
            (out).push(LineMatch {
                number: number,
                start: at,
                text_end: te,
                full_end: full_end,
                matches: subs.clone(),
            });
            k = (k + 1);
        } else {
            (out).push(LineMatch {
                number: number,
                start: at,
                text_end: te,
                full_end: full_end,
                matches: empty_line_spans(line, has_nl),
            });
        };
        if (reached_limit((out).len(), limit) || ((full_end == end) && (end == data.len()))) {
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

// apps/bgrep/search.blood:631
pub fn empty_record_matches(mut opts: &Options, mut e: &Engine) -> Result<bool, Errno> {
    Ok({
        match *e {
            Engine::Literal {
                needle: ref needle, ..
            } => (((needle).len() == 0) && !((*opts).word)),
            Engine::Literals {
                has_empty: has_empty,
                ..
            } => (has_empty && !((*opts).word)),
            Engine::Regex {
                matcher: ref matcher,
                ..
            } => rx_is_match_bytes(&(matcher), &([])),
            Engine::Pcre {
                matcher: ref matcher,
                ..
            } => {
                let mut sc: rx_PcreScratch = rx_PcreMatcher_scratch(&(matcher));
                matches!(
                    (pcre_try_find_multi(&(matcher), &([]), 0, &mut (sc)))?,
                    Some(_)
                )
            }
        }
    })
}

// apps/bgrep/search.blood:644
pub fn scan_whole(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({
        if !((*opts).text) && is_binary(data) {
            Scan {
                lines: Vec::<LineMatch>::new(),
                binary: true,
            }
        } else {
            (scan_block(data, &(*opts), &(*e), limit, spans))?
        }
    })
}
