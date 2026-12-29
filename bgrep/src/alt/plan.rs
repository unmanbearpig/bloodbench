// Ported from apps/bgrep/alt/plan.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/alt/plan.blood:4
pub fn build_regex_teddy(
    mut needles: &Vec<Vec<u8>>,
    mut fold: bool,
    mut non_empty: usize,
) -> Option<rx_Teddy> {
    if ((non_empty < 2) || (non_empty > 64)) {
        return None;
    };
    if (non_empty == (*needles).len()) {
        return rx_Teddy_from_vecs(&(*needles), fold);
    };
    let mut filtered: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(non_empty);
    for i in 0..(*needles).len() {
        if (((*needles)[i]).len() > 0) {
            (filtered).push(((*needles)[i]).clone());
        };
    }
    rx_Teddy_from_vecs(&(filtered), fold)
}

// apps/bgrep/alt/plan.blood:18
pub fn build_wide(mut needles: &Vec<Vec<u8>>, mut fold: bool) -> Option<rx_AhoCorasick> {
    let mut strs: Vec<String> = Vec::<String>::with_capacity((*needles).len());
    for i in 0..(*needles).len() {
        let mut n: &[u8] = ((*needles)[i]).as_slice();
        match (std_bytes_to_str(n)) {
            Ok(sv) => (strs).push((sv).to_owned()),
            Err(_) => return None,
        };
    }
    rx_aho_build_fold(&(strs), fold)
}

// apps/bgrep/alt/plan.blood:30
pub fn build_first_byte_csr(mut needles: &Vec<Vec<u8>>, mut fold: bool) -> (Vec<u32>, Vec<u32>) {
    let mut counts: Vec<u32> = vec![0u32; 256];
    let mut total: usize = 0;
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        let mut b0: u8 = if fold {
            std_text_ascii_lower((h)[0])
        } else {
            (h)[0]
        };
        (counts)[(b0 as usize)] = ((counts)[(b0 as usize)] + (1u32));
        total += 1;
        if fold {
            let mut b1: u8 = unfold_byte(b0);
            if (b1 != b0) {
                (counts)[(b1 as usize)] = ((counts)[(b1 as usize)] + (1u32));
                total += 1;
            };
        };
    }
    let mut offs: Vec<u32> = Vec::<u32>::with_capacity(257);
    let mut sum: u32 = 0u32;
    for b in 0..256 {
        (offs).push(sum);
        sum += (counts)[b];
    }
    (offs).push(sum);
    let mut cur: Vec<u32> = (offs).clone();
    let mut idxs: Vec<u32> = vec![0u32; total];
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        let mut b0: u8 = if fold {
            std_text_ascii_lower((h)[0])
        } else {
            (h)[0]
        };
        let mut p0: usize = ((cur)[(b0 as usize)] as usize);
        (idxs)[p0] = (i as u32);
        (cur)[(b0 as usize)] = ((cur)[(b0 as usize)] + (1u32));
        if fold {
            let mut b1: u8 = unfold_byte(b0);
            if (b1 != b0) {
                let mut p1: usize = ((cur)[(b1 as usize)] as usize);
                (idxs)[p1] = (i as u32);
                (cur)[(b1 as usize)] = ((cur)[(b1 as usize)] + (1u32));
            };
        };
    }
    (offs.clone(), idxs.clone())
}

// apps/bgrep/alt/plan.blood:76
pub fn add_small(mut vals: &mut [u8; 5], mut n: &mut usize, mut v: u8) -> bool {
    for k in 0..(*n) {
        if ((*vals)[k] == v) {
            return true;
        };
    }
    if ((*n) >= 5) {
        return false;
    };
    (*vals)[(*n)] = v;
    (*n) = ((*n) + 1);
    true
}

// apps/bgrep/alt/plan.blood:84
pub fn small_col_set(
    mut needles: &Vec<Vec<u8>>,
    mut col: usize,
    mut fold: bool,
) -> Option<[u8; 5]> {
    let mut vals: [u8; 5] = [0u8; 5];
    let mut n: usize = 0;
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        if (col >= h.len()) {
            return None;
        };
        let mut v1: u8 = if fold {
            std_text_ascii_lower((h)[col])
        } else {
            (h)[col]
        };
        if !(add_small(&mut (vals), &mut (n), v1)) {
            return None;
        };
        if fold {
            let mut v2: u8 = unfold_byte(v1);
            if (v2 != v1) && !(add_small(&mut (vals), &mut (n), v2)) {
                return None;
            };
        };
    }
    if (n == 0) {
        return None;
    };
    for k in n..5 {
        (vals)[k] = (vals)[0];
    }
    Some(vals)
}

// apps/bgrep/alt/plan.blood:103
pub fn small_set_weight(mut sa: [u8; 5]) -> usize {
    let mut sw: usize = 0;
    for k in 0..5 {
        let mut dup: bool = 'done: {
            for j in 0..k {
                if ((sa)[j] == (sa)[k]) {
                    break 'done true;
                };
            }
            { false }
        };
        if !(dup) {
            sw = (sw + ((rx_BYTE_FREQ)[((sa)[k] as usize)] as usize));
        };
    }
    sw
}

// apps/bgrep/alt/plan.blood:112
pub fn best_set_range(
    mut needles: &Vec<Vec<u8>>,
    mut min_len: usize,
    mut fold: bool,
    mut skip_sc: Option<usize>,
) -> Option<SetRange> {
    if (min_len < 2) {
        return None;
    };
    let mut cap: usize = if (min_len < 8) { min_len } else { 8 };
    let mut best: Option<SetRange> = None;
    let mut best_score: Option<usize> = None;
    let mut col_spans: [Option<AltSpan>; 8] = [None; 8];
    for c in 0..cap {
        (col_spans)[c] = alt_span_col(&(*needles), c, fold, 1);
    }
    for sc in 0..cap {
        if let Some(sk) = (skip_sc)
            && (sc == sk)
        {
            continue;
        };
        let mut sa: [u8; 5] = match small_col_set(&(*needles), sc, fold) {
            Some(v) => v,
            None => continue,
        };
        let mut sw: usize = small_set_weight(sa);
        for rc in 0..cap {
            if (rc == sc) {
                continue;
            };
            let mut sp: AltSpan = match (col_spans)[rc] {
                Some(v) => v,
                None => continue,
            };
            let mut score: usize = (sw * sp.weight);
            if ((sp.fold_mask != 0u8) || !(improves(score, best_score))) {
                continue;
            };
            best_score = Some(score);
            let mut has2: bool = false;
            let mut rc2: usize = 0;
            let mut lo2: u8 = 0u8;
            let mut sp2: u8 = 0u8;
            let mut w2: Option<usize> = None;
            for r2 in 0..cap {
                if ((r2 == sc) || (r2 == rc)) {
                    continue;
                };
                if let Some(s2) = ((col_spans)[r2])
                    && (s2.fold_mask == 0u8)
                    && improves(s2.weight, w2)
                {
                    has2 = true;
                    rc2 = r2;
                    lo2 = s2.lo;
                    sp2 = s2.span;
                    w2 = Some(s2.weight);
                };
            }
            let mut mx: usize = if (sc > rc) { sc } else { rc };
            if has2 && (rc2 > mx) {
                mx = rc2;
            };
            best = Some(SetRange {
                set_col: sc,
                rng_col: rc,
                has_rng2: has2,
                rng2_col: rc2,
                max_col: mx,
                sa: sa,
                lo: sp.lo,
                span: sp.span,
                lo2: lo2,
                span2: sp2,
            });
        }
    }
    if let Some(bs) = (best_score)
        && (bs <= 1_500_000)
    {
        best
    } else {
        None
    }
}

// apps/bgrep/alt/plan.blood:151
pub fn alt_span_col(
    mut needles: &Vec<Vec<u8>>,
    mut col: usize,
    mut fold: bool,
    mut min_distinct: usize,
) -> Option<AltSpan> {
    let mut all_alpha: bool = fold;
    if fold {
        for i in 0..(*needles).len() {
            let mut h: &[u8] = ((*needles)[i]).as_slice();
            if ((col >= h.len()) || !(std_text_is_ascii_alpha((h)[col]))) {
                all_alpha = false;
                break;
            };
        }
    };
    let mut fm: u8 = if all_alpha { 32u8 } else { 0u8 };
    let mut vals: Vec<u8> = Vec::<u8>::new();
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (col >= h.len()) {
            return None;
        };
        let mut raw: u8 = (h)[col];
        if all_alpha {
            push_unique(&mut (vals), std_text_ascii_lower(raw));
        } else if fold {
            let mut v: u8 = std_text_ascii_lower(raw);
            push_unique(&mut (vals), v);
            push_unique(&mut (vals), unfold_byte(v));
        } else {
            push_unique(&mut (vals), raw);
        };
    }
    if ((vals).len() < min_distinct) {
        return None;
    };
    let mut lo: usize = 127;
    let mut hi: usize = 0;
    for i in 0..(vals).len() {
        let mut b: usize = ((vals)[i] as usize);
        if (b < lo) {
            lo = b;
        };
        if (b > hi) {
            hi = b;
        };
    }
    if ((hi >= 128) || ((hi - lo) > 32)) {
        return None;
    };
    let mut extra: usize = 0;
    let mut total: usize = 0;
    for b in lo..(hi + 1) {
        let mut f: usize = if all_alpha {
            freq_fold((b as u8))
        } else {
            ((rx_BYTE_FREQ)[b] as usize)
        };
        total = (total + f);
        if !(in_set(&((vals).as_slice()), (b as u8))) {
            extra = (extra + f);
        };
    }
    if (extra > 2000) {
        None
    } else {
        Some(AltSpan {
            lo: (lo as u8),
            span: ((hi - lo) as u8),
            fold_mask: fm,
            weight: total,
        })
    }
}

// apps/bgrep/alt/plan.blood:192
pub fn col_can_or32(mut needles: &Vec<Vec<u8>>, mut col: usize) -> bool {
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        if (((col >= h.len()) || ((h)[col] >= 128u8))
            || ((((h)[col] & 32u8) == 0u8) && !(std_text_is_ascii_alpha((h)[col]))))
        {
            return false;
        };
    }
    true
}

// apps/bgrep/alt/plan.blood:201
pub fn collect_pairs(
    mut needles: &Vec<Vec<u8>>,
    mut c0: usize,
    mut c1: usize,
    mut fm0: u8,
    mut fm1: u8,
    mut pa: &mut [u8; 8],
    mut pb: &mut [u8; 8],
    mut score: &mut usize,
) -> bool {
    let mut n: usize = 0;
    (*score) = 0;
    for i in 0..(*needles).len() {
        let mut h: &[u8] = ((*needles)[i]).as_slice();
        if (h.len() == 0) {
            continue;
        };
        let mut va: u8 = ((h)[c0] | fm0);
        let mut vb: u8 = ((h)[c1] | fm1);
        let mut dup: bool = 'done: {
            for k in 0..n {
                if ((*pa)[k] == va) && ((*pb)[k] == vb) {
                    break 'done true;
                };
            }
            { false }
        };
        if !(dup) {
            if (n >= 8) {
                return false;
            };
            (*pa)[n] = va;
            (*pb)[n] = vb;
            n = (n + 1);
            let mut fa: usize = if (fm0 != 0u8) {
                freq_fold(va)
            } else {
                ((rx_BYTE_FREQ)[(va as usize)] as usize)
            };
            let mut fb: usize = if (fm1 != 0u8) {
                freq_fold(vb)
            } else {
                ((rx_BYTE_FREQ)[(vb as usize)] as usize)
            };
            (*score) = ((*score) + (fa * fb));
        };
    }
    if (n == 0) {
        return false;
    };
    for k in n..8 {
        (*pa)[k] = (*pa)[0];
        (*pb)[k] = (*pb)[0];
    }
    true
}

// apps/bgrep/alt/plan.blood:221
pub fn best_pair_set(
    mut needles: &Vec<Vec<u8>>,
    mut min_len: usize,
    mut fold: bool,
) -> Option<PairSet> {
    if (min_len < 2) {
        return None;
    };
    let mut cap: usize = if (min_len < 8) { min_len } else { 8 };
    let mut best: Option<PairSet> = None;
    let mut best_score: Option<usize> = None;
    if !(fold) {
        let mut col_spans: [Option<AltSpan>; 8] = [None; 8];
        for c in 0..cap {
            (col_spans)[c] = alt_span_col(&(*needles), c, false, 1);
        }
        for sc in 0..cap {
            let mut sa: [u8; 8] = [0u8; 8];
            let mut ns: usize = 0;
            let mut sw: usize = 0;
            let mut ok: bool = 'done: {
                for i in 0..(*needles).len() {
                    let mut h: &[u8] = ((*needles)[i]).as_slice();
                    if (h.len() == 0) {
                        continue;
                    };
                    let mut v: u8 = (h)[sc];
                    let mut dup: bool = 'duplicate: {
                        for k in 0..ns {
                            if ((sa)[k] == v) {
                                break 'duplicate true;
                            };
                        }
                        { false }
                    };
                    if !(dup) {
                        if (ns >= 8) {
                            break 'done false;
                        };
                        (sa)[ns] = v;
                        ns = (ns + 1);
                        sw = (sw + ((rx_BYTE_FREQ)[(v as usize)] as usize));
                    };
                }
                { true }
            };
            if (!(ok) || (ns == 0)) {
                continue;
            };
            for k in ns..8 {
                (sa)[k] = (sa)[0];
            }
            for rc in 0..cap {
                if (rc == sc) {
                    continue;
                };
                let mut sp: AltSpan = match (col_spans)[rc] {
                    Some(v) => v,
                    None => continue,
                };
                let mut score: usize = (sw * sp.weight);
                if ((sp.fold_mask != 0u8) || !(improves(score, best_score))) {
                    continue;
                };
                let mut pa: [u8; 8] = [0u8; 8];
                let mut pb: [u8; 8] = [0u8; 8];
                let mut ps_sc: usize = 0;
                let mut has_pair: bool = collect_pairs(
                    &(*needles),
                    sc,
                    rc,
                    0u8,
                    0u8,
                    &mut (pa),
                    &mut (pb),
                    &mut (ps_sc),
                );
                best_score = Some(score);
                best = Some(PairSet {
                    c0: sc,
                    c1: rc,
                    c2: 0,
                    c3: 0,
                    max_col: if (sc > rc) { sc } else { rc },
                    sa: sa,
                    n_set: (ns as u8),
                    lo: sp.lo,
                    span: sp.span,
                    has_fast: true,
                    pa: pa,
                    pb: pb,
                    pc: [0u8; 8],
                    pd: [0u8; 8],
                    fm0: 0u8,
                    fm1: 0u8,
                    has_pair: has_pair,
                    has_trip: false,
                });
            }
        }
        if let Some(_) = (best)
            && let Some(bs) = (best_score)
            && (bs <= 1_800_000)
        {
            return best;
        };
    };
    let mut can_or: [bool; 8] = [false; 8];
    if fold {
        for c in 0..cap {
            (can_or)[c] = col_can_or32(&(*needles), c);
        }
    };
    best = None;
    best_score = None;
    for c0 in 0..cap {
        let mut fm0: u8 = if fold {
            if (can_or)[c0] { 32u8 } else { continue }
        } else {
            0u8
        };
        for c1 in (c0 + 1)..cap {
            let mut fm1: u8 = if fold {
                if (can_or)[c1] { 32u8 } else { continue }
            } else {
                0u8
            };
            let mut pa: [u8; 8] = [0u8; 8];
            let mut pb: [u8; 8] = [0u8; 8];
            let mut sc: usize = 0;
            if collect_pairs(
                &(*needles),
                c0,
                c1,
                fm0,
                fm1,
                &mut (pa),
                &mut (pb),
                &mut (sc),
            ) && improves(sc, best_score)
            {
                best_score = Some(sc);
                best = Some(PairSet {
                    c0: c0,
                    c1: c1,
                    c2: 0,
                    c3: 0,
                    max_col: c1,
                    sa: [0u8; 8],
                    n_set: 0u8,
                    lo: 0u8,
                    span: 0u8,
                    has_fast: false,
                    pa: pa,
                    pb: pb,
                    pc: [0u8; 8],
                    pd: [0u8; 8],
                    fm0: fm0,
                    fm1: fm1,
                    has_pair: true,
                    has_trip: false,
                });
            };
        }
    }
    if let Some(ps) = (best)
        && (cap >= 3)
        && ((*needles).len() <= 8)
    {
        let mut ex: [usize; 2] = [0; 2];
        let mut ne: usize = 0;
        for c in 0..cap {
            if (c != ps.c0) && (c != ps.c1) && (!(fold) || (can_or)[c]) && (ne < 2) {
                (ex)[ne] = c;
                ne = (ne + 1);
            };
        }
        if (ne >= 1) {
            let mut c2: usize = (ex)[0];
            let mut c3: usize = if (ne >= 2) { (ex)[1] } else { c2 };
            let mut fm: u8 = ps.fm0;
            let mut n: usize = 0;
            let mut qa: [u8; 8] = [0u8; 8];
            let mut qb: [u8; 8] = [0u8; 8];
            let mut qc: [u8; 8] = [0u8; 8];
            let mut qd: [u8; 8] = [0u8; 8];
            for i in 0..(*needles).len() {
                let mut h: &[u8] = ((*needles)[i]).as_slice();
                if (h.len() > 0) {
                    (qa)[n] = ((h)[ps.c0] | fm);
                    (qb)[n] = ((h)[ps.c1] | fm);
                    (qc)[n] = ((h)[c2] | fm);
                    (qd)[n] = ((h)[c3] | fm);
                    n = (n + 1);
                };
            }
            for k in n..8 {
                (qa)[k] = (qa)[0];
                (qb)[k] = (qb)[0];
                (qc)[k] = (qc)[0];
                (qd)[k] = (qd)[0];
            }
            let mut mx: usize = if (c3 > ps.max_col) { c3 } else { ps.max_col };
            if (n > 0) {
                return Some(PairSet {
                    c0: ps.c0,
                    c1: ps.c1,
                    c2: c2,
                    c3: c3,
                    max_col: mx,
                    sa: ps.sa,
                    n_set: 0u8,
                    lo: 0u8,
                    span: 0u8,
                    has_fast: false,
                    pa: qa,
                    pb: qb,
                    pc: qc,
                    pd: qd,
                    fm0: fm,
                    fm1: fm,
                    has_pair: true,
                    has_trip: true,
                });
            };
        };
    };
    best
}

// apps/bgrep/alt/plan.blood:281
pub fn best_small_pair(
    mut needles: &Vec<Vec<u8>>,
    mut min_len: usize,
    mut fold: bool,
    mut non_empty: usize,
    mut prefer_diff: bool,
) -> Option<SmallPair> {
    if (((min_len < 2) || (non_empty < 2)) || (non_empty > 3)) {
        return None;
    };
    let mut idx: [usize; 3] = [0; 3];
    let mut k: usize = 0;
    for i in 0..(*needles).len() {
        if (((*needles)[i]).len() > 0) && (k < 3) {
            (idx)[k] = i;
            k = (k + 1);
        };
    }
    let mut two: bool = (k == 2);
    let mut h0: &[u8] = ((*needles)[(idx)[0]]).as_slice();
    let mut h1: &[u8] = ((*needles)[(idx)[1]]).as_slice();
    let mut h2: &[u8] = if two {
        h0
    } else {
        ((*needles)[(idx)[2]]).as_slice()
    };
    let mut cap: usize = if (min_len < 16usize) {
        min_len
    } else {
        16usize
    };
    let mut best: Option<SmallPair> = None;
    let mut best_score: Option<usize> = None;
    let mut can_or: [bool; 16] = [false; 16];
    if fold {
        for c in 0..cap {
            (can_or)[c] = col_can_or32(&(*needles), c);
        }
    };
    for c0 in 0..cap {
        let mut fm0: u8 = if fold {
            if (can_or)[c0] { 32u8 } else { continue }
        } else {
            0u8
        };
        for c1 in (c0 + 1)..cap {
            let mut fm1: u8 = if fold {
                if (can_or)[c1] { 32u8 } else { continue }
            } else {
                0u8
            };
            if prefer_diff
                && ((h0)[c0] == (h1)[c0])
                && (two || ((h0)[c0] == (h2)[c0]))
                && ((h0)[c1] == (h1)[c1])
                && (two || ((h0)[c1] == (h2)[c1]))
            {
                continue;
            };
            let mut pa: [u8; 8] = [0u8; 8];
            let mut pb: [u8; 8] = [0u8; 8];
            let mut sc: usize = 0;
            if collect_pairs(
                &(*needles),
                c0,
                c1,
                fm0,
                fm1,
                &mut (pa),
                &mut (pb),
                &mut (sc),
            ) && improves(sc, best_score)
            {
                best_score = Some(sc);
                best = Some(SmallPair {
                    c0: c0,
                    c1: c1,
                    c2: 0,
                    a0: ((h0)[c0] | fm0),
                    b0: ((h0)[c1] | fm1),
                    d0: 0u8,
                    a1: ((h1)[c0] | fm0),
                    b1: ((h1)[c1] | fm1),
                    d1: 0u8,
                    a2: ((h2)[c0] | fm0),
                    b2: ((h2)[c1] | fm1),
                    d2: 0u8,
                    fm0: fm0,
                    fm1: fm1,
                    two: two,
                    has_c2: false,
                });
            };
        }
    }
    if let Some(sp) = (best)
        && (cap >= 3)
    {
        let mut best_c2: Option<usize> = None;
        let mut best_w2: Option<usize> = None;
        for c in 0..cap {
            if ((c == sp.c0) || (c == sp.c1)) {
                continue;
            };
            if fold && !((can_or)[c]) {
                continue;
            };
            let mut f0: usize = if fold {
                freq_fold((h0)[c])
            } else {
                ((rx_BYTE_FREQ)[((h0)[c] as usize)] as usize)
            };
            let mut f1: usize = if fold {
                freq_fold((h1)[c])
            } else {
                ((rx_BYTE_FREQ)[((h1)[c] as usize)] as usize)
            };
            let mut f2: usize = if two {
                0
            } else if fold {
                freq_fold((h2)[c])
            } else {
                ((rx_BYTE_FREQ)[((h2)[c] as usize)] as usize)
            };
            let mut w: usize = ((f0 + f1) + f2);
            if improves(w, best_w2) {
                best_w2 = Some(w);
                best_c2 = Some(c);
            };
        }
        if let Some(c2) = (best_c2) {
            let mut fm2: u8 = if fold { 32u8 } else { 0u8 };
            return Some(SmallPair {
                c0: sp.c0,
                c1: sp.c1,
                c2: c2,
                a0: sp.a0,
                b0: sp.b0,
                d0: ((h0)[c2] | fm2),
                a1: sp.a1,
                b1: sp.b1,
                d1: ((h1)[c2] | fm2),
                a2: sp.a2,
                b2: sp.b2,
                d2: ((h2)[c2] | fm2),
                fm0: sp.fm0,
                fm1: sp.fm1,
                two: two,
                has_c2: true,
            });
        };
    };
    best
}

// apps/bgrep/alt/plan.blood:345
pub fn quad_col_freq(mut b0: u8, mut b1: u8, mut b2: u8, mut b3: u8) -> usize {
    let mut s: usize = ((rx_BYTE_FREQ)[(b0 as usize)] as usize);
    if (b1 != b0) {
        s += ((rx_BYTE_FREQ)[(b1 as usize)] as usize);
    };
    if (b2 != b0) && (b2 != b1) {
        s += ((rx_BYTE_FREQ)[(b2 as usize)] as usize);
    };
    if (b3 != b0) && (b3 != b1) && (b3 != b2) {
        s += ((rx_BYTE_FREQ)[(b3 as usize)] as usize);
    };
    s
}

// apps/bgrep/alt/plan.blood:355
pub fn best_small_quad(
    mut needles: &Vec<Vec<u8>>,
    mut min_len: usize,
    mut non_empty: usize,
) -> Option<SmallQuad> {
    if ((min_len < 2usize) || (non_empty != 4usize)) {
        return None;
    };
    let mut idx: [usize; 4] = [0usize; 4];
    let mut k: usize = 0usize;
    for i in 0usize..(*needles).len() {
        if (((*needles)[i]).len() > 0usize) {
            if (k >= 4usize) {
                return None;
            };
            (idx)[k] = i;
            k += 1usize;
        };
    }
    if (k != 4usize) {
        return None;
    };
    let mut h0: &[u8] = ((*needles)[(idx)[0]]).as_slice();
    let mut h1: &[u8] = ((*needles)[(idx)[1]]).as_slice();
    let mut h2: &[u8] = ((*needles)[(idx)[2]]).as_slice();
    let mut h3: &[u8] = ((*needles)[(idx)[3]]).as_slice();
    if (((((h0).len() < min_len) || ((h1).len() < min_len)) || ((h2).len() < min_len))
        || ((h3).len() < min_len))
    {
        return None;
    };
    let mut cap: usize = if (min_len < 16usize) {
        min_len
    } else {
        16usize
    };
    let mut best_c0: usize = 0usize;
    let mut best_c1: usize = 1usize;
    let mut best_sc: usize = usize::MAX;
    let mut found: bool = false;
    for c0 in 0usize..cap {
        let mut a0: u8 = (h0)[c0];
        let mut a1: u8 = (h1)[c0];
        let mut a2: u8 = (h2)[c0];
        let mut a3: u8 = (h3)[c0];
        let mut fa0: usize = ((rx_BYTE_FREQ)[(a0 as usize)] as usize);
        let mut fa1: usize = ((rx_BYTE_FREQ)[(a1 as usize)] as usize);
        let mut fa2: usize = ((rx_BYTE_FREQ)[(a2 as usize)] as usize);
        let mut fa3: usize = ((rx_BYTE_FREQ)[(a3 as usize)] as usize);
        for c1 in (c0 + 1usize)..cap {
            let mut b0: u8 = (h0)[c1];
            let mut b1: u8 = (h1)[c1];
            let mut b2: u8 = (h2)[c1];
            let mut b3: u8 = (h3)[c1];
            let mut sc: usize = (fa0 * ((rx_BYTE_FREQ)[(b0 as usize)] as usize));
            if ((a1 != a0) || (b1 != b0)) {
                sc += (fa1 * ((rx_BYTE_FREQ)[(b1 as usize)] as usize));
            };
            if ((a2 != a0) || (b2 != b0)) && ((a2 != a1) || (b2 != b1)) {
                sc += (fa2 * ((rx_BYTE_FREQ)[(b2 as usize)] as usize));
            };
            if ((a3 != a0) || (b3 != b0))
                && ((a3 != a1) || (b3 != b1))
                && ((a3 != a2) || (b3 != b2))
            {
                sc += (fa3 * ((rx_BYTE_FREQ)[(b3 as usize)] as usize));
            };
            if (!(found) || (sc < best_sc)) {
                found = true;
                best_sc = sc;
                best_c0 = c0;
                best_c1 = c1;
            };
        }
    }
    if !(found) {
        return None;
    };
    let mut w0: usize = quad_col_freq((h0)[best_c0], (h1)[best_c0], (h2)[best_c0], (h3)[best_c0]);
    let mut w1: usize = quad_col_freq((h0)[best_c1], (h1)[best_c1], (h2)[best_c1], (h3)[best_c1]);
    let (fc0, fc1, fw0) = if (w1 < w0) {
        (best_c1, best_c0, w1)
    } else {
        (best_c0, best_c1, w0)
    };
    let mut rare_c0: bool = (fw0 <= 128usize);
    let mut has_c2: bool = false;
    let mut fc2: usize = 0usize;
    let mut best_w2: usize = usize::MAX;
    if (cap >= 3usize) {
        for c in 0usize..cap {
            if ((c == fc0) || (c == fc1)) {
                continue;
            };
            let mut wc: usize = quad_col_freq((h0)[c], (h1)[c], (h2)[c], (h3)[c]);
            if (!(has_c2) || (wc < best_w2)) {
                has_c2 = true;
                fc2 = c;
                best_w2 = wc;
            };
        }
    };
    Some(SmallQuad {
        c0: fc0,
        c1: fc1,
        c2: fc2,
        a0: (h0)[fc0],
        b0: (h0)[fc1],
        d0: if has_c2 { (h0)[fc2] } else { 0u8 },
        a1: (h1)[fc0],
        b1: (h1)[fc1],
        d1: if has_c2 { (h1)[fc2] } else { 0u8 },
        a2: (h2)[fc0],
        b2: (h2)[fc1],
        d2: if has_c2 { (h2)[fc2] } else { 0u8 },
        a3: (h3)[fc0],
        b3: (h3)[fc1],
        d3: if has_c2 { (h3)[fc2] } else { 0u8 },
        has_c2: has_c2,
        rare_c0: rare_c0,
    })
}

// apps/bgrep/alt/plan.blood:423
#[inline]
pub fn trigram_freq(mut h: &[u8], mut c: usize) -> usize {
    ((((rx_BYTE_FREQ)[((h)[c] as usize)] as usize)
        * ((rx_BYTE_FREQ)[((h)[(c + 1usize)] as usize)] as usize))
        * ((rx_BYTE_FREQ)[((h)[(c + 2usize)] as usize)] as usize))
}

// apps/bgrep/alt/plan.blood:429
pub fn best_quad_trigram_col(
    mut h0: &[u8],
    mut h1: &[u8],
    mut h2: &[u8],
    mut h3: &[u8],
    mut min_len: usize,
) -> usize {
    if (min_len <= 3usize) {
        return 0usize;
    };
    let mut max_c: usize = ((if (min_len > 16usize) {
        16usize
    } else {
        min_len
    }) - 3usize);
    let mut best_c: usize = 0usize;
    let mut best_sc: usize = usize::MAX;
    for c in 0usize..=max_c {
        let mut sc: usize = (((trigram_freq(h0, c) + trigram_freq(h1, c)) + trigram_freq(h2, c))
            + trigram_freq(h3, c));
        if (sc < best_sc) {
            best_sc = sc;
            best_c = c;
        };
    }
    best_c
}
