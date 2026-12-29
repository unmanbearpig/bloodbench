// Ported from apps/bgrep/alt.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/alt.blood:8
pub fn in_set(mut set: &[u8], mut b: u8) -> bool {
    for i in 0..set.len() {
        if ((set)[i] == b) {
            return true;
        };
    }
    false
}

// apps/bgrep/alt.blood:13
pub fn push_unique(mut vals: &mut Vec<u8>, mut b: u8) -> () {
    if !(in_set(&((*vals).as_slice()), b)) {
        (*vals).push(b);
    };
}

// apps/bgrep/alt.blood:18
#[inline]
pub fn improves(mut cand: usize, mut best: Option<usize>) -> bool {
    if let Some(cur) = (best) {
        (cand < cur)
    } else {
        true
    }
}

// apps/bgrep/alt.blood:24
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AltSpan {
    pub lo: u8,
    pub span: u8,
    pub fold_mask: u8,
    pub weight: usize,
}

// apps/bgrep/alt.blood:28
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SetRange {
    pub set_col: usize,
    pub rng_col: usize,
    pub has_rng2: bool,
    pub rng2_col: usize,
    pub max_col: usize,
    pub sa: [u8; 5],
    pub lo: u8,
    pub span: u8,
    pub lo2: u8,
    pub span2: u8,
}

// apps/bgrep/alt.blood:36
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PairSet {
    pub c0: usize,
    pub c1: usize,
    pub c2: usize,
    pub c3: usize,
    pub max_col: usize,
    pub sa: [u8; 8],
    pub n_set: u8,
    pub lo: u8,
    pub span: u8,
    pub has_fast: bool,
    pub pa: [u8; 8],
    pub pb: [u8; 8],
    pub pc: [u8; 8],
    pub pd: [u8; 8],
    pub fm0: u8,
    pub fm1: u8,
    pub has_pair: bool,
    pub has_trip: bool,
}

// apps/bgrep/alt.blood:44
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SmallPair {
    pub c0: usize,
    pub c1: usize,
    pub c2: usize,
    pub a0: u8,
    pub b0: u8,
    pub d0: u8,
    pub a1: u8,
    pub b1: u8,
    pub d1: u8,
    pub a2: u8,
    pub b2: u8,
    pub d2: u8,
    pub fm0: u8,
    pub fm1: u8,
    pub two: bool,
    pub has_c2: bool,
}

// apps/bgrep/alt.blood:57
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AltCommonPair {
    pub k1: usize,
    pub k2: usize,
    pub c1: u8,
    pub c2: u8,
    pub c1_rare: bool,
}

// apps/bgrep/alt.blood:69
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SmallQuad {
    pub c0: usize,
    pub c1: usize,
    pub c2: usize,
    pub a0: u8,
    pub b0: u8,
    pub d0: u8,
    pub a1: u8,
    pub b1: u8,
    pub d1: u8,
    pub a2: u8,
    pub b2: u8,
    pub d2: u8,
    pub a3: u8,
    pub b3: u8,
    pub d3: u8,
    pub has_c2: bool,
    pub rare_c0: bool,
}

// apps/bgrep/alt.blood:79
#[derive(Clone, Debug, PartialEq)]
pub struct AltPlan {
    pub needles: Vec<Vec<u8>>,
    pub fold: bool,
    pub min_len: usize,
    pub slot: Vec<u8>,
    pub set: Vec<u8>,
    pub by_first_off: Vec<u32>,
    pub by_first_idx: Vec<u32>,
    pub common_pair: Option<AltCommonPair>,
    pub small_pair: Option<SmallPair>,
    pub small_quad: Option<SmallQuad>,
    pub teddy: Option<rx_Teddy>,
    pub wide: Option<rx_AhoCorasick>,
    pub set_range: Option<SetRange>,
    pub set_range_alt: Option<SetRange>,
    pub pair_set: Option<PairSet>,
    pub range0: Option<AltSpan>,
    pub range1: Option<AltSpan>,
    pub col1: usize,
    pub each: bool,
}

// apps/bgrep/alt.blood:98
pub fn AltPlan_build(mut needles: &Vec<Vec<u8>>, mut fold: bool) -> AltPlan {
    let mut set: Vec<u8> = Vec::<u8>::new();
    let mut slot: Vec<u8> = vec![0u8; 256];
    let mut min_len_opt: Option<usize> = None;
    let mut non_empty: usize = 0;
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        non_empty = (non_empty + 1);
        if improves(h.len(), min_len_opt) {
            min_len_opt = Some(h.len());
        };
        let mut first: u8 = if fold {
            std_text_ascii_lower((h)[0])
        } else {
            (h)[0]
        };
        push_unique(&mut (set), first);
        let mut mark: u8 = if (i < 254) { ((i + 1) as u8) } else { 255u8 };
        (slot)[(first as usize)] = if ((slot)[(first as usize)] == 0) {
            mark
        } else {
            255u8
        };
        if fold {
            let mut other: u8 = unfold_byte(first);
            if (other != first) {
                push_unique(&mut (set), other);
                (slot)[(other as usize)] = if ((slot)[(other as usize)] == 0) {
                    mark
                } else {
                    255u8
                };
            };
        };
    }
    let mut min_len: usize = if let Some(n) = (min_len_opt) { n } else { 0 };
    let (by_first_off, by_first_idx) = build_first_byte_csr(&(*needles), fold);
    let mut common_pair: Option<AltCommonPair> =
        best_common_pair(&(*needles), min_len, fold, non_empty);
    let mut small_pair: Option<SmallPair> =
        if (non_empty >= 2) && (non_empty <= 3) && ((set).len() > 0) {
            best_small_pair(
                &(*needles),
                min_len,
                fold,
                non_empty,
                !(matches!(common_pair, None)),
            )
        } else {
            None
        };
    let mut small_quad: Option<SmallQuad> =
        if !(fold) && (non_empty == 4usize) && ((set).len() > 0usize) {
            best_small_quad(&(*needles), min_len, non_empty)
        } else {
            None
        };
    let mut each: bool = ((non_empty <= 3) && (matches!(small_pair, None)));
    let mut teddy: Option<rx_Teddy> = None;
    let mut set_range: Option<SetRange> = None;
    let mut set_range_alt: Option<SetRange> = None;
    let mut pair_set: Option<PairSet> = None;
    let mut range0: Option<AltSpan> = None;
    let mut range1: Option<AltSpan> = None;
    let mut col1: usize = 0;
    if (non_empty > 3) && ((set).len() > 0) {
        set_range = best_set_range(&(*needles), min_len, fold, None);
        match set_range {
            Some(first_sr) => {
                set_range_alt = best_set_range(&(*needles), min_len, fold, Some(first_sr.set_col))
            }
            None => {
                pair_set = best_pair_set(&(*needles), min_len, fold);
            }
        };
        teddy = build_regex_teddy(&(*needles), fold, non_empty);
        range0 = alt_span_col(&(*needles), 0, fold, 3);
        if (matches!(range0, Some(_))) && (min_len >= 2) {
            let mut cap: usize = if (min_len < 8) { min_len } else { 8 };
            let mut best_w: Option<usize> = None;
            for c in 1..cap {
                if let Some(sp) = (alt_span_col(&(*needles), c, fold, 1))
                    && improves(sp.weight, best_w)
                {
                    best_w = Some(sp.weight);
                    range1 = Some(sp);
                    col1 = c;
                };
            }
        };
    };
    let mut wide: Option<rx_AhoCorasick> = if (non_empty > 64) {
        build_wide(&(*needles), fold)
    } else {
        None
    };
    AltPlan {
        needles: (*needles).clone(),
        fold: fold,
        min_len: min_len,
        slot: slot.clone(),
        set: set.clone(),
        by_first_off: by_first_off.clone(),
        by_first_idx: by_first_idx.clone(),
        common_pair: common_pair,
        small_pair: small_pair,
        small_quad: small_quad,
        teddy: teddy.clone(),
        wide: wide.clone(),
        set_range: set_range,
        set_range_alt: set_range_alt,
        pair_set: pair_set,
        range0: range0,
        range1: range1,
        col1: col1,
        each: each,
    }
}

// apps/bgrep/alt.blood:165
pub fn best_common_pair(
    mut needles: &Vec<Vec<u8>>,
    mut min_len: usize,
    mut fold: bool,
    mut non_empty: usize,
) -> Option<AltCommonPair> {
    if ((((fold || (min_len < 2)) || (non_empty < 2)) || (non_empty > 16))
        || (non_empty != (*needles).len()))
    {
        return None;
    };
    let mut h0: &[u8] = ((*needles)[0]).as_slice();
    let mut k1: usize = 0;
    let mut c1: u8 = 0u8;
    let mut f1: Option<usize> = None;
    let mut k2: usize = 0;
    let mut c2: u8 = 0u8;
    let mut f2: Option<usize> = None;
    for c in 0..min_len {
        let mut b: u8 = (h0)[c];
        let mut shared: bool = 'done: {
            for i in 1..(*needles).len() {
                if ((((*needles)[i]).as_slice())[c] != b) {
                    break 'done false;
                };
            }
            { true }
        };
        if !(shared) {
            continue;
        };
        let mut f: usize = ((rx_BYTE_FREQ)[(b as usize)] as usize);
        if improves(f, f1) {
            if let Some(_) = (f1) {
                k2 = k1;
                c2 = c1;
                f2 = f1;
            };
            k1 = c;
            c1 = b;
            f1 = Some(f);
        } else if improves(f, f2) {
            k2 = c;
            c2 = b;
            f2 = Some(f);
        };
    }
    if let Some(v1) = (f1)
        && let Some(v2) = (f2)
        && ((v1 * v2) <= 65536usize)
    {
        Some(AltCommonPair {
            k1: k1,
            k2: k2,
            c1: c1,
            c2: c2,
            c1_rare: (v1 <= 64usize),
        })
    } else {
        None
    }
}

// apps/bgrep/alt.blood:193
pub fn alt_next_dispatch(
    mut data: &[u8],
    mut p: usize,
    mut plan: &AltPlan,
    mut word: bool,
    mut mode: &mut u8,
    mut fp_streak: &mut usize,
) -> Option<Submatch> {
    if let Some(_) = ((*plan).wide.clone()) {
        return alt_next_wide(data, p, &(*plan), word);
    };
    if ((*mode) != 3u8)
        && let Some(cp) = (*plan).common_pair.clone()
    {
        return alt_next_common_pair(data, p, cp, &(*plan), word, &mut (*mode), &mut (*fp_streak));
    };
    if let Some(sp) = ((*plan).small_pair) {
        return alt_next_small_pair(data, p, sp, &(*plan), word);
    };
    if let Some(sq) = ((*plan).small_quad) {
        return alt_next_quad_exact(data, p, sq, &(*plan), word);
    };
    if let Some(td) = ((*plan).teddy.clone()) {
        return alt_next_teddy(data, p, &(td), &(*plan), word);
    };
    if ((*mode) == 0u8) {
        match (*plan).set_range {
            Some(sr) => {
                return alt_next_set_range(
                    data,
                    p,
                    sr,
                    &(*plan),
                    word,
                    &mut (*mode),
                    matches!((*plan).set_range_alt, Some(_)),
                    &mut (*fp_streak),
                );
            }
            None => match (*plan).pair_set {
                Some(ps) => {
                    return alt_next_pair_set(
                        data,
                        p,
                        ps,
                        &(*plan),
                        word,
                        &mut (*mode),
                        &mut (*fp_streak),
                    );
                }
                None => (*mode) = 2u8,
            },
        };
    };
    if ((*mode) == 1u8) {
        match (*plan).set_range_alt {
            Some(sr) => {
                return alt_next_set_range(
                    data,
                    p,
                    sr,
                    &(*plan),
                    word,
                    &mut (*mode),
                    false,
                    &mut (*fp_streak),
                );
            }
            None => (*mode) = 2u8,
        };
    };
    match (*plan).range0 {
        Some(r0) => match (*plan).range1 {
            Some(r1) => alt_next_range_pair(data, p, r0, r1, (*plan).col1, &(*plan), word),
            None => alt_next_range_one(data, p, r0, &(*plan), word),
        },
        None => alt_next(data, p, &(*plan), word),
    }
}

// apps/bgrep/alt.blood:229
pub fn alt_next_each(
    mut data: &[u8],
    mut cursor: usize,
    mut needles: &Vec<Vec<u8>>,
    mut cached: &mut Vec<usize>,
    mut fold: bool,
    mut word: bool,
) -> Option<Submatch> {
    let mut best: usize = data.len();
    let mut width: usize = 0;
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        let mut at: usize = (*cached)[i];
        if ((at == NO_POS) || (at < cursor)) {
            let mut from: usize = cursor;
            at = data.len();
            while (from < data.len()) {
                let mut cand: usize = find_lit(data, from, data.len(), h, fold);
                if (cand >= data.len()) {
                    break;
                };
                if (!(word) || word_ok(data, cand, (cand + h.len()))) {
                    at = cand;
                    break;
                };
                from = (cand + 1);
            }
            (*cached)[i] = at;
        };
        if (at < best) {
            best = at;
            width = h.len();
        };
    }
    if (best >= data.len()) {
        None
    } else {
        Some(Submatch {
            start: best,
            end: (best + width),
        })
    }
}

// apps/bgrep/alt.blood:252
pub fn drive_alternation_plan<S: MatchSink>(
    mut data: &[u8],
    mut plan: &AltPlan,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if (budget_spent(limit) || (((*plan).set).len() == 0)) {
        return ();
    };
    if let Some(cp) = ((*plan).common_pair) {
        drive_common_pair(data, cp, &(*plan), flags, limit, &mut (*sink));
        return ();
    };
    if !(flags.fold)
        && let Some(sq) = (*plan).small_quad.clone()
    {
        drive_small_quad(data, sq, &(*plan), flags, limit, &mut (*sink));
        return ();
    };
    if !((*plan).each) && (matches!((*plan).small_pair, None)) {
        if let Some(_ac) = ((*plan).wide.clone()) {
            let mut p: usize = 0;
            while (p < data.len()) {
                match alt_next_wide(data, p, &(*plan), flags.word) {
                    None => break,
                    Some(sm) => {
                        p = MatchSink::on_span(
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
        if let Some(td) = ((*plan).teddy.clone()) {
            let mut p: usize = 0;
            if !(flags.word) {
                while (p < data.len()) {
                    match rx_Teddy_find_at(&(td), data, p) {
                        None => break,
                        Some(mm) => {
                            p = MatchSink::on_span(
                                &mut (*sink),
                                data,
                                mm.lo,
                                mm.hi,
                                flags.spans,
                                limit,
                            );
                        }
                    };
                }
            } else {
                while (p < data.len()) {
                    match alt_next_teddy_word(data, p, &(td), &(*plan)) {
                        None => break,
                        Some(sm) => {
                            p = MatchSink::on_span(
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
            };
            return ();
        };
    };
    let mut cached: Vec<usize> = Vec::<usize>::new();
    if (*plan).each {
        for _i in 0..((*plan).needles).len() {
            (cached).push(NO_POS);
        }
    };
    let mut p: usize = 0;
    let mut mode: u8 = 0u8;
    let mut fp_streak: usize = 0;
    while (p < data.len()) {
        let mut found: Option<Submatch> = if (*plan).each {
            alt_next_each(
                data,
                p,
                &((*plan).needles),
                &mut (cached),
                (*plan).fold,
                flags.word,
            )
        } else {
            alt_next_dispatch(data, p, &(*plan), flags.word, &mut (mode), &mut (fp_streak))
        };
        match found {
            None => break,
            Some(sm) => {
                p = MatchSink::on_span(&mut (*sink), data, sm.start, sm.end, flags.spans, limit);
            }
        };
    }
}
