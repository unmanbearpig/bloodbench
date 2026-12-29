// Ported from pkg/walk/glob/match.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/glob/match.blood:6
pub fn glob_at_flat(
    mut pat: &str,
    mut pi: usize,
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
) -> bool {
    let mut pn: usize = (*pat).len();
    let mut tn: usize = text.len();
    if ((pi > pn) || (ti > tn)) {
        return false;
    };
    if !(has_byte_from((pat).as_bytes(), pi, b'{')) {
        return leaf_seg_fast_impl((pat).as_bytes(), pi, pn, text, ti, tn, case_mode, true);
    };
    if let Some(value) = (try_ext_brace_match(pat, pi, text, ti, case_mode, true)) {
        return value;
    };
    let mut variants: Vec<String> = expand_braces(&((&(pat)[pi..pn]).to_owned()));
    for v in (variants).iter().cloned() {
        if leaf_seg_fast_impl(
            (v).as_bytes(),
            0usize,
            v.len(),
            text,
            ti,
            tn,
            case_mode,
            true,
        ) {
            return true;
        };
    }
    false
}

// pkg/walk/glob/match.blood:26
#[inline]
pub fn scan_brace_slash(mut pat: &str, mut pi: usize) -> u8 {
    let mut flags: u8 = 0u8;
    let mut i: usize = pi;
    let mut n: usize = (*pat).len();
    while (i < n) {
        let mut b: u8 = (pat).as_bytes()[i];
        if (b == b'{') {
            return (flags | 1u8);
        };
        if (b == b'/') {
            flags = (flags | 2u8);
        };
        i = (i + 1usize);
    }
    flags
}

// pkg/walk/glob/match.blood:40
pub fn glob_at_impl(
    mut pat: &str,
    mut pi: usize,
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
    mut text_is_leaf: bool,
) -> bool {
    glob_at_impl_cached(pat, pi, text, ti, case_mode, text_is_leaf, "", &([]))
}

// pkg/walk/glob/match.blood:46
#[inline]
pub fn glob_at_impl_cached(
    mut pat: &str,
    mut pi: usize,
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
    mut text_is_leaf: bool,
    mut cache_pat: &str,
    mut cache_variants: &[String],
) -> bool {
    let mut pn: usize = (*pat).len();
    let mut tn: usize = text.len();
    let mut fold: bool = matches!(case_mode, CaseMode::Insensitive);
    if !(fold) && (pi < pn) {
        let mut fb: u8 = (pat).as_bytes()[pi];
        if (fb != 42u8)
            && (fb != 63u8)
            && (fb != 91u8)
            && (fb != 92u8)
            && (fb != 47u8)
            && (fb != 123u8)
        {
            if ((ti >= tn) || ((text)[ti] != fb)) {
                return false;
            };
        };
        let mut lb: u8 = (pat).as_bytes()[(pn - 1usize)];
        if (lb != 42u8)
            && (lb != 63u8)
            && (lb != 93u8)
            && (lb != 92u8)
            && (lb != 47u8)
            && (lb != 125u8)
        {
            if ((ti >= tn) || ((text)[(tn - 1usize)] != lb)) {
                return false;
            };
        };
    };
    if text_is_leaf && !(fold) {
        if (pn >= (pi + 4usize))
            && ((pat).as_bytes()[pi] == 42u8)
            && ((pat).as_bytes()[(pn - 1usize)] == b'}')
        {
            match try_ext_brace_match(pat, pi, text, ti, CaseMode::Sensitive, true) {
                Some(value) => return value,
                None => (),
            };
        };
        if (pi < pn) && ((pat).as_bytes()[pi] == 42u8) {
            let mut s: usize = (pi + 1usize);
            while (s < pn) && ((pat).as_bytes()[s] == 42u8) {
                s = (s + 1usize);
            }
            if (s >= pn) {
                return true;
            };
            let mut pi2: usize = pn;
            let mut ti2: usize = tn;
            let mut fell_back: bool = false;
            while (pi2 > s) {
                let mut pb: u8 = (pat).as_bytes()[(pi2 - 1usize)];
                if ((((((((pb == 42u8) || (pb == 63u8)) || (pb == 91u8)) || (pb == 92u8))
                    || (pb == 93u8))
                    || (pb == 47u8))
                    || (pb == 123u8))
                    || (pb == 125u8))
                {
                    fell_back = true;
                    break;
                };
                if ((ti2 <= ti) || ((text)[(ti2 - 1usize)] != pb)) {
                    return false;
                };
                pi2 = (pi2 - 1usize);
                ti2 = (ti2 - 1usize);
            }
            if !(fell_back) {
                return true;
            };
        };
        let mut bs: u8 = scan_brace_slash(pat, pi);
        if ((bs & 1u8) == 0u8) {
            if ((bs & 2u8) == 0u8) {
                return leaf_seg_fast((pat).as_bytes(), pi, pn, text, ti, tn, CaseMode::Sensitive);
            };
            return glob_at_plain((pat).as_bytes(), pi, text, ti, CaseMode::Sensitive);
        };
    } else if !(has_byte_from((pat).as_bytes(), pi, 123u8)) {
        return glob_at_plain((pat).as_bytes(), pi, text, ti, case_mode);
    } else {
        match try_ext_brace_match(pat, pi, text, ti, case_mode, text_is_leaf) {
            Some(value) => return value,
            None => (),
        };
    };
    if (pi == 0usize) && ((cache_variants).len() > 0usize) && (cache_pat == pat) {
        return glob_at_brace_variants(&(cache_variants), text, ti, case_mode);
    };
    glob_at_braces_slow(pat, pi, text, ti, case_mode)
}

// pkg/walk/glob/match.blood:109
pub fn glob_at_brace_variants(
    mut variants: &[String],
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
) -> bool {
    for i in 0..(variants).len() {
        if glob_at_plain(((variants)[i]).as_bytes(), 0usize, text, ti, case_mode) {
            return true;
        };
    }
    false
}

// pkg/walk/glob/match.blood:116
pub fn glob_at_braces_slow(
    mut pat: &str,
    mut pi: usize,
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
) -> bool {
    let mut sub: String = (&(pat)[pi..(*pat).len()]).to_owned();
    let mut variants: Vec<String> = expand_braces(&(sub));
    glob_at_brace_variants(&((variants).as_slice()), text, ti, case_mode)
}

// pkg/walk/glob/match.blood:127
pub fn glob_match_braces(
    mut g: &Glob,
    mut pat: &str,
    mut outer_dir_only: bool,
    mut rel: &[u8],
    mut leaf: usize,
    mut kind: EntryKind,
    mut case_mode: CaseMode,
) -> bool {
    if (((*g).brace_variants).len() > 0usize) && ((*g).brace_pattern == (*g).pattern) {
        return glob_match_braces_variants(
            &(((*g).brace_variants).as_slice()),
            outer_dir_only,
            rel,
            leaf,
            kind,
            case_mode,
        );
    };
    let mut expanded: Vec<String> = expand_braces(pat);
    glob_match_braces_variants(
        &((expanded).as_slice()),
        outer_dir_only,
        rel,
        leaf,
        kind,
        case_mode,
    )
}

// pkg/walk/glob/match.blood:138
pub fn glob_match_braces_variants(
    mut variants: &[String],
    mut outer_dir_only: bool,
    mut rel: &[u8],
    mut leaf: usize,
    mut kind: EntryKind,
    mut case_mode: CaseMode,
) -> bool {
    for i in 0..(variants).len() {
        let v = &variants[i];
        let mut lo: usize = 0usize;
        let mut hi: usize = v.len();
        let mut dir_only: bool = outer_dir_only;
        if !(outer_dir_only) && (hi > lo) && ((v).as_bytes()[(hi - 1usize)] == b'/') {
            dir_only = true;
            hi = (hi - 1usize);
        };
        if dir_only && !(matches!(kind, EntryKind::Dir)) {
            continue;
        };
        let mut lead: bool = ((hi > lo) && ((v).as_bytes()[lo] == b'/'));
        if lead {
            lo = (lo + 1usize);
        };
        if ((hi <= lo) || trailing_bs_odd((v).as_bytes(), lo, hi)) {
            continue;
        };
        let mut anchored: bool = (lead || has_byte_range((v).as_bytes(), lo, hi, 47u8));
        let mut start: usize = if anchored { 0usize } else { leaf };
        if glob_at_plain((&(v)[lo..hi]).as_bytes(), 0usize, rel, start, case_mode) {
            return true;
        };
    }
    false
}

// pkg/walk/glob/match.blood:166
#[inline]
pub fn leaf_seg_fast(
    mut pat: &[u8],
    mut ps: usize,
    mut pe: usize,
    mut text: &[u8],
    mut ts: usize,
    mut te: usize,
    mut case_mode: CaseMode,
) -> bool {
    leaf_seg_fast_impl(pat, ps, pe, text, ts, te, case_mode, false)
}

// pkg/walk/glob/match.blood:171
pub fn leaf_seg_fast_impl(
    mut pat: &[u8],
    mut ps: usize,
    mut pe: usize,
    mut text: &[u8],
    mut ts: usize,
    mut te: usize,
    mut case_mode: CaseMode,
    mut allow_slash: bool,
) -> bool {
    if let CaseMode::Insensitive = (case_mode) {
        return seg_match_impl(
            pat,
            ps,
            pe,
            text,
            ts,
            te,
            CaseMode::Insensitive,
            allow_slash,
        );
    };
    let mut plen: usize = (pe - ps);
    let mut tlen: usize = (te - ts);
    if (plen == 0usize) {
        return (tlen == 0usize);
    };
    let mut first: u8 = (pat)[ps];
    if (first == 42u8) {
        let mut s: usize = (ps + 1usize);
        while (s < pe) && ((pat)[s] == 42u8) {
            s = (s + 1usize);
        }
        if (s >= pe) {
            return true;
        };
        let mut pi2: usize = pe;
        let mut ti2: usize = te;
        while (pi2 > s) {
            let mut pb: u8 = (pat)[(pi2 - 1usize)];
            if (pb == 92u8) {
                return seg_match_impl(pat, ps, pe, text, ts, te, CaseMode::Sensitive, allow_slash);
            };
            if ((((pb == 42u8) || (pb == 63u8)) || (pb == 91u8)) || (pb == 93u8)) {
                return seg_match_impl(
                    pat,
                    ps,
                    pi2,
                    text,
                    ts,
                    ti2,
                    CaseMode::Sensitive,
                    allow_slash,
                );
            };
            if ((ti2 <= ts) || ((text)[(ti2 - 1usize)] != pb)) {
                return false;
            };
            pi2 = (pi2 - 1usize);
            ti2 = (ti2 - 1usize);
        }
        return true;
    };
    if (first != 63u8) && (first != 91u8) && (first != 92u8) {
        if ((tlen == 0usize) || ((text)[ts] != first)) {
            return false;
        };
    };
    let mut last: u8 = (pat)[(pe - 1usize)];
    if (last != 42u8) && (last != 63u8) && (last != 93u8) && (last != 92u8) {
        if ((tlen == 0usize) || ((text)[(te - 1usize)] != last)) {
            return false;
        };
    };
    seg_match_impl(pat, ps, pe, text, ts, te, CaseMode::Sensitive, allow_slash)
}

// pkg/walk/glob/match.blood:212
#[inline]
pub fn strip_globstar_prefix(mut pat: &str) -> usize {
    let mut off: usize = 0usize;
    while ((off + 3usize) <= (*pat).len())
        && ((pat).as_bytes()[off] == 42u8)
        && ((pat).as_bytes()[(off + 1usize)] == 42u8)
        && ((pat).as_bytes()[(off + 2usize)] == b'/')
    {
        off = (off + 3usize);
    }
    off
}

// pkg/walk/glob/match.blood:227
pub fn glob_at_plain(
    mut pat: &[u8],
    mut pi: usize,
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
) -> bool {
    let mut fold: bool = matches!(case_mode, CaseMode::Insensitive);
    let mut ps: usize = pi;
    let mut ts: usize = ti;
    let mut pn: usize = pat.len();
    let mut tn: usize = text.len();
    if !(fold) && (ps < pn) {
        let mut fb: u8 = (pat)[ps];
        if (fb != 42u8) && (fb != 63u8) && (fb != 91u8) && (fb != 92u8) && (fb != 47u8) {
            if ((ts >= tn) || ((text)[ts] != fb)) {
                return false;
            };
        };
        let mut lb: u8 = (pat)[(pn - 1usize)];
        if (lb != 42u8) && (lb != 63u8) && (lb != 93u8) && (lb != 92u8) && (lb != 47u8) {
            if ((ts >= tn) || ((text)[(tn - 1usize)] != lb)) {
                return false;
            };
        };
    };
    if ((ps + 3usize) <= pn)
        && ((pat)[ps] == 42u8)
        && ((pat)[(ps + 1usize)] == 42u8)
        && ((pat)[(ps + 2usize)] == 47u8)
    {
        let mut gs: usize = (ps + 3usize);
        while ((gs + 3usize) <= pn)
            && ((pat)[gs] == 42u8)
            && ((pat)[(gs + 1usize)] == 42u8)
            && ((pat)[(gs + 2usize)] == 47u8)
        {
            gs = (gs + 3usize);
        }
        if !(has_byte_range(pat, gs, pn, 47u8)) {
            let mut leaf: usize = leaf_start_bytes(text, ts);
            if !(fold) {
                return leaf_seg_fast(pat, gs, pn, text, leaf, tn, CaseMode::Sensitive);
            };
            return seg_match(pat, gs, pn, text, leaf, tn, CaseMode::Insensitive);
        };
        if (pn >= (gs + 4usize))
            && ((pat)[(pn - 3usize)] == 47u8)
            && ((pat)[(pn - 2usize)] == 42u8)
            && ((pat)[(pn - 1usize)] == 42u8)
            && ((pat)[gs] != 47u8)
            && ((pat)[(pn - 4usize)] != 47u8)
            && is_path_lit_range(pat, gs, (pn - 3usize))
        {
            let mut leaf: usize = leaf_start_bytes(text, ts);
            return ((leaf > ts)
                && has_seg_seq_in(
                    std_path_PathFlavor::Posix,
                    text,
                    ts,
                    (leaf - 1usize),
                    pat,
                    gs,
                    ((pn - 3usize) - gs),
                    (pat)[(pn - 4usize)],
                    case_mode,
                ));
        };
    };
    let mut star_pat: usize = (pn + 1usize);
    let mut star_text: usize = 0usize;
    {
        loop {
            let mut pe: usize = pat_seg_end(pat, ps);
            let mut te: usize = seg_end_bytes(text, ts);
            let mut seg_pe: usize = if (pe < pn) && trailing_bs_odd(pat, ps, pe) {
                (pe - 1usize)
            } else {
                pe
            };
            let mut globstar: bool =
                ((((pe - ps) == 2usize) && ((pat)[ps] == 42u8)) && ((pat)[(ps + 1usize)] == 42u8));
            if (ps >= pn) {
                if (ts >= tn) {
                    return true;
                };
            } else if globstar {
                if (pe >= pn) {
                    return true;
                };
                star_pat = (pe + 1usize);
                star_text = ts;
                ps = star_pat;
                continue;
            } else if ((pe >= pn) == (te >= tn))
                && (if !(fold) {
                    leaf_seg_fast(pat, ps, seg_pe, text, ts, te, CaseMode::Sensitive)
                } else {
                    seg_match(pat, ps, seg_pe, text, ts, te, CaseMode::Insensitive)
                })
            {
                if (pe >= pn) && (te >= tn) {
                    return true;
                };
                if (pe < pn) && (te < tn) {
                    ps = (pe + 1usize);
                    ts = (te + 1usize);
                    continue;
                };
            };
            if (star_pat > pn) {
                return false;
            };
            let mut se: usize = seg_end_bytes(text, star_text);
            if (se >= tn) {
                return false;
            };
            star_text = (se + 1usize);
            ps = star_pat;
            ts = star_text;
        }
    }
}

// pkg/walk/glob/match.blood:299
pub fn match_ancestor_anchored(
    mut pat: &[u8],
    mut prefix: &[u8],
    mut rel: &[u8],
    mut case_mode: CaseMode,
) -> bool {
    let mut joined: Bytes = Vec::<u8>::new();
    match_ancestor_anchored_into(pat, prefix, rel, case_mode, &mut (joined))
}

// pkg/walk/glob/match.blood:308
pub fn match_ancestor_anchored_into(
    mut pat: &[u8],
    mut prefix: &[u8],
    mut rel: &[u8],
    mut case_mode: CaseMode,
    mut joined: &mut Bytes,
) -> bool {
    let mut pe: usize = pat_seg_end(pat, 0usize);
    let mut is_gs: bool = (((pe == 2usize) && ((pat)[0usize] == 42u8)) && ((pat)[1usize] == 42u8));
    if !(is_gs) {
        if (pe >= pat.len()) {
            return false;
        };
        let mut seg_pe: usize = if trailing_bs_odd(pat, 0usize, pe) {
            (pe - 1usize)
        } else {
            pe
        };
        let mut pre_end: usize = seg_end_bytes(prefix, 0usize);
        if !(leaf_seg_fast(pat, 0usize, seg_pe, prefix, 0usize, pre_end, case_mode)) {
            return false;
        };
    };
    let mut need: usize = ((prefix.len() + 1usize) + rel.len());
    (*joined).clear();
    if ((*joined).capacity() < need) {
        let mut cap: usize = if (need > 256usize) { need } else { 256usize };
        (*joined).reserve(cap);
    };
    (*joined).extend_from_slice(prefix);
    (*joined).push(47u8);
    (*joined).extend_from_slice(rel);
    glob_at_plain(pat, 0usize, &((*joined).as_slice()), 0usize, case_mode)
}

// pkg/walk/glob/match.blood:336
pub fn expand_braces(mut pat: &str) -> Vec<String> {
    if !(has_byte_from((pat).as_bytes(), 0usize, 123u8)) {
        return vec![(pat).to_owned()];
    };
    let mut cur: Vec<String> = vec![(pat).to_owned()];
    let mut cur_bytes: usize = (*pat).len();
    let mut pass: usize = 0usize;
    while (pass < MAX_BRACE_PASSES) {
        pass = (pass + 1usize);
        let mut next: Vec<String> = Vec::<String>::new();
        let mut next_bytes: usize = 0usize;
        let mut left_bytes: usize = cur_bytes;
        let mut expanded: bool = false;
        let mut capped: bool = false;
        let mut may_have_more: bool = false;
        let mut n: usize = (cur).len();
        for idx in 0..n {
            let mut item: String = (cur)[idx].clone();
            left_bytes = (left_bytes - item.len());
            if capped {
                (next).push((item).to_owned());
                next_bytes = (next_bytes + item.len());
                continue;
            };
            match find_brace_group(&(item)) {
                None => {
                    (next).push((item).to_owned());
                    next_bytes = (next_bytes + item.len());
                }
                Some(span) => {
                    let (open, close) = span;
                    let mut alts: Vec<String> = split_brace_alts(&(item), (open + 1usize), close);
                    let mut rem: usize = ((n - idx) - 1usize);
                    let mut frame: usize = (open + ((item.len() - close) - 1usize));
                    let mut grow: usize = 0usize;
                    for a in 0..(alts).len() {
                        grow = ((grow + frame) + ((alts)[a]).len());
                    }
                    if ((((alts).len() == 0)
                        || ((((next).len() + (alts).len()) + rem) > MAX_BRACE_VARIANTS))
                        || (((next_bytes + grow) + left_bytes) > MAX_BRACE_BYTES))
                    {
                        if ((alts).len() > 0) {
                            capped = true;
                        };
                        (next).push((item).to_owned());
                        next_bytes = (next_bytes + item.len());
                    } else {
                        next_bytes = (next_bytes + grow);
                        let mut prefix: String = (item)[0..open].to_owned();
                        let mut suffix: String = (item)[(close + 1usize)..item.len()].to_owned();
                        if !(may_have_more)
                            && (has_byte_from((prefix).as_bytes(), 0usize, 123u8)
                                || has_byte_from((suffix).as_bytes(), 0usize, 123u8))
                        {
                            may_have_more = true;
                        };
                        for a in 0..(alts).len() {
                            let mut alt: String = (alts)[a].clone();
                            if !(may_have_more) && has_byte_from((alt).as_bytes(), 0usize, 123u8) {
                                may_have_more = true;
                            };
                            let mut blen: usize = ((prefix.len() + alt.len()) + suffix.len());
                            let mut built: String = if (blen <= 23usize) {
                                "".to_owned()
                            } else {
                                String::with_capacity(blen)
                            };
                            (built).push_str(&(prefix));
                            (built).push_str(&(alt));
                            (built).push_str(&(suffix));
                            (next).push(built.to_owned());
                        }
                        expanded = true;
                    };
                }
            };
        }
        cur = next.clone();
        cur_bytes = next_bytes;
        if ((!(expanded) || capped) || !(may_have_more)) {
            break;
        };
    }
    cur.clone()
}

// pkg/walk/glob/match.blood:407
#[inline]
pub fn has_byte_range(mut s: &[u8], mut lo: usize, mut hi: usize, mut needle: u8) -> bool {
    if ((lo >= hi) || (hi > s.len())) {
        return false;
    };
    if ((hi - lo) <= 24usize) {
        for i in lo..hi {
            if ((s)[i] == needle) {
                return true;
            };
        }
        return false;
    };
    (std_bytes_find_byte(&(s), lo, hi, needle) < hi)
}

// pkg/walk/glob/match.blood:418
#[inline]
pub fn has_byte_from(mut s: &[u8], mut from: usize, mut needle: u8) -> bool {
    has_byte_range(s, from, s.len(), needle)
}

// pkg/walk/glob/match.blood:423
pub const BRACE_META_LO: [u8; 16] = [
    0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8, 4u8, 8u8, 16u8, 0u8, 2u8,
];

// pkg/walk/glob/match.blood:424
pub const BRACE_META_HI: [u8; 16] = [
    0u8, 0u8, 3u8, 2u8, 0u8, 12u8, 0u8, 20u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
];

// pkg/walk/glob/match.blood:427
pub fn ext_brace_budget_ok(
    mut pb: &[u8],
    mut open: usize,
    mut alo: usize,
    mut body_hi: usize,
) -> bool {
    let mut alts: usize = 0usize;
    let mut bytes: usize = 0usize;
    let mut st: usize = alo;
    let mut j: usize = alo;
    while (j <= body_hi) {
        if ((j == body_hi) || ((pb)[j] == 44u8)) {
            let mut alen: usize = (j - st);
            if (alen > 0usize) {
                alts += 1usize;
                if ((((alts > MAX_BRACE_VARIANTS) || (open > MAX_BRACE_BYTES))
                    || (alen > (MAX_BRACE_BYTES - open)))
                    || (bytes > ((MAX_BRACE_BYTES - open) - alen)))
                {
                    return false;
                };
                bytes += (open + alen);
            };
            st = (j + 1usize);
        };
        j += 1usize;
    }
    (alts > 0usize)
}

// pkg/walk/glob/match.blood:447
pub fn try_ext_brace_match(
    mut pat: &str,
    mut pi: usize,
    mut text: &[u8],
    mut ti: usize,
    mut case_mode: CaseMode,
    mut text_is_leaf: bool,
) -> Option<bool> {
    let mut pb: &[u8] = (pat).as_bytes();
    let mut pn: usize = pb.len();
    if (((pn < (pi + 4usize)) || ((pb)[pi] != 42u8)) || ((pb)[(pn - 1usize)] != 125u8)) {
        return None;
    };
    let mut s: usize = (pi + 1usize);
    let mut body_hi: usize = (pn - 1usize);
    while (s < pn) && ((pb)[s] == 42u8) {
        s += 1usize;
    }
    let mut open: usize =
        std_bytes_find_stop_nibble(&(pb), s, body_hi, BRACE_META_LO, BRACE_META_HI);
    if ((open >= body_hi) || ((pb)[open] != 123u8)) {
        return None;
    };
    let mut alo: usize = (open + 1usize);
    if ((alo >= body_hi)
        || (std_bytes_find_stop_nibble(&(pb), alo, body_hi, BRACE_META_LO, BRACE_META_HI)
            < body_hi))
    {
        return None;
    };
    let mut budget_ok: bool =
        (((((body_hi - alo) + 1usize) >> 1usize) <= MAX_BRACE_VARIANTS) && (open <= 250usize));
    if !(budget_ok) && !(ext_brace_budget_ok(pb, open, alo, body_hi)) {
        return None;
    };
    let mut pre_len: usize = (open - s);
    let mut tlen: usize = (text.len() - ti);
    let mut fold: bool = matches!(case_mode, CaseMode::Insensitive);
    if (tlen > pre_len) && ((text)[(text.len() - 1usize)] != 44u8) {
        let mut last: u8 = (text)[(text.len() - 1usize)];
        let mut pos: usize = alo;
        while (pos < body_hi) {
            let mut hit: usize = find_byte_ci(pb, pos, body_hi, last, fold);
            if (hit >= body_hi) {
                break;
            };
            let mut end: usize = (hit + 1usize);
            if ((end == body_hi) || ((pb)[end] == 44u8)) {
                let mut st: usize = hit;
                while (st > alo) && ((pb)[(st - 1usize)] != 44u8) {
                    st -= 1usize;
                }
                let mut alen: usize = (end - st);
                let mut need: usize = (pre_len + alen);
                if (tlen >= need) {
                    let mut matched: bool = if !(fold) {
                        (((alen == 1usize)
                            || std_bytes_eq(
                                &(&(pb)[st..end]),
                                &(&(text)[(text.len() - alen)..text.len()]),
                            ))
                            && ((pre_len == 0usize)
                                || (if (pre_len == 1usize) {
                                    ((pb)[s] == (text)[(text.len() - need)])
                                } else {
                                    std_bytes_eq(
                                        &(&(pb)[s..open]),
                                        &(&(text)[(text.len() - need)..(text.len() - alen)]),
                                    )
                                })))
                    } else {
                        (bytes_eq_ci(pb, st, text, (text.len() - alen), alen)
                            && bytes_eq_ci(pb, s, text, (text.len() - need), pre_len))
                    };
                    if matched {
                        return Some((text_is_leaf || !(has_byte_from(text, ti, 47u8))));
                    };
                };
            };
            pos = end;
        }
    };
    if budget_ok
        && !('done: {
            for k in alo..body_hi {
                if ((pb)[k] != 44u8) {
                    break 'done true;
                };
            }
            { false }
        })
    {
        return None;
    };
    Some(false)
}

// pkg/walk/glob/match.blood:489
#[inline]
pub fn bytes_eq_exact(
    mut a: &str,
    mut ai: usize,
    mut b: &[u8],
    mut bi: usize,
    mut len: usize,
) -> bool {
    if (len == 0usize) {
        return true;
    };
    if (((a).as_bytes()[ai] != (b)[bi])
        || ((a).as_bytes()[((ai + len) - 1usize)] != (b)[((bi + len) - 1usize)]))
    {
        return false;
    };
    if (len <= 2usize) {
        return true;
    };
    let mut ab: &[u8] = (a).as_bytes();
    std_bytes_eq(&(&(ab)[ai..(ai + len)]), &(&(b)[bi..(bi + len)]))
}

// pkg/walk/glob/match.blood:500
pub fn bytes_eq_ci(
    mut a: &[u8],
    mut ai: usize,
    mut b: &[u8],
    mut bi: usize,
    mut len: usize,
) -> bool {
    if (len >= 16usize) {
        let mut i: usize = 0usize;
        let mut lim: usize = (len - 16usize);
        {
            loop {
                let mut va: Lane<16> = Lane::<16>::load(a, (ai + i)).lower();
                let mut vb: Lane<16> = Lane::<16>::load(b, (bi + i)).lower();
                if (((va).nev(vb)).bitmask() != 0u32) {
                    return false;
                };
                if (i == lim) {
                    return true;
                };
                i = if ((i + 16usize) <= lim) {
                    (i + 16usize)
                } else {
                    lim
                };
            }
        };
    };
    for i in 0usize..len {
        if !(byte_eq((b)[(bi + i)], (a)[(ai + i)], CaseMode::Insensitive)) {
            return false;
        };
    }
    true
}

// pkg/walk/glob/match.blood:517
pub fn find_brace_group(mut s: &str) -> Option<(usize, usize)> {
    let mut i: usize = 0usize;
    while (i < (*s).len()) {
        let mut b: u8 = (s).as_bytes()[i];
        if (b == b'\\') {
            i = if ((i + 2usize) <= (*s).len()) {
                (i + 2usize)
            } else {
                (*s).len()
            };
            continue;
        };
        if (b == b'[') {
            i = skip_class((s).as_bytes(), i, (*s).len());
            continue;
        };
        if (b == b'{') {
            let mut depth: usize = 1usize;
            let mut j: usize = (i + 1usize);
            let mut seg_lo: usize = j;
            let mut non_empty: bool = false;
            while (j < (*s).len()) && (depth > 0) {
                let mut c: u8 = (s).as_bytes()[j];
                if (c == b'\\') {
                    j = if ((j + 2usize) <= (*s).len()) {
                        (j + 2usize)
                    } else {
                        (*s).len()
                    };
                    continue;
                };
                if (c == b'[') {
                    j = skip_class((s).as_bytes(), j, (*s).len());
                    continue;
                };
                if (c == b'{') {
                    depth = (depth + 1usize);
                } else if (c == b'}') {
                    depth = (depth - 1usize);
                    if (depth == 0) {
                        if (j > seg_lo) {
                            non_empty = true;
                        };
                        if non_empty {
                            return Some((i, j));
                        };
                        break;
                    };
                } else if (c == 44u8) && (depth == 1usize) {
                    if (j > seg_lo) {
                        non_empty = true;
                    };
                    seg_lo = (j + 1usize);
                };
                j = (j + 1usize);
            }
        };
        i = (i + 1usize);
    }
    None
}

// pkg/walk/glob/match.blood:567
pub fn split_brace_alts(mut s: &str, mut lo: usize, mut hi: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::<String>::new();
    let mut depth: usize = 0usize;
    let mut start: usize = lo;
    let mut i: usize = lo;
    while (i < hi) {
        let mut b: u8 = (s).as_bytes()[i];
        if (b == b'\\') {
            i = if ((i + 2usize) <= hi) {
                (i + 2usize)
            } else {
                hi
            };
            continue;
        };
        if (b == b'[') {
            i = skip_class((s).as_bytes(), i, hi);
            continue;
        };
        if (b == b'{') {
            depth = (depth + 1usize);
        } else if (b == b'}') && (depth > 0) {
            depth = (depth - 1usize);
        } else if (b == 44u8) && (depth == 0) {
            if (i > start) {
                (out).push((&(s)[start..i]).to_owned());
            };
            start = (i + 1usize);
        };
        i = (i + 1usize);
    }
    if (hi > start) {
        (out).push((&(s)[start..hi]).to_owned());
    };
    out.clone()
}
