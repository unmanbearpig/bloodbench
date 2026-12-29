// Ported from apps/bgrep/output/body.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/output/body.blood:4
pub fn line_body_len(mut text: &[u8]) -> usize {
    if (text.len() > 0) && ((text)[(text.len() - 1)] == NL) {
        (text.len() - 1)
    } else {
        text.len()
    }
}

// apps/bgrep/output/body.blood:9
pub fn line_body_len_opt(mut text: &[u8], mut fmt: Format) -> usize {
    let mut n: usize = text.len();
    if (n > 0) && ((text)[(n - 1)] == fmt.term) {
        n -= 1;
    };
    if fmt.crlf && (n > 0) && ((text)[(n - 1)] == 13u8) {
        n -= 1;
    };
    n
}

// apps/bgrep/output/body.blood:16
pub fn exceeds_max_cols(mut text: &[u8], mut max_columns: Option<usize>) -> bool {
    match max_columns {
        Some(cap) => (text.len() > cap),
        None => false,
    }
}

// apps/bgrep/output/body.blood:24
pub fn line_captures_for(mut body: &[u8], mut tpl: &str, mut e: &Engine) -> Vec<rx_Captures> {
    if rx_template_needs_captures(tpl) {
        if let Engine::Regex {
            matcher: matcher, ..
        } = ((*e).clone())
        {
            return rx_pike_captures_all_bytes_raw(&(matcher), body);
        };
    };
    Vec::<rx_Captures>::new()
}

// apps/bgrep/output/body.blood:34
#[inline]
pub fn pcre_tpl_is_ident(mut b: u8) -> bool {
    (((((b >= b'a') && (b <= b'z')) || ((b >= b'A') && (b <= b'Z')))
        || ((b >= b'0') && (b <= b'9')))
        || (b == b'_'))
}

// apps/bgrep/output/body.blood:38
pub fn pcre_tpl_parse_index(mut key: &str) -> Option<usize> {
    if ((*key).len() == 0) {
        return None;
    };
    let mut val: usize = 0;
    for i in 0..(*key).len() {
        let mut b: u8 = (key).as_bytes()[i];
        if ((b < b'0') || (b > b'9')) {
            return None;
        };
        let mut d: usize = ((b - b'0') as usize);
        if (val > ((usize::MAX - d) / 10)) {
            return None;
        };
        val = ((val * 10) + d);
    }
    Some(val)
}

// apps/bgrep/output/body.blood:52
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreReplayCursor {
    pub pos: usize,
    pub has_last_ne: bool,
    pub last_ne_end: usize,
}

// apps/bgrep/output/body.blood:58
pub fn pcre_replay_from(
    mut m: &rx_PcreMatcher,
    mut body: &[u8],
    mut sm: Submatch,
    mut cur: &mut PcreReplayCursor,
) -> Option<Vec<Option<rx_Span>>> {
    while ((*cur).pos <= sm.start) {
        match rx_PcreMatcher_captures_at(&(*m), body, (*cur).pos) {
            None => break,
            Some(cv) => {
                if ((cv).len() == 0) {
                    break;
                };
                let Some(sp0) = ((cv)[0]) else {
                    break;
                };
                let mut hi: usize = if (sp0.hi < sp0.lo) { sp0.lo } else { sp0.hi };
                if (sp0.lo == hi) {
                    if (*cur).has_last_ne && (sp0.lo == (*cur).last_ne_end) {
                        if ((*cur).pos >= body.len()) {
                            break;
                        };
                        (*cur).pos += 1;
                        continue;
                    };
                    let mut matched: bool = ((sp0.lo == sm.start) && (hi == sm.end));
                    let mut base: usize = if (hi > (*cur).pos) { hi } else { (*cur).pos };
                    (*cur).pos = if (base < body.len()) {
                        (base + 1)
                    } else {
                        (body.len() + 1)
                    };
                    if matched {
                        return Some(cv.clone());
                    };
                } else {
                    let mut matched: bool = ((sp0.lo == sm.start) && (hi == sm.end));
                    (*cur).has_last_ne = true;
                    (*cur).last_ne_end = hi;
                    if (hi > (*cur).pos) {
                        (*cur).pos = hi;
                    } else if ((*cur).pos < body.len()) {
                        (*cur).pos += 1;
                    } else {
                        (*cur).pos = (body.len() + 1);
                    };
                    if matched {
                        return Some(cv.clone());
                    };
                };
            }
        };
    }
    None
}

// apps/bgrep/output/body.blood:100
pub fn pcre_captures_for_span(
    mut m: &rx_PcreMatcher,
    mut body: &[u8],
    mut sm: Submatch,
    mut cur: &mut PcreReplayCursor,
) -> Option<Vec<Option<rx_Span>>> {
    if !(rx_PcreMatcher_has_reset_start(&(*m))) {
        let mut direct: Option<Vec<Option<rx_Span>>> =
            rx_PcreMatcher_captures_at(&(*m), body, sm.start);
        if let Some(cv) = (direct.clone()) {
            if ((cv).len() > 0) {
                if let Some(sp0) = ((cv)[0]) {
                    if (sp0.lo == sm.start) && (sp0.hi == sm.end) {
                        return Some(cv.clone());
                    };
                };
            };
        };
    };
    let mut from_zero: bool = (((*cur).pos == 0) || ((*cur).pos > sm.start));
    if from_zero {
        (*cur) = PcreReplayCursor {
            pos: 0,
            has_last_ne: false,
            last_ne_end: 0,
        };
    };
    match pcre_replay_from(&(*m), body, sm, &mut (*cur)) {
        Some(cv) => return Some(cv.clone()),
        None => (),
    };
    if !(from_zero) {
        (*cur) = PcreReplayCursor {
            pos: 0,
            has_last_ne: false,
            last_ne_end: 0,
        };
        return pcre_replay_from(&(*m), body, sm, &mut (*cur));
    };
    None
}

// apps/bgrep/output/body.blood:131
pub fn pcre_push_cap_ref(
    mut out: &mut Bytes,
    mut body: &[u8],
    mut sm: Submatch,
    mut m: &rx_PcreMatcher,
    mut caps_opt: &Option<Vec<Option<rx_Span>>>,
    mut key: &str,
) -> () {
    let mut idx_opt: Option<usize> = match pcre_tpl_parse_index(key) {
        Some(n) => Some(n),
        None => match rx_PcreMatcher_capture_index(&(*m), key) {
            Some(g) => Some((g as usize)),
            None => None,
        },
    };
    if let Some(idx) = (idx_opt) {
        if (idx == 0) {
            if (sm.end <= body.len()) {
                (*out).extend_from_slice(&(&(body)[sm.start..sm.end]));
            };
        } else if let Some(cv) = ((*caps_opt).clone()) {
            if (idx < (cv).len()) {
                if let Some(sp) = ((cv)[idx]) {
                    if (sp.hi <= body.len()) && (sp.lo <= sp.hi) {
                        (*out).extend_from_slice(&(&(body)[sp.lo..sp.hi]));
                    };
                };
            };
        };
    };
}

// apps/bgrep/output/body.blood:156
pub fn push_expanded_pcre_match(
    mut out: &mut Bytes,
    mut body: &[u8],
    mut sm: Submatch,
    mut m: &rx_PcreMatcher,
    mut tpl: &str,
    mut cur: &mut PcreReplayCursor,
) -> () {
    let mut caps_opt: Option<Vec<Option<rx_Span>>> =
        pcre_captures_for_span(&(*m), body, sm, &mut (*cur));
    let mut i: usize = 0;
    while (i < (*tpl).len()) {
        let mut c: u8 = (tpl).as_bytes()[i];
        if (c != b'$') {
            let mut start: usize = i;
            while (i < (*tpl).len()) && ((tpl).as_bytes()[i] != b'$') {
                i += 1;
            }
            (*out).extend_from_slice((&(tpl)[start..i]).as_bytes());
            continue;
        };
        if ((i + 1) >= (*tpl).len()) {
            (*out).push(b'$');
            break;
        };
        let mut nxt: u8 = (tpl).as_bytes()[(i + 1)];
        if (nxt == b'$') {
            (*out).push(b'$');
            i += 2;
            continue;
        };
        if (nxt == b'{') {
            let mut k: usize = (i + 2);
            while (k < (*tpl).len()) && pcre_tpl_is_ident((tpl).as_bytes()[k]) {
                k += 1;
            }
            if (k > (i + 2)) && (k < (*tpl).len()) && ((tpl).as_bytes()[k] == b'}') {
                pcre_push_cap_ref(
                    &mut (*out),
                    body,
                    sm,
                    &(*m),
                    &(caps_opt),
                    &(&(tpl)[(i + 2)..k]),
                );
                i = (k + 1);
                continue;
            };
            (*out).push(b'$');
            i += 1;
            continue;
        };
        if pcre_tpl_is_ident(nxt) {
            let mut k: usize = (i + 2);
            while (k < (*tpl).len()) && pcre_tpl_is_ident((tpl).as_bytes()[k]) {
                k += 1;
            }
            pcre_push_cap_ref(
                &mut (*out),
                body,
                sm,
                &(*m),
                &(caps_opt),
                &(&(tpl)[(i + 1)..k]),
            );
            i = k;
            continue;
        };
        (*out).push(b'$');
        i += 1;
    }
}

// apps/bgrep/output/body.blood:196
pub fn push_expanded_match_cur(
    mut out: &mut Bytes,
    mut body: &[u8],
    mut sm: Submatch,
    mut idx: usize,
    mut caps: &Vec<rx_Captures>,
    mut tpl: &str,
    mut e: &Engine,
    mut cur: &mut PcreReplayCursor,
) -> () {
    if (idx < (*caps).len()) {
        rx_expand_template_into(tpl, body, &((*caps)[idx]), &mut (*out));
    } else if let Engine::Pcre {
        matcher: matcher, ..
    } = ((*e).clone())
    {
        if rx_template_needs_captures(tpl) {
            push_expanded_pcre_match(&mut (*out), body, sm, &(matcher), tpl, &mut (*cur));
        } else {
            rx_expand_template_into(
                tpl,
                body,
                &(rx_Captures_span(sm.start, sm.end)),
                &mut (*out),
            );
        };
    } else {
        rx_expand_template_into(
            tpl,
            body,
            &(rx_Captures_span(sm.start, sm.end)),
            &mut (*out),
        );
    };
}

// apps/bgrep/output/body.blood:210
pub fn push_line_term(mut out: &mut Bytes, mut fmt: Format) -> () {
    if fmt.crlf {
        (*out).push(13u8);
    };
    (*out).push(fmt.term);
}

// apps/bgrep/output/body.blood:215
pub fn finish_line_nl(mut out: &mut Bytes, mut text: &[u8], mut fmt: Format) -> () {
    if ((text.len() == 0) || ((text)[(text.len() - 1)] != fmt.term)) {
        push_line_term(&mut (*out), fmt);
    };
}

// apps/bgrep/output/body.blood:221
pub fn push_omitted_line(
    mut out: &mut Bytes,
    mut kind: LineKind,
    mut match_count: usize,
    mut fmt: Format,
) -> () {
    if let LineKind::Match = (kind) {
        if (match_count > 0) {
            (*out).extend_from_slice(("[Omitted long line with ").as_bytes());
            push_num(&mut (*out), match_count);
            (*out).extend_from_slice((" matches]").as_bytes());
        } else {
            (*out).extend_from_slice(("[Omitted long matching line]").as_bytes());
        };
    } else {
        (*out).extend_from_slice(("[Omitted long context line]").as_bytes());
    };
    push_line_term(&mut (*out), fmt);
}

// apps/bgrep/output/body.blood:238
pub fn preview_cut_pos(mut body: &[u8], mut max_col: usize) -> usize {
    let mut pos: usize = 0;
    let mut chars: usize = 0;
    while (pos < body.len()) && (chars < max_col) {
        let mut b: u8 = (body)[pos];
        if (b < 128u8) {
            pos += 1;
        } else {
            let mut dec: DecodedScalar = decode_utf8_at(body, pos);
            pos += if (dec.width > 0) { dec.width } else { 1 };
            if (pos > body.len()) {
                pos = body.len();
            };
        };
        chars += 1;
    }
    pos
}

// apps/bgrep/output/body.blood:255
pub fn push_preview_suffix(
    mut out: &mut Bytes,
    mut omitted_matches: Option<usize>,
    mut fmt: Format,
) -> () {
    match omitted_matches {
        Some(rem) => {
            (*out).extend_from_slice((" [... ").as_bytes());
            push_num(&mut (*out), rem);
            if (rem == 1) {
                (*out).extend_from_slice((" more match]").as_bytes());
            } else {
                (*out).extend_from_slice((" more matches]").as_bytes());
            };
        }
        None => (*out).extend_from_slice((" [... omitted end of long line]").as_bytes()),
    };
    push_line_term(&mut (*out), fmt);
}

// apps/bgrep/output/body.blood:273
pub fn push_preview_body(
    mut out: &mut Bytes,
    mut body: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut fmt: Format,
    mut max_col: usize,
) -> () {
    let mut cut: usize = preview_cut_pos(body, max_col);
    let mut head: &[u8] = (&(body)[0..cut]);
    if ((matches!(kind, LineKind::Context)) || (subs.len() == 0)) {
        (*out).extend_from_slice(head);
        push_preview_suffix(&mut (*out), None, fmt);
        return ();
    };
    let mut rem: usize = 0;
    for k in 0..subs.len() {
        if (((subs)[k]).start >= cut) {
            rem += 1;
        };
    }
    if Format_has_match_color(fmt) {
        let mut at: usize = 0;
        let mut k: usize = 0;
        while (k < subs.len()) {
            let mut sm: Submatch = (subs)[k];
            if (sm.start >= cut) {
                break;
            };
            let mut hi: usize = if (sm.end > cut) { cut } else { sm.end };
            if (hi <= sm.start) {
                k += 1;
                continue;
            };
            if (sm.start > at) {
                (*out).extend_from_slice(&(&(head)[at..sm.start]));
            };
            let mut run_start: usize = sm.start;
            let mut run_end: usize = hi;
            k += 1;
            while (k < subs.len()) {
                let mut nxt: Submatch = (subs)[k];
                if (nxt.start >= cut) {
                    break;
                };
                let mut nhi: usize = if (nxt.end > cut) { cut } else { nxt.end };
                if (nhi <= nxt.start) {
                    k += 1;
                    continue;
                };
                if (nxt.start == run_end) {
                    run_end = nhi;
                    k += 1;
                } else {
                    break;
                };
            }
            push_color_open(&mut (*out), fmt.colors.matched);
            (*out).extend_from_slice(&(&(head)[run_start..run_end]));
            (*out).extend_from_slice((ANSI_RESET).as_bytes());
            at = run_end;
        }
        if (at < cut) {
            (*out).extend_from_slice(&(&(head)[at..cut]));
        };
    } else {
        (*out).extend_from_slice(head);
    };
    push_preview_suffix(&mut (*out), Some(rem), fmt);
}

// apps/bgrep/output/body.blood:322
#[inline]
pub fn is_trim_ws(mut b: u8) -> bool {
    ((b == b' ') || ((b >= b'\t') && (b <= b'\r')))
}

// apps/bgrep/output/body.blood:325
pub fn ltrim_ascii_ws(mut v: &[u8]) -> &[u8] {
    let mut i: usize = 0;
    while (i < v.len()) && is_trim_ws((v)[i]) {
        i += 1;
    }
    (&(v)[i..v.len()])
}

// apps/bgrep/output/body.blood:333
pub fn push_line_body(
    mut out: &mut Bytes,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    if !(fmt.trim) {
        return push_line_body_trimmed(&mut (*out), text, &(subs), kind, fmt, &(*replace), &(*e));
    };
    if let Some(tpl) = ((*replace).clone())
        && (subs.len() > 0)
    {
        return push_replaced_line_trimmed(&mut (*out), text, &(subs), kind, fmt, &(tpl), &(*e));
    };
    let mut body_end: usize = line_body_len_opt(text, fmt);
    let mut cut: usize = 0;
    while (cut < body_end) && is_trim_ws((text)[cut]) {
        cut += 1;
    }
    if (cut == 0) {
        return push_line_body_trimmed(&mut (*out), text, &(subs), kind, fmt, &(*replace), &(*e));
    };
    let mut shifted: Vec<Submatch> = shift_submatches(&(subs), cut);
    push_line_body_trimmed(
        &mut (*out),
        &(&(text)[cut..text.len()]),
        &((shifted).as_slice()),
        kind,
        fmt,
        &(*replace),
        &(*e),
    );
}

// apps/bgrep/output/body.blood:350
pub fn replace_line_with_spans(
    mut body: &[u8],
    mut subs: &[Submatch],
    mut caps: &Vec<rx_Captures>,
    mut tpl: &str,
    mut e: &Engine,
) -> (Bytes, Vec<Submatch>) {
    let mut plain: Bytes = Vec::<u8>::with_capacity((body.len() + (*tpl).len()));
    let mut rep_subs: Vec<Submatch> = Vec::<Submatch>::with_capacity(subs.len());
    let mut at: usize = 0;
    let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
        pos: 0,
        has_last_ne: false,
        last_ne_end: 0,
    };
    for k in 0..subs.len() {
        let mut sm: Submatch = (subs)[k];
        if (sm.start > at) {
            (plain).extend_from_slice(&(&(body)[at..sm.start]));
        };
        let mut rs: usize = (plain).len();
        push_expanded_match_cur(
            &mut (plain),
            body,
            sm,
            k,
            &(*caps),
            tpl,
            &(*e),
            &mut (pcre_cur),
        );
        (rep_subs).push(Submatch {
            start: rs,
            end: (plain).len(),
        });
        at = sm.end;
    }
    if (at < body.len()) {
        (plain).extend_from_slice(&(&(body)[at..body.len()]));
    };
    (plain.clone(), rep_subs.clone())
}

// apps/bgrep/output/body.blood:371
pub fn push_colored_spans(
    mut out: &mut Bytes,
    mut body: &[u8],
    mut subs: &[Submatch],
    mut fmt: Format,
) -> () {
    if !(Format_has_match_color(fmt)) {
        (*out).extend_from_slice(body);
        return ();
    };
    let mut at: usize = 0;
    for k in 0..subs.len() {
        let mut sm: Submatch = (subs)[k];
        if (sm.start > at) {
            (*out).extend_from_slice(&(&(body)[at..sm.start]));
        };
        if (sm.end > sm.start) {
            push_color_open(&mut (*out), fmt.colors.matched);
            (*out).extend_from_slice(&(&(body)[sm.start..sm.end]));
            (*out).extend_from_slice((ANSI_RESET).as_bytes());
        };
        at = sm.end;
    }
    if (at < body.len()) {
        (*out).extend_from_slice(&(&(body)[at..body.len()]));
    };
}

// apps/bgrep/output/body.blood:393
pub fn push_replaced_line_trimmed(
    mut out: &mut Bytes,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut fmt: Format,
    mut tpl: &str,
    mut e: &Engine,
) -> () {
    let mut body: &[u8] = (&(text)[0..line_body_len_opt(text, fmt)]);
    let mut suffix: &[u8] = (&(text)[body.len()..text.len()]);
    let mut caps: Vec<rx_Captures> = line_captures_for(body, tpl, &(*e));
    let (plain, rep_subs) = replace_line_with_spans(body, &(subs), &(caps), tpl, &(*e));
    let mut pv_all: &[u8] = (plain).as_slice();
    let mut cut: usize = 0;
    while (cut < pv_all.len()) && is_trim_ws((pv_all)[cut]) {
        cut += 1;
    }
    let mut pv: &[u8] = (&(pv_all)[cut..pv_all.len()]);
    let mut adj: Vec<Submatch> = shift_submatches(&((rep_subs).as_slice()), cut);
    if let Some(max_col) = (fmt.max_columns) {
        if ((pv.len() + suffix.len()) > max_col) {
            if fmt.max_columns_preview {
                push_preview_body(&mut (*out), pv, &((adj).as_slice()), kind, fmt, max_col);
            } else {
                push_omitted_line(&mut (*out), kind, subs.len(), fmt);
            };
            return ();
        };
    };
    push_colored_spans(&mut (*out), pv, &((adj).as_slice()), fmt);
    if (suffix.len() > 0) {
        (*out).extend_from_slice(suffix);
    };
    finish_line_nl(&mut (*out), suffix, fmt);
}

// apps/bgrep/output/body.blood:422
pub fn push_line_body_trimmed(
    mut out: &mut Bytes,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    match (*replace).clone() {
        Some(tpl) => {
            if (subs.len() == 0) {
                if let Some(max_col) = (fmt.max_columns) {
                    if (text.len() > max_col) {
                        if fmt.max_columns_preview {
                            push_preview_body(
                                &mut (*out),
                                &(&(text)[0..line_body_len_opt(text, fmt)]),
                                &(subs),
                                kind,
                                fmt,
                                max_col,
                            );
                        } else {
                            push_omitted_line(&mut (*out), kind, 0, fmt);
                        };
                        return ();
                    };
                };
                (*out).extend_from_slice(text);
                finish_line_nl(&mut (*out), text, fmt);
                return ();
            };
            let mut body: &[u8] = (&(text)[0..line_body_len_opt(text, fmt)]);
            let mut suffix: &[u8] = (&(text)[body.len()..text.len()]);
            let mut nl_len: usize = suffix.len();
            let mut caps: Vec<rx_Captures> = line_captures_for(body, &(tpl), &(*e));
            let mut tmp: Bytes = Vec::<u8>::new();
            if let Some(max_col) = (fmt.max_columns) {
                let (plain, rep_subs) =
                    replace_line_with_spans(body, &(subs), &(caps), &(tpl), &(*e));
                if (((plain).len() + nl_len) > max_col) {
                    if fmt.max_columns_preview {
                        push_preview_body(
                            &mut (*out),
                            &((plain).as_slice()),
                            &((rep_subs).as_slice()),
                            kind,
                            fmt,
                            max_col,
                        );
                    } else {
                        push_omitted_line(&mut (*out), kind, subs.len(), fmt);
                    };
                } else {
                    push_colored_spans(
                        &mut (*out),
                        &((plain).as_slice()),
                        &((rep_subs).as_slice()),
                        fmt,
                    );
                    if (suffix.len() > 0) {
                        (*out).extend_from_slice(suffix);
                    };
                    finish_line_nl(&mut (*out), suffix, fmt);
                };
                return ();
            };
            let mut mcol: bool = Format_has_match_color(fmt);
            let mut at: usize = 0;
            let mut in_color: bool = false;
            let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
                pos: 0,
                has_last_ne: false,
                last_ne_end: 0,
            };
            for k in 0..subs.len() {
                let mut sm: Submatch = (subs)[k];
                if (sm.start > at) {
                    if in_color {
                        (*out).extend_from_slice((ANSI_RESET).as_bytes());
                        in_color = false;
                    };
                    (*out).extend_from_slice(&(&(body)[at..sm.start]));
                };
                if mcol {
                    (tmp).clear();
                    push_expanded_match_cur(
                        &mut (tmp),
                        body,
                        sm,
                        k,
                        &(caps),
                        &(tpl),
                        &(*e),
                        &mut (pcre_cur),
                    );
                    if ((tmp).len() > 0) {
                        if !(in_color) {
                            push_color_open(&mut (*out), fmt.colors.matched);
                            in_color = true;
                        };
                        (*out).extend_from_slice(&((tmp).as_slice()));
                    };
                } else {
                    push_expanded_match_cur(
                        &mut (*out),
                        body,
                        sm,
                        k,
                        &(caps),
                        &(tpl),
                        &(*e),
                        &mut (pcre_cur),
                    );
                };
                at = sm.end;
            }
            if in_color {
                (*out).extend_from_slice((ANSI_RESET).as_bytes());
            };
            if (at < body.len()) {
                (*out).extend_from_slice(&(&(body)[at..body.len()]));
            };
            if (suffix.len() > 0) {
                (*out).extend_from_slice(suffix);
            };
            finish_line_nl(&mut (*out), suffix, fmt);
        }
        None => {
            if let Some(max_col) = (fmt.max_columns) {
                if (text.len() > max_col) {
                    if fmt.max_columns_preview {
                        let mut body: &[u8] = (&(text)[0..line_body_len_opt(text, fmt)]);
                        push_preview_body(&mut (*out), body, &(subs), kind, fmt, max_col);
                    } else {
                        push_omitted_line(&mut (*out), kind, subs.len(), fmt);
                    };
                    return ();
                };
            };
            let mut hcol: bool =
                ((matches!(kind, LineKind::Match)) && Format_has_highlight_color(fmt));
            let mut mcol: bool = Format_has_match_color(fmt);
            if ((mcol && (subs.len() > 0)) || hcol) {
                let mut body_end: usize = if hcol {
                    line_body_len_opt(text, fmt)
                } else {
                    text.len()
                };
                if hcol {
                    push_color_open(&mut (*out), fmt.colors.highlight);
                };
                let mut at: usize = 0;
                let mut k: usize = 0;
                while mcol && (k < subs.len()) {
                    let mut sm: Submatch = (subs)[k];
                    if ((sm.end <= sm.start) || (sm.end > body_end)) {
                        k += 1;
                        continue;
                    };
                    if (sm.start > at) {
                        (*out).extend_from_slice(&(&(text)[at..sm.start]));
                    };
                    let mut run_start: usize = sm.start;
                    let mut run_end: usize = sm.end;
                    k += 1;
                    while (k < subs.len()) {
                        let mut nxt: Submatch = (subs)[k];
                        if ((nxt.end <= nxt.start) || (nxt.end > body_end)) {
                            k += 1;
                            continue;
                        };
                        if (nxt.start == run_end) {
                            run_end = nxt.end;
                            k += 1;
                        } else {
                            break;
                        };
                    }
                    push_color_open(&mut (*out), fmt.colors.matched);
                    (*out).extend_from_slice(&(&(text)[run_start..run_end]));
                    if hcol {
                        push_color_open(&mut (*out), fmt.colors.highlight);
                    } else {
                        (*out).extend_from_slice((ANSI_RESET).as_bytes());
                    };
                    at = run_end;
                }
                if (at < body_end) {
                    (*out).extend_from_slice(&(&(text)[at..body_end]));
                };
                if hcol {
                    (*out).extend_from_slice((ANSI_RESET).as_bytes());
                    if (body_end < text.len()) {
                        (*out).extend_from_slice(&(&(text)[body_end..text.len()]));
                    };
                };
            } else {
                (*out).extend_from_slice(text);
            };
            finish_line_nl(&mut (*out), text, fmt);
        }
    };
}
