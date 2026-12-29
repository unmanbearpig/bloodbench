// Ported from apps/bgrep/search/multiline.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/search/multiline.blood:9
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MSpan {
    pub start: usize,
    pub end: usize,
    pub block_end: usize,
    pub opens_next: bool,
}

// apps/bgrep/search/multiline.blood:17
#[derive(Clone, Debug, PartialEq)]
pub struct MultiBlock {
    pub start: usize,
    pub full_end: usize,
    pub first_line: usize,
    pub line_count: usize,
    pub subs: Vec<Submatch>,
}

// apps/bgrep/search/multiline.blood:26
#[derive(Clone, Debug, PartialEq)]
pub struct MultiScan {
    pub blocks: Vec<MultiBlock>,
    pub c_steps: usize,
    pub total_lines: usize,
    pub total_matches: usize,
    pub budget_hit: bool,
}

// apps/bgrep/search/multiline.blood:36
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MultiSummary {
    pub blocks: usize,
    pub hits: usize,
    pub total_lines: usize,
    pub total_matches: usize,
    pub last_full_end: usize,
    pub budget_hit: bool,
}

// apps/bgrep/search/multiline.blood:46
#[inline]
pub fn multi_summary_push(
    mut sum: &mut MultiSummary,
    mut data: &[u8],
    mut sp_lo: usize,
    mut sp_hi: usize,
    mut le: usize,
    mut limit: Option<usize>,
    mut need_lines: bool,
) -> bool {
    let mut eof_empty: bool = ((sp_lo == sp_hi) && (sp_lo == data.len()));
    if reached_limit((*sum).hits, limit) {
        (*sum).budget_hit = true;
        return true;
    };
    let mut extends: bool = (((*sum).blocks > 0) && (sp_lo < (*sum).last_full_end));
    let mut ls: usize = if extends { 0 } else { line_begin(data, sp_lo) };
    if (extends || (((*sum).blocks > 0) && (ls < (*sum).last_full_end))) {
        if (le > (*sum).last_full_end) {
            if need_lines {
                (*sum).total_lines += count_lines(&(&(data)[(*sum).last_full_end..le]));
            };
            (*sum).last_full_end = le;
        };
        if (!(eof_empty) || ((*sum).total_matches == 0)) {
            (*sum).total_matches += 1;
            (*sum).hits += 1;
        };
        false
    } else {
        if need_lines {
            (*sum).total_lines += count_lines(&(&(data)[ls..le]));
        };
        (*sum).blocks += 1;
        (*sum).last_full_end = le;
        if (!(eof_empty) || ((*sum).total_matches == 0)) {
            (*sum).total_matches += 1;
            (*sum).hits += 1;
        };
        false
    }
}

// apps/bgrep/search/multiline.blood:81
#[inline]
pub fn is_plain_multiline_human(mut opts: &Options, mut fmt: Format, mut shape: Shape) -> bool {
    ((((((((((((((((((!((*opts).invert) && !((*opts).json)) && !((*opts).vimgrep))
        && !((*opts).stats))
        && !((*opts).passthru))
        && !(fmt.crlf))
        && !(fmt.trim))
        && !(fmt.color))
        && !((*opts).only_matching))
        && !(use_heading(&(*opts))))
        && !(fmt.show_path))
        && !(fmt.show_line))
        && !((*opts).null_sep))
        && !((*opts).column))
        && !((*opts).byte_offset))
        && (matches!((*opts).replace, None)))
        && (matches!(fmt.max_columns, None)))
        && (matches!(shape, Shape::Plain)))
        && (matches!((*opts).mode, Mode::Lines)))
}

// apps/bgrep/search/multiline.blood:104
#[inline]
pub fn flush_plain_multi_block(
    mut sink: &mut Bytes,
    mut data: &[u8],
    mut lo: usize,
    mut hi: usize,
) -> () {
    if (hi > lo) {
        (*sink).extend_from_slice(&(&(data)[lo..hi]));
        if ((data)[(hi - 1)] != NL) {
            (*sink).push(NL);
        };
    } else {
        (*sink).push(NL);
    };
}

// apps/bgrep/search/multiline.blood:114
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PlainMultiState {
    pub blocks: usize,
    pub hits: usize,
    pub matches: usize,
    pub blk_lo: usize,
    pub blk_hi: usize,
    pub last_full_end: usize,
    pub has_open: bool,
    pub budget_hit: bool,
}

// apps/bgrep/search/multiline.blood:126
#[inline]
pub fn plain_multi_step(
    mut st: &mut PlainMultiState,
    mut sink: &mut Bytes,
    mut data: &[u8],
    mut sp_lo: usize,
    mut le: usize,
    mut limit: Option<usize>,
) -> bool {
    if reached_limit((*st).hits, limit) {
        if (*st).has_open {
            flush_plain_multi_block(&mut (*sink), data, (*st).blk_lo, (*st).blk_hi);
            (*st).last_full_end = (*st).blk_hi;
            (*st).has_open = false;
        };
        (*st).budget_hit = true;
        return true;
    };
    let mut extends: bool = ((*st).has_open && (sp_lo < (*st).blk_hi));
    let mut ls: usize = if extends { 0 } else { line_begin(data, sp_lo) };
    if (extends || ((*st).has_open && (ls < (*st).blk_hi))) {
        if (le > (*st).blk_hi) {
            (*st).blk_hi = le;
        };
        (*st).matches += 1;
        (*st).hits += 1;
        false
    } else {
        if (*st).has_open {
            flush_plain_multi_block(&mut (*sink), data, (*st).blk_lo, (*st).blk_hi);
            (*st).last_full_end = (*st).blk_hi;
            (*st).has_open = false;
        };
        (*st).has_open = true;
        (*st).blk_lo = ls;
        (*st).blk_hi = le;
        (*st).blocks += 1;
        (*st).matches += 1;
        (*st).hits += 1;
        false
    }
}

// apps/bgrep/search/multiline.blood:166
#[inline]
pub fn open_plain_multi_line(
    mut st: &mut PlainMultiState,
    mut data: &[u8],
    mut at: usize,
    mut limit: Option<usize>,
) -> bool {
    if (((!((*st).has_open) || (at == 0)) || (at >= data.len())) || ((data)[(at - 1)] != NL)) {
        return false;
    };
    if reached_limit((*st).hits, limit) {
        (*st).budget_hit = true;
        return true;
    };
    let mut ne: usize = multiline_enclosing_end(data, at, at);
    if (ne > (*st).blk_hi) {
        (*st).blk_hi = ne;
    };
    (*st).hits += 1;
    false
}

// apps/bgrep/search/multiline.blood:181
#[inline]
pub fn open_summary_multi_line(
    mut sum: &mut MultiSummary,
    mut data: &[u8],
    mut at: usize,
    mut limit: Option<usize>,
    mut need_lines: bool,
) -> bool {
    if (((((*sum).blocks == 0) || (at == 0)) || (at >= data.len())) || ((data)[(at - 1)] != NL)) {
        return false;
    };
    if reached_limit((*sum).hits, limit) {
        (*sum).budget_hit = true;
        return true;
    };
    let mut ne: usize = multiline_enclosing_end(data, at, at);
    if (ne > (*sum).last_full_end) {
        if need_lines {
            (*sum).total_lines += count_lines(&(&(data)[(*sum).last_full_end..ne]));
        };
        (*sum).last_full_end = ne;
    };
    (*sum).hits += 1;
    false
}

// apps/bgrep/search/multiline.blood:199
#[inline]
pub fn pcre_try_find_multi(
    mut m: &rx_PcreMatcher,
    mut data: &[u8],
    mut pos: usize,
    mut sc: &mut rx_PcreScratch,
) -> Result<Option<rx_Span>, Errno> {
    Ok({
        match (|| -> Result<_, rx_MatchLimitExceeded> {
            Ok({ (rx_PcreMatcher_try_find_at_scratch(&(*m), data, pos, &mut (*sc)))? })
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

// apps/bgrep/search/multiline.blood:207
pub fn scan_multiline_plain_human(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut sink: &mut Bytes,
) -> Result<FileHit, Errno> {
    Ok({
        if ((data.len() == 0) || budget_spent(limit)) {
            return Ok(FileHit {
                matched: false,
                matched_lines: 0,
                matches: 0,
                searched: data.len(),
                bytes_printed: 0,
                elapsed_ns: 0,
            });
        };
        let mut trail_nl: bool = (!((*opts).null_data) && ((data)[(data.len() - 1)] == NL));
        let mut st: PlainMultiState = PlainMultiState {
            blocks: 0,
            hits: 0,
            matches: 0,
            blk_lo: 0,
            blk_hi: 0,
            last_full_end: 0,
            has_open: false,
            budget_hit: false,
        };
        match *e {
            Engine::Pcre {
                matcher: ref matcher,
                ..
            } => {
                let mut sc: rx_PcreScratch = rx_PcreMatcher_scratch(&(matcher));
                let mut pos: usize = 0;
                let mut has_last_ne: bool = false;
                let mut last_ne_end: usize = 0;
                {
                    loop {
                        match (pcre_try_find_multi(&(matcher), data, pos, &mut (sc)))? {
                            None => break,
                            Some(sp) => {
                                let mut hi: usize = if (sp.hi < sp.lo) { sp.lo } else { sp.hi };
                                if (sp.lo == hi) {
                                    if has_last_ne && (sp.lo == last_ne_end) {
                                        if open_plain_multi_line(&mut (st), data, sp.lo, limit) {
                                            break;
                                        };
                                        if (pos >= data.len()) {
                                            break;
                                        };
                                        pos += 1;
                                        continue;
                                    };
                                    if (sp.lo == data.len()) && trail_nl {
                                        break;
                                    };
                                    if plain_multi_step(
                                        &mut (st),
                                        &mut (*sink),
                                        data,
                                        sp.lo,
                                        multiline_enclosing_end(data, sp.lo, hi),
                                        limit,
                                    ) {
                                        break;
                                    };
                                    let mut base: usize = if (hi > pos) { hi } else { pos };
                                    if (base >= data.len()) {
                                        break;
                                    };
                                    pos = (base + 1);
                                } else {
                                    if plain_multi_step(
                                        &mut (st),
                                        &mut (*sink),
                                        data,
                                        sp.lo,
                                        multiline_enclosing_end(data, sp.lo, hi),
                                        limit,
                                    ) {
                                        break;
                                    };
                                    has_last_ne = true;
                                    last_ne_end = hi;
                                    if (hi > pos) {
                                        pos = hi;
                                    } else {
                                        if (pos >= data.len()) {
                                            break;
                                        };
                                        pos += 1;
                                    };
                                };
                            }
                        };
                    }
                };
            }
            _ => {
                let mut raw_spans: Vec<MSpan> = (collect_multiline_spans(data, &(*opts), &(*e)))?;
                let mut sv: &[MSpan] = (raw_spans).as_slice();
                for k in 0..sv.len() {
                    if plain_multi_step(
                        &mut (st),
                        &mut (*sink),
                        data,
                        ((sv)[k]).start,
                        ((sv)[k]).block_end,
                        limit,
                    ) {
                        break;
                    };
                    if ((sv)[k]).opens_next
                        && open_plain_multi_line(&mut (st), data, ((sv)[k]).end, limit)
                    {
                        break;
                    };
                }
            }
        };
        if st.has_open {
            flush_plain_multi_block(&mut (*sink), data, st.blk_lo, st.blk_hi);
            st.last_full_end = st.blk_hi;
        };
        let mut searched: usize = if st.budget_hit && (st.blocks > 0) {
            st.last_full_end
        } else {
            data.len()
        };
        FileHit {
            matched: (st.blocks > 0),
            matched_lines: st.blocks,
            matches: st.matches,
            searched: searched,
            bytes_printed: 0,
            elapsed_ns: 0,
        }
    })
}

// apps/bgrep/search/multiline.blood:270
pub fn multiline_enclosing_end(mut data: &[u8], mut m_start: usize, mut m_end: usize) -> usize {
    if (m_end > m_start) && ((data)[(m_end - 1)] == NL) {
        m_end
    } else {
        let mut nl: usize = std_bytes_find_byte(&(data), m_end, data.len(), NL);
        if (nl < data.len()) {
            (nl + 1)
        } else {
            data.len()
        }
    }
}

// apps/bgrep/search/multiline.blood:282
#[inline]
pub fn regex_span_opens_next_line(
    mut m: &rx_Matcher,
    mut data: &[u8],
    mut sp_lo: usize,
    mut sp_hi: usize,
) -> bool {
    ((((sp_hi > sp_lo) && (sp_hi < data.len())) && ((data)[(sp_hi - 1)] == NL))
        && rx_matches_empty_at(&(*m), data, sp_hi))
}

// apps/bgrep/search/multiline.blood:287
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MultiCfg {
    pub collect: bool,
    pub bool_only: bool,
    pub pure_count: bool,
    pub need_lines: bool,
    pub limit: Option<usize>,
}

// apps/bgrep/search/multiline.blood:295
pub fn multi_emit(
    mut data: &[u8],
    mut cfg: MultiCfg,
    mut lo: usize,
    mut hi: usize,
    mut sum: &mut MultiSummary,
    mut out: &mut Vec<MSpan>,
) -> bool {
    if cfg.collect {
        (*out).push(MSpan {
            start: lo,
            end: hi,
            block_end: multiline_enclosing_end(data, lo, hi),
            opens_next: false,
        });
        return false;
    };
    if cfg.bool_only {
        (*sum) = MultiSummary {
            blocks: 1,
            total_lines: 1,
            total_matches: 1,
            last_full_end: data.len(),
            budget_hit: false,
            hits: 0,
        };
        return true;
    };
    if cfg.pure_count {
        (*sum).total_matches += 1;
        return false;
    };
    multi_summary_push(
        &mut (*sum),
        data,
        lo,
        hi,
        multiline_enclosing_end(data, lo, hi),
        cfg.limit,
        cfg.need_lines,
    )
}

// apps/bgrep/search/multiline.blood:313
pub fn scan_multiline_core(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut cfg: MultiCfg,
    mut sum: &mut MultiSummary,
    mut out: &mut Vec<MSpan>,
) -> Result<(), Errno> {
    Ok({
        if ((data.len() == 0) || budget_spent(cfg.limit)) {
            return Ok(());
        };
        let mut trail_nl: bool = (!((*opts).null_data) && ((data)[(data.len() - 1)] == NL));
        match *e {
            Engine::Pcre {
                matcher: ref matcher,
                ..
            } => {
                if cfg.bool_only {
                    let mut hit_m: bool = match (|| -> Result<_, rx_MatchLimitExceeded> {
                        Ok({
                            (rx_PcreMatcher_try_has_multiline_match(&(matcher), data, trail_nl))?
                        })
                    })() {
                        Ok(value) => value,
                        Err(rx_MatchLimitExceeded {}) => {
                            return Err(Errno {
                                code: ERR_PCRE_MATCH_LIMIT,
                            });
                        }
                    };
                    if hit_m {
                        (*sum) = MultiSummary {
                            blocks: 1,
                            total_lines: 1,
                            total_matches: 1,
                            last_full_end: data.len(),
                            budget_hit: false,
                            hits: 0,
                        };
                    };
                    return Ok(());
                };
                if cfg.pure_count {
                    let mut mcnt: usize = match (|| -> Result<_, rx_MatchLimitExceeded> {
                        Ok({ (rx_PcreMatcher_try_count_all(&(matcher), data, true))? })
                    })() {
                        Ok(value) => value,
                        Err(rx_MatchLimitExceeded {}) => {
                            return Err(Errno {
                                code: ERR_PCRE_MATCH_LIMIT,
                            });
                        }
                    };
                    if (mcnt == 0) && !(trail_nl) {
                        let mut hit_eof: bool = match (|| -> Result<_, rx_MatchLimitExceeded> {
                            Ok({
                                (rx_PcreMatcher_try_has_multiline_match(&(matcher), data, false))?
                            })
                        })() {
                            Ok(value) => value,
                            Err(rx_MatchLimitExceeded {}) => {
                                return Err(Errno {
                                    code: ERR_PCRE_MATCH_LIMIT,
                                });
                            }
                        };
                        if hit_eof {
                            mcnt = 1;
                        };
                    };
                    let mut bcnt: usize = if (mcnt > 0) { 1 } else { 0 };
                    (*sum) = MultiSummary {
                        blocks: bcnt,
                        total_lines: bcnt,
                        total_matches: mcnt,
                        last_full_end: data.len(),
                        budget_hit: false,
                        hits: 0,
                    };
                    return Ok(());
                };
                let mut sc: rx_PcreScratch = rx_PcreMatcher_scratch(&(matcher));
                let mut pos: usize = 0;
                let mut has_last_ne: bool = false;
                let mut last_ne_end: usize = 0;
                {
                    loop {
                        match (pcre_try_find_multi(&(matcher), data, pos, &mut (sc)))? {
                            None => break,
                            Some(sp) => {
                                let mut hi: usize = if (sp.hi < sp.lo) { sp.lo } else { sp.hi };
                                if (sp.lo == hi) {
                                    if has_last_ne && (sp.lo == last_ne_end) {
                                        if cfg.collect {
                                            if ((*out).len() > 0)
                                                && (sp.lo == out.last_mut().unwrap().end)
                                                && (sp.lo > 0)
                                                && (sp.lo < data.len())
                                                && ((data)[(sp.lo - 1)] == NL)
                                            {
                                                out.last_mut().unwrap().opens_next = true;
                                            };
                                        } else if open_summary_multi_line(
                                            &mut (*sum),
                                            data,
                                            sp.lo,
                                            cfg.limit,
                                            cfg.need_lines,
                                        ) {
                                            break;
                                        };
                                        if (pos >= data.len()) {
                                            break;
                                        };
                                        pos += 1;
                                        continue;
                                    };
                                    if (sp.lo == data.len()) && trail_nl {
                                        break;
                                    };
                                    if multi_emit(data, cfg, sp.lo, hi, &mut (*sum), &mut (*out)) {
                                        break;
                                    };
                                    let mut base: usize = if (hi > pos) { hi } else { pos };
                                    if (base >= data.len()) {
                                        break;
                                    };
                                    pos = (base + 1);
                                } else {
                                    if multi_emit(data, cfg, sp.lo, hi, &mut (*sum), &mut (*out)) {
                                        break;
                                    };
                                    has_last_ne = true;
                                    last_ne_end = hi;
                                    if (hi > pos) {
                                        pos = hi;
                                    } else {
                                        if (pos >= data.len()) {
                                            break;
                                        };
                                        pos += 1;
                                    };
                                };
                            }
                        };
                    }
                };
            }
            Engine::Regex {
                matcher: ref matcher,
                has_lazy: has_lazy,
                ..
            } => {
                let mut q: String = if (((*opts).patterns).len() == 1) {
                    ((*opts).patterns)[0].clone()
                } else {
                    (*opts).query.to_owned()
                };
                let mut need_pike: bool = (((has_lazy || (matches!((*opts).replace, Some(_))))
                    || (((*opts).patterns).len() > 1))
                    || (!((*opts).fixed) && pattern_needs_pike_spans(&(q))));
                let mut spans: Vec<rx_Span> = if need_pike {
                    rx_pike_find_all_bytes_raw(&(matcher), data)
                } else {
                    rx_find_all_bytes_raw(&(matcher), data)
                };
                if cfg.pure_count {
                    let mut mcnt: usize = 0;
                    let mut saw_eof_empty: bool = false;
                    for k in 0..(spans).len() {
                        let mut sp: rx_Span = (spans)[k];
                        if (sp.lo == sp.hi) && (sp.lo == data.len()) {
                            if !(trail_nl) {
                                saw_eof_empty = true;
                            };
                            continue;
                        };
                        mcnt += 1;
                    }
                    if (mcnt == 0) && saw_eof_empty {
                        mcnt = 1;
                    };
                    let mut bcnt: usize = if (mcnt > 0) { 1 } else { 0 };
                    (*sum) = MultiSummary {
                        blocks: bcnt,
                        total_lines: bcnt,
                        total_matches: mcnt,
                        last_full_end: data.len(),
                        budget_hit: false,
                        hits: 0,
                    };
                    return Ok(());
                };
                for k in 0..(spans).len() {
                    let mut sp: rx_Span = (spans)[k];
                    if (sp.lo == sp.hi) && (sp.lo == data.len()) && trail_nl {
                        continue;
                    };
                    if multi_emit(data, cfg, sp.lo, sp.hi, &mut (*sum), &mut (*out)) {
                        break;
                    };
                    if regex_span_opens_next_line(&(matcher), data, sp.lo, sp.hi) {
                        if cfg.collect {
                            out.last_mut().unwrap().opens_next = true;
                        } else if open_summary_multi_line(
                            &mut (*sum),
                            data,
                            sp.hi,
                            cfg.limit,
                            cfg.need_lines,
                        ) {
                            break;
                        };
                    };
                }
            }
            Engine::Literal {
                needle: ref needle,
                fold: fold,
                fold_needle: ref fold_needle,
                ..
            } => {
                let mut nv: &[u8] = (needle).as_slice();
                if (nv.len() == 0) {
                    let mut pos: usize = 0;
                    while (pos <= data.len()) {
                        if (pos == data.len()) && trail_nl {
                            break;
                        };
                        if multi_emit(data, cfg, pos, pos, &mut (*sum), &mut (*out)) {
                            break;
                        };
                        if (pos >= data.len()) {
                            break;
                        };
                        pos += 1;
                    }
                } else if fold
                    && !(query_no_unicode(&(*opts)))
                    && let Some(fnd) = fold_needle.as_ref()
                {
                    let mut pos: usize = 0;
                    while (pos < data.len()) {
                        match find_uni_fold(data, pos, data.len(), &(fnd)) {
                            None => break,
                            Some(sp) => {
                                if (!((*opts).word) || word_ok(data, sp.start, sp.end)) {
                                    if multi_emit(
                                        data,
                                        cfg,
                                        sp.start,
                                        sp.end,
                                        &mut (*sum),
                                        &mut (*out),
                                    ) {
                                        break;
                                    };
                                    pos = if (sp.end > pos) { sp.end } else { (pos + 1) };
                                } else {
                                    let mut dec: DecodedScalar = decode_utf8_at(data, sp.start);
                                    pos =
                                        (sp.start + (if (dec.width > 0) { dec.width } else { 1 }));
                                };
                            }
                        };
                    }
                } else {
                    let mut probe: LitScanProbe = make_lit_probe(nv, fold);
                    let mut pos: usize = 0;
                    while ((pos + nv.len()) <= data.len()) {
                        let mut hit: usize = find_lit_probe(data, pos, data.len(), nv, fold, probe);
                        if (hit >= data.len()) {
                            break;
                        };
                        let mut end: usize = (hit + nv.len());
                        if (!((*opts).word) || word_ok(data, hit, end)) {
                            if multi_emit(data, cfg, hit, end, &mut (*sum), &mut (*out)) {
                                break;
                            };
                            pos = end;
                        } else {
                            pos = (hit + 1);
                        };
                    }
                };
                if cfg.pure_count && ((*sum).total_matches > 0) {
                    (*sum).blocks = 1;
                    (*sum).total_lines = 1;
                    (*sum).last_full_end = data.len();
                };
            }
            Engine::Literals { .. } => (),
        };
    })
}

// apps/bgrep/search/multiline.blood:476
pub fn scan_multiline_summary(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut shape: Shape,
    mut limit: Option<usize>,
    mut track_stats: bool,
) -> Result<MultiSummary, Errno> {
    Ok({
        let mut sum: MultiSummary = MultiSummary {
            blocks: 0,
            hits: 0,
            total_lines: 0,
            total_matches: 0,
            last_full_end: 0,
            budget_hit: false,
        };
        let mut out: Vec<MSpan> = Vec::<MSpan>::new();
        let mut cfg: MultiCfg = MultiCfg {
            collect: false,
            bool_only: ((!(track_stats) && (matches!(limit, Some(1))))
                && (((matches!(shape, Shape::Quiet)) || (matches!((*opts).mode, Mode::List)))
                    || (matches!((*opts).mode, Mode::FilesWithoutMatch)))),
            pure_count: (!(track_stats) && (matches!(limit, None))),
            need_lines: (track_stats || !(matches!((*opts).mode, Mode::Count))),
            limit: limit,
        };
        (scan_multiline_core(data, &(*opts), &(*e), cfg, &mut (sum), &mut (out)))?;
        sum
    })
}

// apps/bgrep/search/multiline.blood:497
pub fn collect_multiline_spans(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
) -> Result<Vec<MSpan>, Errno> {
    Ok({
        let mut sum: MultiSummary = MultiSummary {
            blocks: 0,
            hits: 0,
            total_lines: 0,
            total_matches: 0,
            last_full_end: 0,
            budget_hit: false,
        };
        let mut out: Vec<MSpan> = Vec::<MSpan>::new();
        let mut cfg: MultiCfg = MultiCfg {
            collect: true,
            bool_only: false,
            pure_count: false,
            need_lines: false,
            limit: None,
        };
        (scan_multiline_core(data, &(*opts), &(*e), cfg, &mut (sum), &mut (out)))?;
        out.clone()
    })
}

// apps/bgrep/search/multiline.blood:508
pub fn record_spans(
    mut rec: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut want: bool,
) -> Result<Vec<Submatch>, Errno> {
    Ok({
        assert!(!((*opts).invert));
        if (rec.len() == 0) {
            return Ok(if (empty_record_matches(&(*opts), &(*e)))? {
                vec![Submatch { start: 0, end: 0 }]
            } else {
                vec![]
            });
        };
        let mut is_lits: bool = matches!((*e), Engine::Literals { .. });
        if is_lits {
            let mut sc: Scan = (scan_block(rec, &(*opts), &(*e), None, true))?;
            if !(want) {
                for i in 0..(sc.lines).len() {
                    if ((((sc.lines)[i]).matches).len() > 0) {
                        return Ok(vec![Submatch { start: 0, end: 0 }]);
                    };
                }
                return Ok(vec![]);
            };
            let mut out: Vec<Submatch> = Vec::<Submatch>::new();
            for i in 0..(sc.lines).len() {
                let mut lstart: usize = ((sc.lines)[i]).start;
                for k in 0..(((sc.lines)[i]).matches).len() {
                    let mut sm: Submatch = (((sc.lines)[i]).matches)[k];
                    (out).push(Submatch {
                        start: (lstart + sm.start),
                        end: (lstart + sm.end),
                    });
                }
            }
            return Ok(out.clone());
        };
        let mut spans: Vec<MSpan> = (collect_multiline_spans(rec, &(*opts), &(*e)))?;
        if !(want) {
            return Ok(if ((spans).len() > 0) {
                vec![Submatch { start: 0, end: 0 }]
            } else {
                vec![]
            });
        };
        let mut out: Vec<Submatch> = Vec::<Submatch>::with_capacity((spans).len());
        for k in 0..(spans).len() {
            (out).push(Submatch {
                start: ((spans)[k]).start,
                end: ((spans)[k]).end,
            });
        }
        out.clone()
    })
}

// apps/bgrep/search/multiline.blood:545
pub fn scan_records_impl(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
    mut do_invert: bool,
) -> Result<Scan, Errno> {
    Ok({
        if (*opts).invert {
            let mut pos_opts: Options = copy_options(&(*opts));
            pos_opts.invert = false;
            return Ok((scan_records_pos(data, &(pos_opts), &(*e), limit, spans, do_invert))?);
        };
        (scan_records_pos(data, &(*opts), &(*e), limit, spans, do_invert))?
    })
}

// apps/bgrep/search/multiline.blood:554
pub fn scan_records_pos(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
    mut do_invert: bool,
) -> Result<Scan, Errno> {
    Ok({
        let mut lines: Vec<LineMatch> = Vec::<LineMatch>::new();
        if (data.len() == 0) {
            return Ok(Scan {
                lines: lines.clone(),
                binary: false,
            });
        };
        let mut at: usize = 0;
        let mut number: usize = 1;
        while (at < data.len()) {
            let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), 0u8);
            let mut full_end: usize = if (end < data.len()) { (end + 1) } else { end };
            let mut subs: Vec<Submatch> =
                (record_spans(&(&(data)[at..end]), &(*opts), &(*e), spans))?;
            let mut hit: bool = if do_invert {
                ((subs).len() == 0)
            } else {
                ((subs).len() > 0)
            };
            if hit {
                let mut kept: Vec<Submatch> = if do_invert {
                    Vec::<Submatch>::new()
                } else {
                    subs.clone()
                };
                (lines).push(LineMatch {
                    number: number,
                    start: at,
                    text_end: end,
                    full_end: full_end,
                    matches: kept.clone(),
                });
                if reached_limit((lines).len(), limit) {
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
            lines: lines.clone(),
            binary: false,
        }
    })
}

// apps/bgrep/search/multiline.blood:579
pub fn scan_records(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({ (scan_records_impl(data, &(*opts), &(*e), limit, spans, (*opts).invert))? })
}

// apps/bgrep/search/multiline.blood:584
pub fn scan_records_positive(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut limit: Option<usize>,
    mut spans: bool,
) -> Result<Scan, Errno> {
    Ok({ (scan_records_impl(data, &(*opts), &(*e), limit, spans, false))? })
}

// apps/bgrep/search/multiline.blood:590
pub fn build_multi_scan(
    mut data: &[u8],
    mut spans: &[MSpan],
    mut limit: Option<usize>,
    mut apply_limit: bool,
) -> MultiScan {
    let mut blocks: Vec<MultiBlock> = Vec::<MultiBlock>::new();
    let mut c_steps: usize = 0;
    let mut limit_hits: usize = 0;
    let mut total_lines: usize = 0;
    let mut total_matches: usize = 0;
    let mut prev_c_end: usize = 0;
    let mut counted_at: usize = 0;
    let mut cur_line: usize = 1;
    let mut budget_hit: bool = 'done: {
        for i in 0..spans.len() {
            if apply_limit && reached_limit(limit_hits, limit) {
                break 'done true;
            };
            let mut sp: MSpan = (spans)[i];
            let mut eof_empty: bool = ((sp.start == sp.end) && (sp.start == data.len()));
            let mut le: usize = sp.block_end;
            let mut nb: usize = (blocks).len();
            let mut extends: bool = ((nb > 0) && (sp.start < ((blocks)[(nb - 1)]).full_end));
            let mut ls: usize = if extends {
                0
            } else {
                line_begin(data, sp.start)
            };
            if (extends || ((nb > 0) && (ls < ((blocks)[(nb - 1)]).full_end))) {
                let mut bidx: usize = (nb - 1);
                let mut old_end: usize = ((blocks)[bidx]).full_end;
                let mut bstart: usize = ((blocks)[bidx]).start;
                if (le > old_end) {
                    let mut added_lines: usize = count_lines(&(&(data)[old_end..le]));
                    ((blocks)[bidx]).full_end = le;
                    ((blocks)[bidx]).line_count += added_lines;
                    total_lines += added_lines;
                };
                if !(eof_empty) && (sp.start < ((blocks)[bidx]).full_end) {
                    (((blocks)[bidx]).subs).push(Submatch {
                        start: (sp.start - bstart),
                        end: (sp.end - bstart),
                    });
                    total_matches += 1;
                    limit_hits += 1;
                    if (sp.start >= prev_c_end) {
                        c_steps += 1;
                        prev_c_end = le;
                    };
                };
            } else {
                if (ls > counted_at) {
                    cur_line += count_byte_avx2(&(&(data)[counted_at..ls]), NL);
                    counted_at = ls;
                };
                let mut lc: usize = count_lines(&(&(data)[ls..le]));
                let mut subs: Vec<Submatch> = Vec::<Submatch>::new();
                if !(eof_empty) && (sp.start < le) {
                    (subs).push(Submatch {
                        start: (sp.start - ls),
                        end: (sp.end - ls),
                    });
                    total_matches += 1;
                    limit_hits += 1;
                    if (sp.start >= prev_c_end) {
                        c_steps += 1;
                        prev_c_end = le;
                    };
                } else if (c_steps == 0) {
                    c_steps = 1;
                    prev_c_end = le;
                    limit_hits += 1;
                };
                (blocks).push(MultiBlock {
                    start: ls,
                    full_end: le,
                    first_line: cur_line,
                    line_count: lc,
                    subs: subs.clone(),
                });
                total_lines += lc;
            };
            if sp.opens_next && ((blocks).len() > 0) {
                if apply_limit && reached_limit(limit_hits, limit) {
                    break 'done true;
                };
                let mut bidx: usize = ((blocks).len() - 1);
                let mut old_end: usize = ((blocks)[bidx]).full_end;
                let mut ne: usize = multiline_enclosing_end(data, sp.end, sp.end);
                if (ne > old_end) {
                    let mut added_lines: usize = count_lines(&(&(data)[old_end..ne]));
                    ((blocks)[bidx]).full_end = ne;
                    ((blocks)[bidx]).line_count += added_lines;
                    total_lines += added_lines;
                };
                limit_hits += 1;
            };
        }
        { false }
    };
    MultiScan {
        blocks: blocks.clone(),
        c_steps: c_steps,
        total_lines: total_lines,
        total_matches: total_matches,
        budget_hit: budget_hit,
    }
}
