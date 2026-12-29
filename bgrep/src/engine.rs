// Ported from apps/bgrep/engine.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/engine.blood:6
#[derive(Clone, Debug, PartialEq)]
pub enum Engine {
    Literal {
        needle: Vec<u8>,
        fold: bool,
        fold_needle: Option<FoldNeedle>,
        probe: Option<LitScanProbe>,
        has_nl: bool,
    },
    Literals {
        plan: AltPlan,
        fold_needles: Vec<FoldNeedle>,
        has_empty: bool,
        probe: Option<LitScanProbe>,
        has_nl: bool,
        sk_teddy: Option<rx_Teddy>,
    },
    Regex {
        matcher: rx_Matcher,
        ascii_matcher: Option<rx_Matcher>,
        anchor: Option<AnchorWindow>,
        lit_anchor: Option<LitAnchor>,
        hints: Vec<Vec<u8>>,
        hint_plan: Option<AltPlan>,
        req_lits: Vec<Vec<u8>>,
        req_fold: bool,
        hint_fold: bool,
        slice: LineSlice,
        fold: bool,
        has_lazy: bool,
        whole_buf_ok: bool,
        non_ascii_req: bool,
        dot_pair: Option<DotPair>,
        class_pair: Option<ClassPair>,
        anchored_matcher: Option<rx_Matcher>,
        anchored_skip: usize,
        suffix_check: Option<SuffixCheck>,
        alt_req_plan: Option<AltPlan>,
        min_one: bool,
    },
    Pcre {
        matcher: rx_PcreMatcher,
        fold: bool,
    },
}

// apps/bgrep/engine.blood:40
pub fn make_literal_engine(mut needle: Vec<u8>, mut fold: bool, mut no_unicode: bool) -> Engine {
    let mut fold_needle: Option<FoldNeedle> =
        if fold && !(no_unicode) && needs_uni_fold(&((needle).as_slice())) {
            build_fold_needle(&((needle).as_slice()))
        } else {
            None
        };
    let mut nv: &[u8] = (needle).as_slice();
    let mut probe: Option<LitScanProbe> = Some(make_lit_probe(nv, fold));
    let mut has_nl: bool = (std_bytes_find_byte(&(nv), 0, nv.len(), NL) < nv.len());
    Engine::Literal {
        needle: needle.clone(),
        fold: fold,
        fold_needle: fold_needle.clone(),
        probe: probe,
        has_nl: has_nl,
    }
}

// apps/bgrep/engine.blood:52
pub fn make_literals_engine(
    mut needles: &Vec<Vec<u8>>,
    mut fold: bool,
    mut has_empty: bool,
    mut no_unicode: bool,
) -> Engine {
    let mut fold_needles: Vec<FoldNeedle> =
        if fold && !(no_unicode) && any_needs_uni_fold(&(*needles)) {
            build_fold_needles(&(*needles))
        } else {
            vec![]
        };
    let mut probe: Option<LitScanProbe> = if ((*needles).len() == 1) {
        Some(make_lit_probe(&(((*needles)[0]).as_slice()), fold))
    } else {
        None
    };
    let mut has_nl: bool = if ((*needles).len() == 1) {
        let mut n: &[u8] = ((*needles)[0]).as_slice();
        (std_bytes_find_byte(&(n), 0, n.len(), NL) < n.len())
    } else {
        false
    };
    let mut sk_teddy: Option<rx_Teddy> = if fold
        && !(no_unicode)
        && ((*needles).len() >= 2usize)
        && all_needles_ascii(&(*needles))
        && any_needs_uni_fold(&(*needles))
    {
        build_sk_teddy(&(*needles))
    } else {
        None
    };
    Engine::Literals {
        plan: AltPlan_build(&(*needles), fold),
        fold_needles: fold_needles.clone(),
        has_empty: has_empty,
        probe: probe,
        has_nl: has_nl,
        sk_teddy: sk_teddy.clone(),
    }
}

// apps/bgrep/engine.blood:76
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SuffixCheck {
    pub exact: bool,
    pub min_len: u8,
    pub n: u8,
    pub offs: [u8; 6],
    pub los: [u8; 6],
    pub his: [u8; 6],
}

// apps/bgrep/engine.blood:78
pub fn count_sk_bytes(mut nv: &[u8]) -> usize {
    let mut sk: usize = 0usize;
    for j in 0usize..nv.len() {
        let mut b: u8 = ((nv)[j] | 32u8);
        if ((b == b's') || (b == b'k')) {
            sk += 1usize;
        };
    }
    sk
}

// apps/bgrep/engine.blood:86
pub fn build_sk_teddy(mut needles: &Vec<Vec<u8>>) -> Option<rx_Teddy> {
    let mut total: usize = 0usize;
    for i in 0usize..(*needles).len() {
        let mut nv: &[u8] = ((*needles)[i]).as_slice();
        if (nv.len() == 0usize) {
            return None;
        };
        let mut sk: usize = count_sk_bytes(nv);
        if ((sk > 6usize) || ((total + (1usize << sk)) > 64usize)) {
            return None;
        };
        total += (1usize << sk);
    }
    if (total < 2usize) {
        return None;
    };
    let mut expanded: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(total);
    for i in 0usize..(*needles).len() {
        let mut nv: &[u8] = ((*needles)[i]).as_slice();
        let mut sk: usize = count_sk_bytes(nv);
        for mask in 0usize..(1usize << sk) {
            let mut out: Vec<u8> = Vec::<u8>::with_capacity((nv.len() + (sk * 2usize)));
            let mut bit: usize = 1usize;
            for j in 0usize..nv.len() {
                let mut b: u8 = (nv)[j];
                let mut lb: u8 = (b | 32u8);
                if (lb == b's') {
                    if ((mask & bit) != 0usize) {
                        (out).push(0xC5u8);
                        (out).push(0xBFu8);
                    } else {
                        (out).push(b's');
                    };
                    bit = (bit << 1usize);
                } else if (lb == b'k') {
                    if ((mask & bit) != 0usize) {
                        (out).push(0xE2u8);
                        (out).push(0x84u8);
                        (out).push(0xAAu8);
                    } else {
                        (out).push(b'k');
                    };
                    bit = (bit << 1usize);
                } else {
                    (out).push(b);
                };
            }
            (expanded).push(out.clone());
        }
    }
    rx_Teddy_from_vecs(&(expanded), true)
}

// apps/bgrep/engine.blood:119
pub fn is_quant_byte(mut b: u8) -> bool {
    ((((b == b'?') || (b == b'*')) || (b == b'+')) || (b == b'{'))
}

// apps/bgrep/engine.blood:121
pub fn is_class_range_special(mut b: u8) -> bool {
    ((((((b == b'\\') || (b == b'[')) || (b == b']')) || (b == b'-')) || (b == b'&'))
        || (b == b'~'))
}

// apps/bgrep/engine.blood:124
pub fn skip_char_class(mut pat: &str, mut open: usize) -> Option<usize> {
    let mut i: usize = (open + 1usize);
    if (i < (*pat).len()) && ((pat).as_bytes()[i] == b'^') {
        i += 1usize;
    };
    let mut depth: usize = 1usize;
    let mut first: bool = true;
    while (i < (*pat).len()) {
        let mut c: u8 = (pat).as_bytes()[i];
        if (c == b'\\') {
            i += if ((i + 1usize) < (*pat).len()) {
                2usize
            } else {
                1usize
            };
            first = false;
            continue;
        };
        if (c == b']') && !(first) {
            depth -= 1usize;
            i += 1usize;
            if (depth == 0usize) {
                return Some(i);
            };
            first = false;
            continue;
        };
        if (c == b'[') {
            if ((i + 1usize) < (*pat).len()) && ((pat).as_bytes()[(i + 1usize)] == b':') {
                let mut j: usize = (i + 2usize);
                if (j < (*pat).len()) && ((pat).as_bytes()[j] == b'^') {
                    j += 1usize;
                };
                while (j < (*pat).len()) {
                    let mut b: u8 = (pat).as_bytes()[j];
                    if ((((b == b':') || (b == b']')) || (b == b'[')) || (b == b'\n')) {
                        break;
                    };
                    j += 1usize;
                }
                if ((j + 1usize) < (*pat).len())
                    && ((pat).as_bytes()[j] == b':')
                    && ((pat).as_bytes()[(j + 1usize)] == b']')
                {
                    i = (j + 2usize);
                    first = false;
                    continue;
                };
            };
            depth += 1usize;
            first = true;
            i += 1usize;
            if (i < (*pat).len()) && ((pat).as_bytes()[i] == b'^') {
                i += 1usize;
            };
            continue;
        };
        first = false;
        i += 1usize;
    }
    None
}

// apps/bgrep/engine.blood:145
pub fn q_scan_flags(mut q: &str) -> u8 {
    let mut i: usize = 0usize;
    let mut depth: usize = 0usize;
    let mut flags: u8 = 0u8;
    while (i < (*q).len()) {
        let mut c: u8 = (q).as_bytes()[i];
        if (c == b'\\') {
            i += if ((i + 1usize) < (*q).len()) {
                2usize
            } else {
                1usize
            };
            continue;
        };
        if (c == b'[') {
            let Some(nx) = (skip_char_class(q, i)) else {
                return 3u8;
            };
            i = nx;
            continue;
        };
        if (c == b'(') {
            if ((i + 1usize) < (*q).len())
                && ((q).as_bytes()[(i + 1usize)] == b'?')
                && (((i + 2usize) >= (*q).len()) || ((q).as_bytes()[(i + 2usize)] != b':'))
            {
                flags = (flags | 2u8);
            };
            depth += 1usize;
        } else if (c == b')') {
            if (depth == 0usize) {
                return 3u8;
            };
            depth -= 1usize;
        } else if (c == b'|') && (depth == 0usize) {
            flags = (flags | 1u8);
        };
        i += 1usize;
    }
    if (depth != 0usize) { 3u8 } else { flags }
}

// apps/bgrep/engine.blood:162
pub fn try_build_suffix_check(mut body: &str, mut ascii_digits: bool) -> Option<SuffixCheck> {
    let mut sc: SuffixCheck = SuffixCheck {
        exact: false,
        min_len: 0u8,
        n: 0u8,
        offs: [0u8; 6],
        los: [0u8; 6],
        his: [0u8; 6],
    };
    let mut i: usize = 0usize;
    let mut pos: usize = 0usize;
    while (i < (*body).len()) && (pos < 32usize) {
        let mut c: u8 = (body).as_bytes()[i];
        let mut lo: u8 = 0u8;
        let mut hi: u8 = 0u8;
        if (c == b'\\') && ((i + 1usize) < (*body).len()) {
            let mut ec: u8 = (body).as_bytes()[(i + 1usize)];
            if (ec == b'd') && ascii_digits {
                lo = b'0';
                hi = b'9';
                i += 2usize;
            } else if is_regex_meta(ec) {
                lo = ec;
                hi = ec;
                i += 2usize;
            } else {
                break;
            };
        } else if (c == b'[')
            && ((i + 2usize) < (*body).len())
            && ((body).as_bytes()[(i + 1usize)] != b'^')
        {
            let mut a: u8 = (body).as_bytes()[(i + 1usize)];
            if (((((a < 32u8) || (a >= 127u8)) || (a == b'\\')) || (a == b'[')) || (a == b']')) {
                break;
            };
            if ((body).as_bytes()[(i + 2usize)] == b']') {
                lo = a;
                hi = a;
                i += 3usize;
            } else if ((i + 4usize) < (*body).len())
                && ((body).as_bytes()[(i + 2usize)] == b'-')
                && ((body).as_bytes()[(i + 4usize)] == b']')
            {
                let mut b: u8 = (body).as_bytes()[(i + 3usize)];
                if (b >= a)
                    && (b < 127u8)
                    && !(is_class_range_special(a))
                    && !(is_class_range_special(b))
                {
                    lo = a;
                    hi = b;
                    i += 5usize;
                } else {
                    break;
                };
            } else {
                break;
            };
        } else if (c >= 32u8) && (c < 127u8) && !(is_regex_meta(c)) {
            lo = c;
            hi = c;
            i += 1usize;
        } else {
            break;
        };
        let mut min_rep: usize = 1usize;
        let mut is_var: bool = false;
        if (i < (*body).len()) {
            let mut qc: u8 = (body).as_bytes()[i];
            if ((qc == b'?') || (qc == b'*')) {
                break;
            };
            if (qc == b'+') {
                is_var = true;
                i += 1usize;
                if (i < (*body).len()) && ((body).as_bytes()[i] == b'?') {
                    i += 1usize;
                };
                if (i < (*body).len()) && is_quant_byte((body).as_bytes()[i]) {
                    return None;
                };
            } else if (qc == b'{') {
                let mut k: usize = (i + 1usize);
                let mut mv: usize = 0usize;
                let mut saw: bool = false;
                while (k < (*body).len())
                    && ((body).as_bytes()[k] >= b'0')
                    && ((body).as_bytes()[k] <= b'9')
                {
                    saw = true;
                    if (mv <= 32usize) {
                        mv = ((mv * 10usize) + (((body).as_bytes()[k] - b'0') as usize));
                    };
                    k += 1usize;
                }
                if ((!(saw) || (mv == 0usize)) || (mv > 32usize)) {
                    break;
                };
                if (k < (*body).len()) && ((body).as_bytes()[k] == b',') {
                    is_var = true;
                    k += 1usize;
                    while (k < (*body).len())
                        && ((body).as_bytes()[k] >= b'0')
                        && ((body).as_bytes()[k] <= b'9')
                    {
                        k += 1usize;
                    }
                };
                if ((k >= (*body).len()) || ((body).as_bytes()[k] != b'}')) {
                    break;
                };
                min_rep = mv;
                i = (k + 1usize);
                if (i < (*body).len()) && ((body).as_bytes()[i] == b'?') {
                    i += 1usize;
                };
                if (i < (*body).len()) && is_quant_byte((body).as_bytes()[i]) {
                    return None;
                };
            };
        };
        let mut span: u8 = (hi - lo);
        for _r in 0usize..min_rep {
            if (pos >= 32usize) {
                break;
            };
            let mut cnt: usize = (sc.n as usize);
            let mut ins: usize = cnt;
            while (ins > 0usize) && (((sc.his)[(ins - 1usize)] - (sc.los)[(ins - 1usize)]) > span) {
                ins -= 1usize;
            }
            if (ins < 6usize) {
                let mut j: usize = if (cnt < 6usize) { cnt } else { 5usize };
                while (j > ins) {
                    (sc.offs)[j] = (sc.offs)[(j - 1usize)];
                    (sc.los)[j] = (sc.los)[(j - 1usize)];
                    (sc.his)[j] = (sc.his)[(j - 1usize)];
                    j -= 1usize;
                }
                (sc.offs)[ins] = (pos as u8);
                (sc.los)[ins] = lo;
                (sc.his)[ins] = hi;
                if (cnt < 6usize) {
                    sc.n = ((cnt + 1usize) as u8);
                };
            };
            pos += 1usize;
        }
        if is_var {
            break;
        };
    }
    if (sc.n == 0u8) {
        None
    } else {
        sc.min_len = (pos as u8);
        sc.exact = ((i == (*body).len()) && ((sc.n as usize) == pos));
        Some(sc)
    }
}

// apps/bgrep/engine.blood:219
pub fn non_ascii_skip_sound(mut required: bool, mut matcher: &rx_Matcher) -> bool {
    if !(required) {
        return false;
    };
    let mut asc: Bytes = Vec::<u8>::with_capacity(128);
    for b in 0..128 {
        (asc).push((b as u8));
    }
    !(rx_is_match_bytes(&(*matcher), &((asc).as_slice())))
}

// apps/bgrep/engine.blood:230
pub fn parse_engine(mut text: &str, mut no_unicode: bool) -> Result<rx_Parsed, rx_Refused> {
    Ok({
        if no_unicode {
            (rx_parse_runtime_bytes(text))?
        } else {
            (rx_parse_runtime(text))?
        }
    })
}

// apps/bgrep/engine.blood:235
pub fn lit_min_freqs(mut lit: &[u8], mut fold: bool) -> (usize, usize) {
    let mut m1: usize = usize::MAX;
    let mut m2: usize = usize::MAX;
    for i in 0..lit.len() {
        let mut b: u8 = (lit)[i];
        let mut f: usize = if fold {
            freq_fold(b)
        } else {
            ((rx_BYTE_FREQ)[(b as usize)] as usize)
        };
        if (f < m1) {
            m2 = m1;
            m1 = f;
        } else if (f < m2) {
            m2 = f;
        };
    }
    (m1, m2)
}

// apps/bgrep/engine.blood:252
pub fn lit_is_rarer(
    mut cand: &[u8],
    mut cand_fold: bool,
    mut cur: &[u8],
    mut cur_fold: bool,
) -> bool {
    let (c1, c2) = lit_min_freqs(cand, cand_fold);
    let (r1, r2) = lit_min_freqs(cur, cur_fold);
    if (c1 != r1) {
        return (c1 < r1);
    };
    if (c2 != r2) {
        return (c2 < r2);
    };
    (cand.len() > cur.len())
}

// apps/bgrep/engine.blood:261
pub fn alts_equal(mut a: &[Vec<u8>], mut b: &[Vec<u8>]) -> bool {
    if (a.len() != b.len()) {
        return false;
    };
    for i in 0..a.len() {
        let mut av: &[u8] = ((a)[i]).as_slice();
        let mut found: bool = 'done: {
            for j in 0..b.len() {
                let mut bv: &[u8] = ((b)[j]).as_slice();
                if std_bytes_eq(av, bv) {
                    break 'done true;
                };
            }
            { false }
        };
        if !(found) {
            return false;
        };
    }
    for i in 0..b.len() {
        let mut bv: &[u8] = ((b)[i]).as_slice();
        let mut found: bool = 'done: {
            for j in 0..a.len() {
                let mut av: &[u8] = ((a)[j]).as_slice();
                if std_bytes_eq(av, bv) {
                    break 'done true;
                };
            }
            { false }
        };
        if !(found) {
            return false;
        };
    }
    true
}

// apps/bgrep/engine.blood:283
pub fn alts_share_hint_prefix(mut cands: &[Vec<u8>], mut hints: &[Vec<u8>]) -> bool {
    for i in 0..cands.len() {
        let mut cv: &[u8] = ((cands)[i]).as_slice();
        let mut ok: bool = 'done: {
            for j in 0..hints.len() {
                let mut hv: &[u8] = ((hints)[j]).as_slice();
                if (hv.len() > 0usize)
                    && (cv.len() >= hv.len())
                    && std_bytes_eq(&(&(cv)[0..hv.len()]), hv)
                {
                    break 'done true;
                };
            }
            { false }
        };
        if !(ok) {
            return false;
        };
    }
    true
}

// apps/bgrep/engine.blood:297
pub fn pick_alt_req_plan(mut sets: &Vec<Vec<String>>, mut hints: &Vec<Vec<u8>>) -> Option<AltPlan> {
    let mut best_plan: Option<AltPlan> = None;
    let mut best_disjoint: bool = false;
    let mut best_n: usize = 0usize;
    let mut best_f: usize = 0usize;
    let mut have: bool = false;
    for i in 0..(*sets).len() {
        let mut set: Vec<String> = ((*sets)[i]).clone();
        let mut n: usize = (set).len();
        if ((n < 2usize) || (n > 8usize)) {
            continue;
        };
        let mut bs: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(n);
        for a in (set).iter().cloned() {
            (bs).push((a).as_bytes().to_vec());
        }
        let mut worst_f: usize = 0usize;
        for k in 0..(bs).len() {
            let mut bv: &[u8] = ((bs)[k]).as_slice();
            let (f1, _f2) = lit_min_freqs(bv, false);
            if (f1 > worst_f) {
                worst_f = f1;
            };
        }
        if (any_has_nl(&(bs)) || alts_equal(&((bs).as_slice()), &((*hints).as_slice()))) {
            continue;
        };
        let mut disjoint: bool =
            !(alts_share_hint_prefix(&((bs).as_slice()), &((*hints).as_slice())));
        let mut beats: bool = if !(have) {
            true
        } else if (disjoint != best_disjoint) {
            disjoint
        } else if (n != best_n) {
            (n < best_n)
        } else if (worst_f != best_f) {
            (worst_f < best_f)
        } else {
            false
        };
        if beats {
            let mut ap: AltPlan = AltPlan_build(&(bs), false);
            if !(ap.each) {
                best_plan = Some(ap.clone());
                best_disjoint = disjoint;
                best_n = n;
                best_f = worst_f;
                have = true;
            };
        };
    }
    best_plan.clone()
}

// apps/bgrep/engine.blood:342
pub fn compile_regex_engine(
    mut q: &str,
    mut fold: bool,
    mut word: bool,
    mut opts: &Options,
) -> Result<Engine, rx_Refused> {
    Ok({
        let mut no_unicode: bool = query_no_unicode(&(*opts));
        let mut line_anchors: bool = !((*opts).null_data);
        let mut parsed: rx_Parsed = (parse_engine(q, no_unicode))?;
        let mut info: rx_PatternInfo = rx_Parsed_info(&(parsed));
        let mut has_lazy: bool = parsed.has_lazy;
        let mut mixed_or_multi: bool = (parsed.mixed_anchor || parsed.has_multiline);
        let mut wq: String = if word {
            format!("(?:{})", q)
        } else {
            (q).to_owned()
        };
        let mut text: String = if fold {
            format!("(?i){}", wq)
        } else {
            wq.to_owned()
        };
        let mut matcher: rx_Matcher = if word {
            (rx_Matcher_compile(
                &(text),
                rx_CompileOptions {
                    unicode: !(no_unicode),
                    word: true,
                    budget: rx_BudgetMode::Runtime,
                    ucp: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        } else if !(mixed_or_multi) && has_lazy {
            let mut p: rx_Parsed = if !(fold) {
                parsed.clone()
            } else {
                (parse_engine(&(text), no_unicode))?
            };
            rx_Parsed_clear_lazy(&mut (p));
            match (|| -> Result<_, rx_Refused> {
                Ok({
                    (rx_Matcher_from_parsed(
                        &(p),
                        rx_CompileOptions {
                            budget: rx_BudgetMode::Runtime,
                            unicode: true,
                            ucp: false,
                            word: false,
                            longest: false,
                            dialect: Dialect::Default,
                        },
                    ))?
                })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => {
                    (rx_Matcher_from_parsed(
                        &((parse_engine(&(text), no_unicode))?),
                        rx_CompileOptions {
                            budget: rx_BudgetMode::Runtime,
                            unicode: true,
                            ucp: false,
                            word: false,
                            longest: false,
                            dialect: Dialect::Default,
                        },
                    ))?
                }
            }
        } else if !(fold) {
            (rx_Matcher_from_parsed(
                &(parsed),
                rx_CompileOptions {
                    budget: rx_BudgetMode::Runtime,
                    unicode: true,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        } else {
            (rx_Matcher_from_parsed(
                &((parse_engine(&(text), no_unicode))?),
                rx_CompileOptions {
                    budget: rx_BudgetMode::Runtime,
                    unicode: true,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        };
        let mut ascii_matcher: Option<rx_Matcher> = if !(no_unicode)
            && !(mixed_or_multi)
            && !(matcher.fast)
            && !(rx_Matcher_uses_pike(&(matcher)))
            && info.allows_ascii_fast
        {
            match (|| -> Result<_, rx_Refused> {
                Ok({
                    let mut am: rx_Matcher = (compile_ascii_matcher(&(text), word, has_lazy))?;
                    if rx_Matcher_uses_pike(&(am)) {
                        None
                    } else {
                        Some(am.clone())
                    }
                })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => None,
            }
        } else {
            None
        };
        let mut eff_info: rx_PatternInfo = if fold {
            rx_Parsed_info(&((parse_engine(&(text), no_unicode))?))
        } else {
            info.clone()
        };
        let mut req_lits: Vec<Vec<u8>> =
            Vec::<Vec<u8>>::with_capacity((eff_info.required_literals).len());
        let mut req_fold: bool = false;
        for rl in (eff_info.required_literals).iter().cloned() {
            (req_lits).push((rl.text).as_bytes().to_vec());
            if rl.fold {
                req_fold = true;
            };
        }
        let mut hints: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity((info.lead_literals).len());
        for h in (info.lead_literals).iter().cloned() {
            (hints).push((h).as_bytes().to_vec());
        }
        let mut hint_fold: bool = fold;
        let mut used_req_as_hints: bool = false;
        if ((hints).len() == 0) && ((req_lits).len() > 0) && !(any_has_nl(&(req_lits))) {
            let mut min_req: usize = ((req_lits)[0]).len();
            for rl in (req_lits).iter().cloned() {
                if ((rl).len() < min_req) {
                    min_req = (rl).len();
                };
            }
            if (min_req >= 2) {
                for rl in (req_lits).iter().cloned() {
                    (hints).push((rl).clone());
                }
                hint_fold = req_fold;
                used_req_as_hints = true;
            };
        } else if ((hints).len() == 1)
            && ((req_lits).len() == 1)
            && !(any_has_nl(&(req_lits)))
            && (((req_lits)[0]).len() >= 2)
            && (!(req_fold) || hint_fold)
        {
            if lit_is_rarer(
                &(((req_lits)[0]).as_slice()),
                req_fold,
                &(((hints)[0]).as_slice()),
                hint_fold,
            ) {
                (hints).clear();
                (hints).push(((req_lits)[0]).clone());
                hint_fold = req_fold;
                used_req_as_hints = true;
            };
        };
        let mut hint_plan: Option<AltPlan> =
            if ((hints).len() >= 2) && ((hints).len() <= 256) && !(any_has_nl(&(hints))) {
                Some(AltPlan_build(&(hints), hint_fold))
            } else {
                None
            };
        let mut slice: LineSlice = if used_req_as_hints {
            LineSlice::FullLine
        } else if info.anchored_start {
            LineSlice::Anchored
        } else if (((((mixed_or_multi || word) || (q).contains("\\b")) || (q).contains("\\B"))
            || (q).contains("\\<"))
            || (q).contains("\\>"))
        {
            LineSlice::FullLine
        } else {
            LineSlice::Tail
        };
        let mut short_hint: bool = (((hints).len() == 0usize)
            || (((hints).len() == 1usize) && (((hints)[0]).len() == 1usize)));
        let mut whole_ok: bool = (((((!(word) && !((*opts).word)) && !((*opts).line_regexp))
            && !((*opts).crlf))
            && !(info.anchored_start))
            && !(matcher.anchored));
        let mut dot_pair: Option<DotPair> = if !(no_unicode)
            && !((*opts).multiline)
            && !((*opts).null_data)
            && !(info.can_match_newline)
            && !(mixed_or_multi)
            && !(parsed.has_lookaround)
            && !(matches!(matcher.prefilter, rx_Prefilter::Pair { .. }))
            && short_hint
        {
            match try_build_dot_pair(q, fold) {
                Some(dp) => Some(DotPair {
                    whole: (dp.whole && whole_ok),
                    ..dp
                }),
                None => None,
            }
        } else {
            None
        };
        let mut class_pair: Option<ClassPair> = if (!(no_unicode) || !(fold))
            && !((*opts).multiline)
            && !((*opts).null_data)
            && !(info.can_match_newline)
            && !(mixed_or_multi)
            && !(parsed.has_lookaround)
            && (matches!(dot_pair, None))
            && !(matches!(matcher.prefilter, rx_Prefilter::Pair { .. }))
            && short_hint
        {
            match try_build_class_pair(q, fold) {
                Some(cp) => Some(ClassPair {
                    whole: (cp.whole && whole_ok),
                    ..cp
                }),
                None => None,
            }
        } else {
            None
        };
        if (matches!(ascii_matcher, None))
            && matcher.fast
            && (matches!(dot_pair, None))
            && (matches!(class_pair, None))
            && !(no_unicode)
            && !(mixed_or_multi)
            && !(rx_Matcher_uses_pike(&(matcher)))
            && info.allows_ascii_fast
            && !(matches!(matcher.prefilter, rx_Prefilter::Pair { .. }))
            && short_hint
        {
            let mut pair_am: Option<rx_Matcher> = match (|| -> Result<_, rx_Refused> {
                Ok({
                    let mut am: rx_Matcher = (compile_ascii_matcher(&(text), word, has_lazy))?;
                    if !(rx_Matcher_uses_pike(&(am)))
                        && (matches!(am.prefilter, rx_Prefilter::Pair { .. }))
                    {
                        Some(am.clone())
                    } else {
                        None
                    }
                })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => None,
            };
            ascii_matcher = pair_am.clone();
        };
        let mut anchor: Option<AnchorWindow> =
            if (((!(line_anchors) || info.anchored_start) || mixed_or_multi) || word) {
                None
            } else {
                try_build_anchor_window(q, fold)
            };
        let mut lit_anchor: Option<LitAnchor> = if (!(line_anchors) || parsed.mixed_anchor) {
            None
        } else {
            try_build_lit_anchor(q, fold)
        };
        let mut non_empty: bool = !(rx_is_match_bytes(&(matcher), b""));
        let mut min_one: bool = ((((non_empty && !((q).contains("\\b")))
            && !((q).contains("\\B")))
            && !((q).contains("\\<")))
            && !((q).contains("\\>")));
        let mut whole_buf_ok: bool =
            ((((((!(info.can_match_newline) && !(info.anchored_start)) && !(mixed_or_multi))
                && !(word))
                && (rx_Matcher_has_flat_dfa(&(matcher)) || rx_Matcher_teddy_is_full(&(matcher))))
                && rx_Parsed_allows_whole_buf(&(parsed)))
                && non_empty);
        let mut required_non_ascii: bool = if no_unicode {
            false
        } else {
            eff_info.required_non_ascii_atom
        };
        let mut non_ascii_req: bool =
            (whole_buf_ok && non_ascii_skip_sound(required_non_ascii, &(matcher)));
        let mut anchored_ok: bool = ((((((((((((((((((((((((hints).len()
            == 1usize)
            && (matches!(slice, LineSlice::Tail)))
            && !(matcher.anchored))
            && !(info.anchored_start))
            && !(info.can_match_newline))
            && !(mixed_or_multi))
            && !(word))
            && !((*opts).line_regexp))
            && !(has_lazy))
            && !((*opts).crlf))
            && !(fold))
            && !(hint_fold))
            && (((hints)[0]).len() >= 2usize))
            && std_bytes_is_ascii(&(((hints)[0]).as_slice())))
            && !((q).contains("^")))
            && !((q).contains("$")))
            && !((q).contains("\\z")))
            && !((q).contains("\\Z")))
            && !((q).contains("\\A")))
            && !((q).contains("\\G")))
            && !((q).contains("\\b")))
            && !((q).contains("\\B")))
            && ((q_scan_flags(q) & 2u8) == 0u8));
        let mut anchored_skip: usize = 0usize;
        let mut suffix_check: Option<SuffixCheck> = None;
        let mut alt_req_plan: Option<AltPlan> = if ((hints).len() >= 1usize)
            && !(mixed_or_multi)
            && !(fold)
            && !(hint_fold)
            && !((*opts).fixed)
            && (((*opts).patterns).len() <= 1)
            && !((*opts).multiline)
            && !((*opts).null_data)
            && !((*opts).line_regexp)
            && !((*opts).crlf)
        {
            pick_alt_req_plan(&(rx_Parsed_required_literal_sets(&(parsed))), &(hints))
        } else {
            None
        };
        let mut anchored_matcher: Option<rx_Matcher> = if anchored_ok {
            let mut hv: &[u8] = ((hints)[0]).as_slice();
            let mut hlen: usize = (hv).len();
            let mut no_top_alt: bool = ((q_scan_flags(q) & 1u8) == 0u8);
            let mut plain_pref: bool = (((q).len() > hlen) && no_top_alt);
            if plain_pref {
                let mut k: usize = 0usize;
                while (k < hlen) {
                    let mut qb: u8 = (q).as_bytes()[k];
                    if ((qb != (hv)[k]) || !(is_plain_ascii_regex_byte(qb))) {
                        plain_pref = false;
                        break;
                    };
                    k += 1usize;
                }
                if plain_pref {
                    let mut nx: u8 = (q).as_bytes()[hlen];
                    if (((((nx == b'?') || (nx == b'*')) || (nx == b'+')) || (nx == b'{'))
                        || (nx == b'|'))
                    {
                        plain_pref = false;
                    };
                };
            };
            let mut body_a: String = if plain_pref {
                (q)[hlen..(q).len()].to_owned()
            } else {
                q.to_owned()
            };
            let mut aq: String = format!("^(?:{})", body_a);
            let mut compiled: Option<rx_Matcher> = match (|| -> Result<_, rx_Refused> {
                Ok({
                    Some(
                        (rx_Matcher_from_parsed(
                            &((parse_engine(&(aq), no_unicode))?),
                            rx_CompileOptions {
                                budget: rx_BudgetMode::Runtime,
                                unicode: true,
                                ucp: false,
                                word: false,
                                longest: false,
                                dialect: Dialect::Default,
                            },
                        ))?,
                    )
                })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => None,
            };
            match compiled.clone() {
                Some(am) => {
                    if am.anchored && rx_Matcher_has_flat_dfa(&(am)) {
                        if plain_pref {
                            anchored_skip = hlen;
                            suffix_check = try_build_suffix_check(&(body_a), no_unicode);
                        };
                        Some(am.clone())
                    } else {
                        None
                    }
                }
                None => None,
            }
        } else {
            None
        };
        Engine::Regex {
            matcher: matcher.clone(),
            ascii_matcher: ascii_matcher.clone(),
            anchor: anchor.clone(),
            lit_anchor: lit_anchor.clone(),
            hints: hints.clone(),
            hint_plan: hint_plan.clone(),
            req_lits: req_lits.clone(),
            req_fold: req_fold,
            hint_fold: hint_fold,
            slice: slice,
            fold: fold,
            has_lazy: has_lazy,
            whole_buf_ok: whole_buf_ok,
            non_ascii_req: non_ascii_req,
            dot_pair: dot_pair,
            class_pair: class_pair,
            anchored_matcher: anchored_matcher.clone(),
            anchored_skip: anchored_skip,
            suffix_check: suffix_check,
            alt_req_plan: alt_req_plan.clone(),
            min_one: min_one,
        }
    })
}

// apps/bgrep/engine.blood:511
pub fn pattern_routes_to_pcre(mut pat: &str, mut engine: RegexEngine) -> bool {
    match engine {
        RegexEngine::Default => false,
        RegexEngine::Auto => rx_needs_pcre(pat),
        RegexEngine::Pcre2 => rx_pcre_only_semantics(pat),
    }
}

// apps/bgrep/engine.blood:519
pub fn any_routes_to_pcre(mut patterns: &[String], mut engine: RegexEngine) -> bool {
    for p in (patterns).iter().cloned() {
        if pattern_routes_to_pcre(&(p), engine) {
            return true;
        };
    }
    false
}

// apps/bgrep/engine.blood:529
pub fn pcre_breaks_line(
    mut pat: &str,
    mut fixed: bool,
    mut engine: RegexEngine,
) -> Result<(Option<usize>, Option<usize>), rx_Refused> {
    Ok({
        let mut plain: bool = (fixed || !(needs_regex(pat)));
        if plain {
            let mut nl: usize = std_bytes_find_byte(&(pat), 0, (*pat).len(), NL);
            let mut cr: usize = std_bytes_find_byte(&(pat), 0, (*pat).len(), 13u8);
            return Ok((
                if (nl < (*pat).len()) { Some(nl) } else { None },
                if (cr < (*pat).len()) { Some(cr) } else { None },
            ));
        };
        if pattern_routes_to_pcre(pat, engine) {
            return Ok((rx_pcre_literal_nl_at(pat), rx_pcre_literal_cr_at(pat)));
        };
        if let RegexEngine::Default = (engine) {
            let mut info: rx_PatternInfo = (rx_analyze_runtime(pat))?;
            return Ok((info.literal_newline_at, info.literal_cr_at));
        };
        let mut info: rx_PatternInfo =
            match (|| -> Result<_, rx_Refused> { Ok({ (rx_analyze_runtime(pat))? }) })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => {
                    return Ok((rx_pcre_literal_nl_at(pat), rx_pcre_literal_cr_at(pat)));
                }
            };
        (info.literal_newline_at, info.literal_cr_at)
    })
}

// apps/bgrep/engine.blood:549
pub fn reject_pattern_newline(
    mut pat: &str,
    mut fixed: bool,
    mut crlf: bool,
    mut engine: RegexEngine,
) -> Result<(), rx_Refused> {
    Ok({
        let (nl_at, cr_at) = (pcre_breaks_line(pat, fixed, engine))?;
        if let Some(at) = (nl_at) {
            return Err(rx_Refused {
                from: at,
                to: (at + 1),
                why: "the literal \"\\n\" is not allowed in a pattern".to_owned(),
            });
        };
        if crlf {
            if let Some(at) = (cr_at) {
                return Err(rx_Refused {
                    from: at,
                    to: (at + 1),
                    why: "the literal \"\\r\" is not allowed in a pattern".to_owned(),
                });
            };
        };
    })
}

// apps/bgrep/engine.blood:563
pub fn pattern_nul_at(mut pat: &str, mut fixed: bool) -> Result<Option<usize>, rx_Refused> {
    Ok({
        if (fixed || !(needs_regex(pat))) {
            let mut at: usize = std_bytes_find_byte(&(pat), 0, (*pat).len(), 0u8);
            return Ok(if (at < (*pat).len()) { Some(at) } else { None });
        };
        ((rx_analyze_runtime(pat))?).literal_nul_at
    })
}

// apps/bgrep/engine.blood:574
pub fn reject_pattern_nul(mut patterns: &[String], mut opts: &Options) -> Result<(), rx_Refused> {
    Ok({
        for p in (patterns).iter().cloned() {
            let mut at_opt: Option<usize> = match (|| -> Result<_, rx_Refused> {
                Ok({ (pattern_nul_at(&(p), (*opts).fixed))? })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => None,
            };
            if let Some(at) = (at_opt) {
                return Err(rx_Refused {
                    from: at,
                    to: (at + 1),
                    why: "the literal \"\\0\" is not allowed in a regex".to_owned(),
                });
            };
        }
    })
}

// apps/bgrep/engine.blood:583
pub fn pcre_enabled(mut opts: &Options) -> bool {
    ((matches!((*opts).engine, RegexEngine::Pcre2))
        || (matches!((*opts).engine, RegexEngine::Auto)))
}

// apps/bgrep/engine.blood:590
pub fn query_no_unicode(mut opts: &Options) -> bool {
    (*opts).no_unicode
}

// apps/bgrep/engine.blood:594
pub fn any_needs_pcre(mut patterns: &[String]) -> bool {
    for p in (patterns).iter().cloned() {
        if rx_needs_pcre(&(p)) {
            return true;
        };
    }
    false
}

// apps/bgrep/engine.blood:603
pub fn pattern_has_crlf_meta(mut pat: &str) -> bool {
    let mut cls_depth: usize = 0;
    let mut cls_first: bool = false;
    let mut i: usize = 0;
    while (i < (*pat).len()) {
        let mut c: u8 = (pat).as_bytes()[i];
        if (cls_depth > 0) {
            if (c == b'\\') && ((i + 1) < (*pat).len()) {
                i += 2;
                cls_first = false;
                continue;
            };
            if (c == b']') && !(cls_first) {
                cls_depth -= 1;
                cls_first = false;
                i += 1;
                continue;
            };
            if (c == b'[') && ((i + 1) < (*pat).len()) {
                let mut nb: u8 = (pat).as_bytes()[(i + 1)];
                if (((nb == b':') || (nb == b'.')) || (nb == b'=')) {
                    let mut j: usize = (i + 2);
                    while ((j + 1) < (*pat).len())
                        && !(((pat).as_bytes()[j] == nb) && ((pat).as_bytes()[(j + 1)] == b']'))
                    {
                        j += 1;
                    }
                    if ((j + 1) < (*pat).len()) {
                        i = (j + 2);
                        cls_first = false;
                        continue;
                    };
                };
                cls_depth += 1;
                cls_first = true;
                i += 1;
                if (i < (*pat).len()) && ((pat).as_bytes()[i] == b'^') {
                    i += 1;
                };
                continue;
            };
            cls_first = false;
            i += 1;
            continue;
        };
        if (c == b'\\') {
            i += if ((i + 1) < (*pat).len()) { 2 } else { 1 };
            continue;
        };
        if (c == b'[') {
            cls_depth = 1;
            cls_first = true;
            i += 1;
            if (i < (*pat).len()) && ((pat).as_bytes()[i] == b'^') {
                i += 1;
            };
            continue;
        };
        if (((c == b'^') || (c == b'$')) || (c == b'.')) {
            return true;
        };
        i += 1;
    }
    false
}

// apps/bgrep/engine.blood:643
pub fn any_has_crlf_meta(mut patterns: &[String]) -> bool {
    for p in (patterns).iter().cloned() {
        if pattern_has_crlf_meta(&(p)) {
            return true;
        };
    }
    false
}

// apps/bgrep/engine.blood:652
pub fn patterns_allow_line_mode(mut patterns: &[String], mut opts: &Options) -> bool {
    if ((matches!((*opts).engine, RegexEngine::Pcre2)) || (*opts).line_regexp) {
        return false;
    };
    if (*opts).fixed {
        for p in (patterns).iter().cloned() {
            if (std_bytes_find_byte(&(p), 0, p.len(), NL) < p.len()) {
                return false;
            };
            if (*opts).crlf
                && ((p.len() == 0) || (std_bytes_find_byte(&(p), 0, p.len(), 13u8) < p.len()))
            {
                return false;
            };
        }
        return true;
    };
    if any_needs_pcre(&(patterns)) {
        return false;
    };
    let mut prefix: String = if (*opts).multiline_dotall {
        "(?ms)".to_owned()
    } else {
        "(?m)".to_owned()
    };
    let mut body: String = if (patterns.len() == 1) {
        ((patterns)[0]).to_owned()
    } else {
        combine_regex(&(patterns))
    };
    let mut full: String = if (*opts).ignore_case {
        format!("(?i){}{}", prefix, body)
    } else {
        format!("{}{}", prefix, body)
    };
    match (rx_parse_runtime(&(full))).ok() {
        Some(parsed) => {
            if (!((*opts).crlf) || !(any_has_crlf_meta(&(patterns)))) {
                return rx_Parsed_allows_line_mode(&(parsed), (*opts).crlf);
            };
            let mut popts: rx_PcreOptions = rx_PcreOptions {
                case_insensitive: (*opts).ignore_case,
                multi_line: true,
                dot_all: (*opts).multiline_dotall,
                crlf: true,
                need_captures: false,
            };
            match (rx_compile_pcre_with(&(body), popts)).ok() {
                Some(pm) => rx_PcreMatcher_allows_line_mode(&(pm), true),
                None => false,
            }
        }
        None => false,
    }
}

// apps/bgrep/engine.blood:686
pub fn multiline_can_use_line_mode(mut opts: &Options) -> bool {
    if !((*opts).multiline) {
        return false;
    };
    if let Mode::Files = ((*opts).mode) {
        return true;
    };
    if (((*opts).patterns).len() == 0) && (((*opts).pattern_files).len() > 0) {
        return true;
    };
    if (((*opts).patterns).len() > 0) {
        patterns_allow_line_mode(&(((*opts).patterns).as_slice()), &(*opts))
    } else {
        let mut one: Vec<String> = vec![((*opts).query).to_owned()];
        patterns_allow_line_mode(&((one).as_slice()), &(*opts))
    }
}

// apps/bgrep/engine.blood:700
pub fn normalize_multiline(mut opts: &mut Options) -> () {
    if (*opts).null_data {
        (*opts).multiline = false;
        (*opts).multiline_dotall = false;
        return ();
    };
    if (*opts).multiline && multiline_can_use_line_mode(&(*opts)) {
        (*opts).multiline = false;
        (*opts).multiline_dotall = false;
    };
}

// apps/bgrep/engine.blood:714
pub fn copy_options(mut opts: &Options) -> Options {
    let mut o: Options = Options_new();
    o.mode = (*opts).mode;
    o.json = (*opts).json;
    o.hidden = (*opts).hidden;
    o.no_ignore = (*opts).no_ignore;
    o.no_ignore_vcs = (*opts).no_ignore_vcs;
    o.no_ignore_parent = (*opts).no_ignore_parent;
    o.no_require_git = (*opts).no_require_git;
    o.follow = (*opts).follow;
    o.vimgrep = (*opts).vimgrep;
    o.stats = (*opts).stats;
    o.passthru = (*opts).passthru;
    o.crlf = (*opts).crlf;
    o.ignore_case = (*opts).ignore_case;
    o.fixed = (*opts).fixed;
    o.no_messages = (*opts).no_messages;
    o.quiet = (*opts).quiet;
    o.invert = (*opts).invert;
    o.word = (*opts).word;
    o.line_regexp = (*opts).line_regexp;
    o.only_matching = (*opts).only_matching;
    o.text = (*opts).text;
    o.binary = (*opts).binary;
    o.search_zip = (*opts).search_zip;
    o.encoding = (*opts).encoding;
    o.cache = (*opts).cache;
    o.mmap = (*opts).mmap;
    o.walk_mmap = (*opts).walk_mmap;
    o.multiline = (*opts).multiline;
    o.multiline_dotall = (*opts).multiline_dotall;
    o.engine = (*opts).engine;
    o.include_zero = (*opts).include_zero;
    o.max_columns_preview = (*opts).max_columns_preview;
    o.trim = (*opts).trim;
    o.with_filename = (*opts).with_filename;
    o.line_number = (*opts).line_number;
    o.heading = (*opts).heading;
    o.null_sep = (*opts).null_sep;
    o.column = (*opts).column;
    o.byte_offset = (*opts).byte_offset;
    o.explicit_filename = (*opts).explicit_filename;
    o.explicit_line_number = (*opts).explicit_line_number;
    o.explicit_heading = (*opts).explicit_heading;
    o.explicit_column = (*opts).explicit_column;
    o.implicit_root = (*opts).implicit_root;
    o.pattern_from_positional = (*opts).pattern_from_positional;
    o.sort_mode = (*opts).sort_mode;
    o.buffer = (*opts).buffer;
    o.color = (*opts).color.clone();
    o.before = (*opts).before;
    o.after = (*opts).after;
    o.threads = (*opts).threads;
    o.limit = (*opts).limit;
    o.max_depth = (*opts).max_depth;
    o.max_filesize = (*opts).max_filesize;
    o.max_columns = (*opts).max_columns;
    o.case_mode = (*opts).case_mode;
    o.field_sep = ((*opts).field_sep).to_owned();
    o.path_separator = (*opts).path_separator;
    o.context_separator = match (*opts).context_separator.clone() {
        Some(s) => Some((s).to_owned()),
        None => None,
    };
    o.glob_case_insensitive = (*opts).glob_case_insensitive;
    o.no_glob_case_insensitive = (*opts).no_glob_case_insensitive;
    o.no_unicode = (*opts).no_unicode;
    o.no_ignore_dot = (*opts).no_ignore_dot;
    o.no_ignore_global = (*opts).no_ignore_global;
    o.no_ignore_exclude = (*opts).no_ignore_exclude;
    o.no_ignore_files = (*opts).no_ignore_files;
    o.ignore_file_case_insensitive = (*opts).ignore_file_case_insensitive;
    o.one_file_system = (*opts).one_file_system;
    o.null_data = (*opts).null_data;
    o.hyperlink = (*opts).hyperlink;
    o.field_context_sep = ((*opts).field_context_sep).to_owned();
    o.query = ((*opts).query).to_owned();
    o.replace = match (*opts).replace.clone() {
        Some(t) => Some((t).to_owned()),
        None => None,
    };
    let mut pats: Vec<String> = Vec::<String>::with_capacity(((*opts).patterns).len());
    for p in ((*opts).patterns).iter().cloned() {
        (pats).push((p).to_owned());
    }
    o.patterns = pats.clone();
    let mut pfs: Vec<String> = Vec::<String>::with_capacity(((*opts).pattern_files).len());
    for pf in ((*opts).pattern_files).iter().cloned() {
        (pfs).push((pf).to_owned());
    }
    o.pattern_files = pfs.clone();
    o.raw_pattern_files = ((*opts).raw_pattern_files).clone();
    o.globs = clone_globs(&((*opts).globs));
    o.types = clone_type_filter(&((*opts).types));
    o.ignore_files = ((*opts).ignore_files).clone();
    o.raw_ignore_files = ((*opts).raw_ignore_files).clone();
    o.colors = (*opts).colors;
    o.roots = ((*opts).roots).clone();
    o.clone()
}

// apps/bgrep/engine.blood:813
pub fn compile_pcre_engine_with_fold(
    mut raw: &str,
    mut fold: bool,
    mut opts: &Options,
) -> Result<Engine, rx_Refused> {
    Ok({
        let mut shaped: String = if (*opts).word {
            format!("(?<!\\w)(?:{})(?!\\w)", raw)
        } else {
            (raw).to_owned()
        };
        if (*opts).no_unicode {
            shaped = format!("(?-u){}", shaped);
        };
        let mut popts: rx_PcreOptions = rx_PcreOptions {
            case_insensitive: fold,
            multi_line: ((*opts).multiline || (*opts).crlf),
            dot_all: ((*opts).multiline && (*opts).multiline_dotall),
            crlf: (*opts).crlf,
            need_captures: matches!((*opts).replace, Some(_)),
        };
        let mut matcher: rx_PcreMatcher = (rx_compile_pcre_with(&(shaped), popts))?;
        Engine::Pcre {
            matcher: matcher.clone(),
            fold: fold,
        }
    })
}

// apps/bgrep/engine.blood:829
pub fn compile_pcre_engine(mut raw: &str, mut opts: &Options) -> Result<Engine, rx_Refused> {
    Ok({ (compile_pcre_engine_with_fold(raw, (*opts).ignore_case, &(*opts)))? })
}

// apps/bgrep/engine.blood:836
pub fn compile_regex_or_fallback(
    mut q: &str,
    mut pcre_pat: &str,
    mut fold: bool,
    mut opts: &Options,
) -> Result<Engine, rx_Refused> {
    Ok({
        match (|| -> Result<_, rx_Refused> {
            Ok({ (compile_regex_engine(q, fold, (*opts).word, &(*opts)))? })
        })() {
            Ok(value) => value,
            Err(rx_Refused {
                from: from,
                to: to,
                why: why,
            }) => {
                if !((*opts).fixed) && !(pcre_enabled(&(*opts))) {
                    let _ = match (|| -> Result<_, rx_Refused> {
                        Ok({ (parse_engine(q, query_no_unicode(&(*opts))))? })
                    })() {
                        Ok(value) => value,
                        Err(rx_Refused {
                            from: sf,
                            to: st,
                            why: sw,
                        }) => {
                            return Err(rx_Refused {
                                from: sf,
                                to: st,
                                why: sw.to_owned(),
                            });
                        }
                    };
                };
                let _ = (from, to, why.to_owned());
                (compile_pcre_engine_with_fold(pcre_pat, fold, &(*opts)))?
            }
        }
    })
}

// apps/bgrep/engine.blood:852
pub fn compile_multiline_patterns(
    mut patterns: &[String],
    mut opts: &Options,
) -> Result<Engine, rx_Refused> {
    Ok({
        if !((*opts).null_data) && patterns_allow_line_mode(&(patterns), &(*opts)) {
            return Ok((compile_line_patterns(
                &(patterns),
                &(opts_without_multiline(&(*opts))),
                false,
            ))?);
        };
        let mut allow_pcre: bool = pcre_enabled(&(*opts));
        if ((!((*opts).fixed) && any_routes_to_pcre(&(patterns), (*opts).engine))
            || ((matches!((*opts).engine, RegexEngine::Pcre2)) && (*opts).word))
        {
            let mut pat: String =
                assemble_patterns(&(patterns), (*opts).line_regexp, (*opts).fixed);
            return Ok((compile_pcre_engine(&(pat), &(*opts)))?);
        };
        if (*opts).null_data && (matches!((*opts).engine, RegexEngine::Default)) {
            (reject_pattern_nul(&(patterns), &(*opts)))?;
        };
        if (*opts).fixed
            && (patterns.len() == 1)
            && (((patterns)[0]).len() > 0)
            && !((*opts).word)
            && !((*opts).line_regexp)
            && (matches!((*opts).replace, None))
        {
            return Ok(make_literal_engine(
                ((patterns)[0]).as_bytes().to_vec(),
                (*opts).ignore_case,
                query_no_unicode(&(*opts)),
            ));
        };
        let mut body: String = assemble_patterns(&(patterns), (*opts).line_regexp, (*opts).fixed);
        if (*opts).crlf
            && ((*opts).line_regexp || (!((*opts).fixed) && pattern_has_crlf_meta(&(body))))
        {
            if !((*opts).fixed) && !(allow_pcre) {
                let _ = (parse_engine(&(body), query_no_unicode(&(*opts))))?;
            };
            return Ok((compile_pcre_engine(&(body), &(*opts)))?);
        };
        let mut prefix: String = if (*opts).multiline_dotall {
            "(?ms)".to_owned()
        } else {
            "(?m)".to_owned()
        };
        let mut q: String = format!("{}{}", prefix, body);
        (compile_regex_or_fallback(&(q), &(body), (*opts).ignore_case, &(*opts)))?
    })
}

// apps/bgrep/engine.blood:884
pub fn compile_ascii_matcher(
    mut text: &str,
    mut word: bool,
    mut has_lazy: bool,
) -> Result<rx_Matcher, rx_Refused> {
    Ok({
        if word {
            (rx_Matcher_compile_with_unicode(
                text,
                &(rx_ascii()),
                rx_CompileOptions {
                    word: true,
                    budget: rx_BudgetMode::Runtime,
                    unicode: true,
                    ucp: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        } else if has_lazy {
            let mut ap: rx_Parsed = (rx_parse_runtime_with_unicode(text, &(rx_ascii())))?;
            rx_Parsed_clear_lazy(&mut (ap));
            (rx_Matcher_from_parsed(
                &(ap),
                rx_CompileOptions {
                    budget: rx_BudgetMode::Runtime,
                    unicode: true,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        } else {
            (rx_Matcher_compile_with_unicode(
                text,
                &(rx_ascii()),
                rx_CompileOptions {
                    budget: rx_BudgetMode::Runtime,
                    unicode: true,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        }
    })
}

// apps/bgrep/engine.blood:896
pub fn assemble_patterns(
    mut patterns: &[String],
    mut line_regexp: bool,
    mut fixed: bool,
) -> String {
    if line_regexp {
        wrap_line_regexp(&(patterns), fixed)
    } else if fixed {
        let mut esc: Vec<String> = Vec::<String>::with_capacity(patterns.len());
        for p in (patterns).iter().cloned() {
            (esc).push(escape_regex(&(p)));
        }
        if ((esc).len() == 1) {
            ((esc)[0]).to_owned()
        } else {
            combine_regex(&((esc).as_slice()))
        }
    } else if (patterns.len() == 1) {
        ((patterns)[0]).to_owned()
    } else {
        combine_regex(&(patterns))
    }
}

// apps/bgrep/engine.blood:910
pub fn compile_patterns(mut patterns: &[String], mut opts: &Options) -> Result<Engine, rx_Refused> {
    Ok({
        if (*opts).multiline {
            return Ok((compile_multiline_patterns(&(patterns), &(*opts)))?);
        };
        (compile_line_patterns(&(patterns), &(*opts), true))?
    })
}

// apps/bgrep/engine.blood:917
pub fn compile_line_patterns(
    mut patterns: &[String],
    mut opts: &Options,
    mut check_nl: bool,
) -> Result<Engine, rx_Refused> {
    Ok({
        let mut allow_pcre: bool = pcre_enabled(&(*opts));
        if check_nl && !((*opts).null_data) {
            for p in (patterns).iter().cloned() {
                (reject_pattern_newline(&(p), (*opts).fixed, (*opts).crlf, (*opts).engine))?;
            }
        };
        if ((!((*opts).fixed) && any_routes_to_pcre(&(patterns), (*opts).engine))
            || ((matches!((*opts).engine, RegexEngine::Pcre2)) && (*opts).word))
        {
            let mut pat: String =
                assemble_patterns(&(patterns), (*opts).line_regexp, (*opts).fixed);
            return Ok((compile_pcre_engine(&(pat), &(*opts)))?);
        };
        if (*opts).null_data && (matches!((*opts).engine, RegexEngine::Default)) {
            (reject_pattern_nul(&(patterns), &(*opts)))?;
        };
        if (*opts).crlf
            && ((*opts).line_regexp || (!((*opts).fixed) && any_has_crlf_meta(&(patterns))))
        {
            if !((*opts).fixed) && !(allow_pcre) {
                for p in (patterns).iter().cloned() {
                    let _ = (parse_engine(&(p), query_no_unicode(&(*opts))))?;
                }
            };
            let mut pat: String =
                assemble_patterns(&(patterns), (*opts).line_regexp, (*opts).fixed);
            return Ok((compile_pcre_engine(&(pat), &(*opts)))?);
        };
        if (*opts).line_regexp {
            let mut pat: String = wrap_line_regexp(&(patterns), (*opts).fixed);
            return Ok((compile_regex_or_fallback(&(pat), &(pat), (*opts).ignore_case, &(*opts)))?);
        };
        if (patterns.len() == 1) {
            let mut raw_q: String = (patterns)[0].clone();
            if (raw_q.len() == 0) && (*opts).word {
                return Ok((compile_regex_engine("", (*opts).ignore_case, true, &(*opts)))?);
            };
            let mut byte_word: bool = ((*opts).word && query_no_unicode(&(*opts)));
            if ((*opts).fixed || !(needs_regex(&(raw_q)))) && !(byte_word) {
                return Ok(make_literal_engine(
                    (raw_q).as_bytes().to_vec(),
                    (*opts).ignore_case,
                    query_no_unicode(&(*opts)),
                ));
            };
            if (*opts).fixed {
                let mut esc_q: String = escape_regex(&(raw_q));
                return Ok((compile_regex_or_fallback(
                    &(esc_q),
                    &(esc_q),
                    (*opts).ignore_case,
                    &(*opts),
                ))?);
            };
            let mut hoist: bool = ((raw_q.len() > 4) && (raw_q).starts_with("(?i)"));
            let mut q: String = if hoist {
                (raw_q)[4..raw_q.len()].to_owned()
            } else {
                raw_q.to_owned()
            };
            let mut fold: bool = ((*opts).ignore_case || hoist);
            if let None = ((*opts).replace.clone()) {
                let (ilo, ihi) = strip_outer_parens_range(&(q));
                let mut inner: String = (q)[ilo..ihi].to_owned();
                let mut hoist_in: bool = ((inner.len() > 4) && (inner).starts_with("(?i)"));
                let mut cand_q: String = if hoist_in {
                    (q)[(ilo + 4)..ihi].to_owned()
                } else {
                    (q)[ilo..ihi].to_owned()
                };
                let mut cand_fold: bool = (fold || hoist_in);
                if alternatives_literal(&(cand_q)) && !(byte_word) {
                    let mut alts: Vec<String> = match (|| -> Result<_, rx_Refused> {
                        Ok({ ((rx_analyze_runtime(&(cand_q)))?).literal_alts.clone() })
                    })() {
                        Ok(value) => value,
                        Err(rx_Refused { .. }) => {
                            vec![]
                        }
                    };
                    let mut needles: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity((alts).len());
                    for a in (alts).iter().cloned() {
                        (needles).push((a).as_bytes().to_vec());
                    }
                    if ((needles).len() == 1) && !(any_has_nl(&(needles))) {
                        return Ok(make_literal_engine(
                            ((needles)[0]).clone(),
                            cand_fold,
                            query_no_unicode(&(*opts)),
                        ));
                    };
                    if ((needles).len() >= 2)
                        && ((needles).len() <= 512)
                        && !(any_has_nl(&(needles)))
                    {
                        return Ok(make_literals_engine(
                            &(needles),
                            cand_fold,
                            false,
                            query_no_unicode(&(*opts)),
                        ));
                    };
                };
            };
            let mut pat: String = (q).to_owned();
            return Ok((compile_regex_or_fallback(&(pat), &(pat), fold, &(*opts)))?);
        };
        let mut all_literal: bool = ((*opts).fixed
            || 'done: {
                for p in (patterns).iter().cloned() {
                    if needs_regex(&(p)) {
                        break 'done false;
                    };
                }
                { true }
            });
        let mut any_empty: bool = 'done: {
            for p in (patterns).iter().cloned() {
                if (p.len() == 0) {
                    break 'done true;
                };
            }
            { false }
        };
        let mut record_newline: bool = ((*opts).null_data
            && 'done: {
                for p in (patterns).iter().cloned() {
                    if (p).contains("\n") {
                        break 'done true;
                    };
                }
                { false }
            });
        let mut byte_word: bool = ((*opts).word && query_no_unicode(&(*opts)));
        if all_literal && !(record_newline) && !((*opts).word && any_empty) && !(byte_word) {
            if let Some(_) = ((*opts).replace.clone()) {
                let mut esc: Vec<String> = Vec::<String>::with_capacity(patterns.len());
                for p in (patterns).iter().cloned() {
                    (esc).push(if (*opts).fixed {
                        escape_regex(&(p))
                    } else {
                        (p).to_owned()
                    });
                }
                let mut comb_esc: String = combine_regex(&((esc).as_slice()));
                let mut reg_opt: Option<Engine> = match (|| -> Result<_, rx_Refused> {
                    Ok({
                        Some(
                            (compile_regex_or_fallback(
                                &(comb_esc),
                                &(comb_esc),
                                (*opts).ignore_case,
                                &(*opts),
                            ))?,
                        )
                    })
                })() {
                    Ok(value) => value,
                    Err(rx_Refused { .. }) => None,
                };
                if let Some(reg) = (reg_opt.clone()) {
                    return Ok(reg.clone());
                };
            };
            let mut needles: Vec<Vec<u8>> = vec![];
            let mut has_empty: bool = 'done: {
                for p in (patterns).iter().cloned() {
                    if (p.len() == 0) {
                        break 'done true;
                    } else {
                        let mut b: Vec<u8> = (p).as_bytes().to_vec();
                        if (std_bytes_find_byte(&((b).as_slice()), 0, (b).len(), NL) == (b).len()) {
                            (needles).push(b.clone());
                        };
                    };
                }
                { false }
            };
            if !(has_empty) && ((needles).len() == 1) {
                return Ok(make_literal_engine(
                    ((needles)[0]).clone(),
                    (*opts).ignore_case,
                    query_no_unicode(&(*opts)),
                ));
            };
            return Ok(make_literals_engine(
                &(needles),
                (*opts).ignore_case,
                has_empty,
                query_no_unicode(&(*opts)),
            ));
        };
        if (*opts).fixed {
            let mut esc: Vec<String> = Vec::<String>::with_capacity(patterns.len());
            for p in (patterns).iter().cloned() {
                (esc).push(escape_regex(&(p)));
            }
            let mut comb_fix: String = combine_regex(&((esc).as_slice()));
            return Ok((compile_regex_or_fallback(
                &(comb_fix),
                &(comb_fix),
                (*opts).ignore_case,
                &(*opts),
            ))?);
        };
        let mut comb: String = combine_regex(&(patterns));
        (compile_regex_or_fallback(&(comb), &(comb), (*opts).ignore_case, &(*opts)))?
    })
}

// apps/bgrep/engine.blood:1018
pub fn opts_without_multiline(mut opts: &Options) -> Options {
    let mut o: Options = copy_options(&(*opts));
    o.multiline = false;
    o.multiline_dotall = false;
    o.clone()
}

// apps/bgrep/engine.blood:1029
pub fn engine_opts(mut opts: &Options) -> Options {
    if !((*opts).null_data) {
        return copy_options(&(*opts));
    };
    let mut o: Options = copy_options(&(*opts));
    o.crlf = false;
    o.clone()
}

// apps/bgrep/engine.blood:1040
pub fn Engine_new(mut opts: &Options) -> Result<Engine, rx_Refused> {
    Ok({
        if let Mode::Files = ((*opts).mode) {
            return Ok(Engine::Literal {
                needle: vec![],
                fold: false,
                fold_needle: None,
                probe: None,
                has_nl: false,
            });
        };
        let mut o: Options = engine_opts(&(*opts));
        if ((o.patterns).len() == 0) && ((o.pattern_files).len() > 0) {
            return Ok(make_literals_engine(
                &(vec![]),
                o.ignore_case,
                false,
                query_no_unicode(&(o)),
            ));
        };
        if ((o.patterns).len() > 0) {
            (compile_patterns(&((o.patterns).as_slice()), &(o)))?
        } else {
            let mut one: Vec<String> = vec![(o.query).to_owned()];
            (compile_patterns(&((one).as_slice()), &(o)))?
        }
    })
}
