// Ported from pkg/regex/pcre/search.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/search.blood:8
#[inline]
pub fn pcre_first_pos(mut m: &PcreMatcher, mut hay: &[u8], mut from: usize) -> usize {
    let mut pos = if (from < (*m).plan.min_behind_bytes) {
        (*m).plan.min_behind_bytes
    } else {
        from
    };
    if (!((*m).unicode) || (pos >= hay.len())) {
        return pos;
    };
    if (pos == from) && ((*m).plan.min_match_bytes == 0) {
        return from;
    };
    align_utf8_ceil(hay, pos)
}

// pkg/regex/pcre/search.blood:16
#[inline]
pub fn pcre_step(mut m: &PcreMatcher, mut hay: &[u8], mut pos: usize) -> usize {
    if (!((*m).unicode) || ((hay)[pos] < 128)) {
        return (pos + 1);
    };
    let mut w = match_utf8(hay, pos);
    (pos + (if (w > 0) { w } else { 1 }))
}

// pkg/regex/pcre/search.blood:24
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LinearSearch {
    Hit { span: Span },
    Miss,
    OverBudget,
}

// pkg/regex/pcre/search.blood:34
pub fn pcre_anchor_window(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut k: usize,
    mut start_floor: usize,
) -> Option<Span> {
    if (k == 0) {
        return None;
    };
    let mut x_set: PcreSet = ((*m).sets)[((*m).plan.anchor.x_set as usize)].clone();
    let mut w_lo: usize = 0;
    let mut w_hi: usize = 0;
    if (pcre_set_prev_unit(&(x_set), hay, k) > 0) {
        w_lo = pcre_run_start(&(x_set), hay, k);
        w_hi = k;
    } else if (*m).plan.anchor.has_gap {
        let mut y_set: PcreSet = ((*m).sets)[((*m).plan.anchor.gap_set as usize)].clone();
        if (pcre_set_prev_unit(&(y_set), hay, k) == 0) {
            return None;
        };
        let mut g: usize = pcre_gap_start(&(y_set), hay, k, usize::MAX);
        if ((g == 0) || (pcre_set_prev_unit(&(x_set), hay, g) == 0)) {
            return None;
        };
        w_lo = pcre_run_start(&(x_set), hay, g);
        w_hi = g;
    } else {
        return None;
    };
    let mut lo: usize = std::cmp::max(w_lo, start_floor);
    if (lo >= w_hi) {
        return None;
    };
    Some(Span { lo: lo, hi: w_hi })
}

// pkg/regex/pcre/search.blood:68
pub fn pcre_run_skip(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut pos: usize,
    mut skip_checked: &mut usize,
) -> Option<usize> {
    if (!((*m).plan.anchor.ok) || !((*m).plan.anchor.run_skip_ok)) {
        return None;
    };
    if (pos < (*skip_checked)) {
        return None;
    };
    let mut xs: PcreSet = ((*m).sets)[((*m).plan.anchor.x_set as usize)].clone();
    if (pcre_set_unit(&(xs), hay, pos) == 0) {
        return None;
    };
    let mut e: usize = pcre_run_end(&(xs), hay, pos);
    if (e < hay.len()) && ByteMask_allows((*m).plan.anchor.follow_mask, (hay)[e]) {
        (*skip_checked) = e;
        return None;
    };
    Some(e)
}

// pkg/regex/pcre/search.blood:85
pub fn pcre_run_linear(
    mut ops: &[PcreOp],
    mut sets: &[PcreSet],
    mut lits: &[u8],
    mut hay: &[u8],
    mut entry_pc: u32,
    mut start_pos: usize,
    mut search_start: usize,
    mut work: &mut usize,
    mut limit: usize,
) -> ScanStep {
    let mut pc: usize = (entry_pc as usize);
    let mut pos: usize = start_pos;
    {
        loop {
            (*work) += 1;
            if ((*work) >= limit) {
                return ScanStep::OverBudget;
            };
            match (ops)[pc] {
                PcreOp::Byte { b: b } => {
                    if ((pos >= hay.len()) || ((hay)[pos] != b)) {
                        return ScanStep::Miss;
                    };
                    pos += 1;
                    pc += 1;
                }
                PcreOp::Bytes { off: off, len: len } => {
                    let mut o: usize = (off as usize);
                    let mut l: usize = (len as usize);
                    if !(pcre_exact_holds(hay, pos, &(&(lits)[o..(o + l)]))) {
                        return ScanStep::Miss;
                    };
                    pos += l;
                    pc += 1;
                }
                PcreOp::Char { ch: ch } => {
                    let (sc_val, w): (usize, usize) = pcre_decode_utf8(hay, pos);
                    if ((w == 0) || (sc_val != (ch as usize))) {
                        return ScanStep::Miss;
                    };
                    pos += w;
                    pc += 1;
                }
                PcreOp::Set { id: id } => {
                    let mut w: usize = pcre_set_unit(&((sets)[(id as usize)]), hay, pos);
                    if (w == 0) {
                        return ScanStep::Miss;
                    };
                    pos += w;
                    pc += 1;
                }
                PcreOp::RepSet {
                    set_id: set_id,
                    min: min,
                    max: max,
                    ..
                } => {
                    let mut set: PcreSet = (sets)[(set_id as usize)].clone();
                    let mut min_u: usize = (min as usize);
                    let mut max_u: usize = if (max == u32::MAX) {
                        usize::MAX
                    } else {
                        (max as usize)
                    };
                    let mut matched: usize = 0;
                    while (matched < max_u) && (pos < hay.len()) {
                        let mut w: usize = pcre_set_unit(&(set), hay, pos);
                        if (w == 0) {
                            break;
                        };
                        pos += w;
                        matched += 1;
                    }
                    (*work) += matched;
                    if ((*work) >= limit) {
                        return ScanStep::OverBudget;
                    };
                    if (matched < min_u) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::RepBytes {
                    off: off,
                    len: len,
                    min: min,
                    max: max,
                    ..
                } => {
                    let mut o: usize = (off as usize);
                    let mut l: usize = (len as usize);
                    let mut pat_sl: &[u8] = (&(lits)[o..(o + l)]);
                    let mut min_u: usize = (min as usize);
                    let mut max_u: usize = if (max == u32::MAX) {
                        usize::MAX
                    } else {
                        (max as usize)
                    };
                    let mut matched: usize = 0;
                    while (matched < max_u) && pcre_exact_holds(hay, pos, pat_sl) {
                        pos += l;
                        matched += 1;
                    }
                    (*work) += matched;
                    if ((*work) >= limit) {
                        return ScanStep::OverBudget;
                    };
                    if (matched < min_u) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::Anchor { kind: kind } => {
                    if !(pcre_check_anchor(kind, hay, pos, search_start)) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::WordBound {
                    set_id: set_id,
                    negate: negate,
                } => {
                    if !(pcre_check_word_bound(&((sets)[(set_id as usize)]), negate, hay, pos)) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::LookAheadLit {
                    off: off,
                    len: len,
                    positive: positive,
                } => {
                    let mut o: usize = (off as usize);
                    let mut l: usize = (len as usize);
                    if (pcre_exact_holds(hay, pos, &(&(lits)[o..(o + l)])) != positive) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::LookBehindLit {
                    off: off,
                    len: len,
                    positive: positive,
                } => {
                    let mut o: usize = (off as usize);
                    let mut l: usize = (len as usize);
                    let mut hit: bool =
                        ((pos >= l) && pcre_exact_holds(hay, (pos - l), &(&(lits)[o..(o + l)])));
                    if (hit != positive) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::LookAheadSet {
                    set_id: set_id,
                    positive: positive,
                } => {
                    let mut hit: bool = (pcre_set_unit(&((sets)[(set_id as usize)]), hay, pos) > 0);
                    if (hit != positive) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::LookBehindSet {
                    set_id: set_id,
                    positive: positive,
                } => {
                    let mut hit: bool =
                        (pcre_set_prev_unit(&((sets)[(set_id as usize)]), hay, pos) > 0);
                    if (hit != positive) {
                        return ScanStep::Miss;
                    };
                    pc += 1;
                }
                PcreOp::Match => return ScanStep::Hit { end: pos },
                _ => return ScanStep::Miss,
            };
        }
    }
}

// pkg/regex/pcre/search.blood:207
pub fn pcre_search_linear(mut m: &PcreMatcher, mut hay: &[u8], mut from: usize) -> LinearSearch {
    if (hay.len() < (*m).plan.min_line_bytes) {
        return LinearSearch::Miss;
    };
    let mut pos = pcre_first_pos(&(*m), hay, from);
    if (pos > hay.len()) {
        return LinearSearch::Miss;
    };
    let mut ops: &[PcreOp] = ((*m).ops).as_slice();
    let mut sets: &[PcreSet] = ((*m).sets).as_slice();
    let mut lits: &[u8] = ((*m).lit_pool).as_slice();
    let mut limit: usize = pcre_search_insn_ceiling(hay.len(), ((*m).ops).len());
    let mut work: usize = 0;
    let mut skip_checked: usize = 0;
    if (*m).anchored {
        if ((pos > 0) || (hay.len() < (*m).plan.min_match_bytes)) {
            return LinearSearch::Miss;
        };
        if (pos < hay.len()) && !(ByteMask_allows((*m).plan.start_mask, (hay)[pos])) {
            return LinearSearch::Miss;
        };
        if !(pcre_pos_masks_ok((*m).plan.pos_masks, hay, 0)) {
            return LinearSearch::Miss;
        };
        let mut out: ScanStep = pcre_run_linear(
            &(ops),
            &(sets),
            lits,
            hay,
            0u32,
            0,
            from,
            &mut (work),
            limit,
        );
        if let ScanStep::OverBudget = (out) {
            return LinearSearch::OverBudget;
        };
        if let ScanStep::Hit { end: end } = (out) {
            return LinearSearch::Hit {
                span: Span { lo: 0, hi: end },
            };
        };
        return LinearSearch::Miss;
    };
    if (*m).anchored_search {
        if ((pos != from) || ((hay.len() - pos) < (*m).plan.min_match_bytes)) {
            return LinearSearch::Miss;
        };
        if (pos < hay.len()) && !(ByteMask_allows((*m).plan.start_mask, (hay)[pos])) {
            return LinearSearch::Miss;
        };
        if !(pcre_pos_masks_ok((*m).plan.pos_masks, hay, pos)) {
            return LinearSearch::Miss;
        };
        let mut out: ScanStep = pcre_run_linear(
            &(ops),
            &(sets),
            lits,
            hay,
            0u32,
            pos,
            from,
            &mut (work),
            limit,
        );
        if let ScanStep::OverBudget = (out) {
            return LinearSearch::OverBudget;
        };
        if let ScanStep::Hit { end: end } = (out) {
            return LinearSearch::Hit {
                span: Span { lo: pos, hi: end },
            };
        };
        return LinearSearch::Miss;
    };
    if (*m).plan.anchor.ok && (*m).plan.anchor.use_lit {
        return pcre_search_linear_anchor(&(*m), hay, pos);
    };
    let mut min_m: usize = (*m).plan.min_match_bytes;
    let mut smask: ByteMask = (*m).plan.start_mask;
    let mut pm: PcrePosMasks = (*m).plan.pos_masks;
    let mut covers: bool = (*m).lit_covers_masks;
    let mut skip_pc: u32 = (*m).lit_skip_pc;
    let mut skip_b: usize = (*m).lit_skip_bytes;
    {
        loop {
            match (*m).plan.start_scan.clone() {
                PcreStartScan::Lit {
                    lit: lit,
                    behind_shift: behind_shift,
                } => {
                    if (pos < behind_shift) {
                        pos = behind_shift;
                    };
                    if (pos > hay.len()) {
                        return LinearSearch::Miss;
                    };
                    let mut hit: usize = match pcre_lit_find_budgeted(
                        &(lit),
                        hay,
                        (pos - behind_shift),
                        &mut (work),
                        limit,
                    ) {
                        ScanStep::Hit { end: end } => end,
                        ScanStep::Miss => return LinearSearch::Miss,
                        ScanStep::OverBudget => return LinearSearch::OverBudget,
                    };
                    if ((hit >= hay.len()) || ((hit + behind_shift) > hay.len())) {
                        return LinearSearch::Miss;
                    };
                    pos = (hit + behind_shift);
                }
                PcreStartScan::Skip { kind: kind } => {
                    let mut hit: usize = skip_next(kind, hay, pos);
                    if (hit >= hay.len()) {
                        return LinearSearch::Miss;
                    };
                    pos = hit;
                }
                PcreStartScan::WordStart { .. } => {
                    let mut hit: usize = pcre_next_word_start(hay, pos);
                    if (hit >= hay.len()) {
                        return LinearSearch::Miss;
                    };
                    pos = hit;
                }
                PcreStartScan::None => (),
            };
            if ((hay.len() - pos) < min_m) {
                return LinearSearch::Miss;
            };
            let mut quick_ok: bool = covers;
            if !(quick_ok) {
                quick_ok = true;
                if (pos < hay.len()) && !(ByteMask_allows(smask, (hay)[pos])) {
                    quick_ok = false;
                } else if (pm.len > 0u8) && !(pcre_pos_masks_ok(pm, hay, pos)) {
                    quick_ok = false;
                };
            };
            if quick_ok {
                let mut out: ScanStep = pcre_run_linear(
                    &(ops),
                    &(sets),
                    lits,
                    hay,
                    skip_pc,
                    (pos + skip_b),
                    from,
                    &mut (work),
                    limit,
                );
                if let ScanStep::OverBudget = (out) {
                    return LinearSearch::OverBudget;
                };
                if let ScanStep::Hit { end: end } = (out) {
                    return LinearSearch::Hit {
                        span: Span { lo: pos, hi: end },
                    };
                };
            };
            if (pos >= hay.len()) {
                return LinearSearch::Miss;
            };
            if let Some(skip_to) = (pcre_run_skip(&(*m), hay, pos, &mut (skip_checked))) {
                if (skip_to >= hay.len()) {
                    return LinearSearch::Miss;
                };
                pos = skip_to;
                continue;
            };
            pos = pcre_step(&(*m), hay, pos);
        }
    }
}

// pkg/regex/pcre/search.blood:297
#[inline]
pub fn pcre_charge_work(mut work: &mut usize, mut limit: usize, mut cost: usize) -> bool {
    if (((*work) >= limit) || (cost >= (limit - (*work)))) {
        (*work) = limit;
        return false;
    };
    (*work) += cost;
    true
}

// pkg/regex/pcre/search.blood:308
pub fn pcre_lit_find_budgeted(
    mut lit: &PcreLitSpec,
    mut d: &[u8],
    mut from: usize,
    mut work: &mut usize,
    mut limit: usize,
) -> ScanStep {
    let mut bv: &[u8] = ((*lit).bytes).as_slice();
    let mut m: usize = bv.len();
    if (m == 0) {
        if !(pcre_charge_work(&mut (*work), limit, 1)) {
            return ScanStep::OverBudget;
        };
        return if (from <= d.len()) {
            ScanStep::Hit { end: from }
        } else {
            ScanStep::Miss
        };
    };
    if ((from >= d.len()) || ((d.len() - from) < m)) {
        return ScanStep::Miss;
    };
    if (m == 1) && !((*lit).any_fold) {
        let mut hit: usize = std_bytes_find_byte(&(d), from, d.len(), (bv)[0]);
        let mut scanned: usize = if (hit < d.len()) {
            ((hit - from) + 1)
        } else {
            (d.len() - from)
        };
        if !(pcre_charge_work(&mut (*work), limit, scanned)) {
            return ScanStep::OverBudget;
        };
        return if (hit < d.len()) {
            ScanStep::Hit { end: hit }
        } else {
            ScanStep::Miss
        };
    };
    let mut o1: usize = if ((*lit).o1 < m) { (*lit).o1 } else { 0 };
    let mut o2: usize = if ((*lit).o2 < m) { (*lit).o2 } else { o1 };
    let mut c1: u8 = if ((*lit).o1 < m) { (*lit).c1 } else { (bv)[0] };
    let mut c2: u8 = if ((*lit).o2 < m) { (*lit).c2 } else { c1 };
    if (*lit).any_fold {
        let mut m1: u8 = if ((*lit).o1 < m) {
            (*lit).m1
        } else if (((*lit).fmask & 1usize) != 0) {
            32u8
        } else {
            0u8
        };
        let mut m2: u8 = if ((*lit).o2 < m) { (*lit).m2 } else { m1 };
        let mut f1: bool = (m1 != 0u8);
        let mut last: usize = (((d.len() - m) + o1) + 1);
        let mut scan: usize = (from + o1);
        while (scan < last) {
            if ((*work) >= limit) {
                return ScanStep::OverBudget;
            };
            let mut rem: usize = (limit - (*work));
            let mut probe_last: usize = if (rem < (last - scan)) {
                (scan + rem)
            } else {
                last
            };
            let mut hit: usize = pf_scan_byte(d, scan, probe_last, c1, f1);
            if (hit >= probe_last) {
                if (probe_last < last) {
                    let _ = pcre_charge_work(&mut (*work), limit, rem);
                    return ScanStep::OverBudget;
                };
                return if pcre_charge_work(&mut (*work), limit, (last - scan)) {
                    ScanStep::Miss
                } else {
                    ScanStep::OverBudget
                };
            };
            if !(pcre_charge_work(&mut (*work), limit, ((hit - scan) + m))) {
                return ScanStep::OverBudget;
            };
            let mut cand: usize = (hit - o1);
            if (((d)[(cand + o2)] | m2) == c2) && eq_fold_lit(d, cand, bv, (*lit).fmask) {
                return ScanStep::Hit { end: cand };
            };
            scan = (hit + 1);
        }
        return ScanStep::Miss;
    };
    let mut starts: usize = (((d.len() - from) - m) + 1);
    let mut a: &[u8] = (&(d)[(from + o1)..((from + o1) + starts)]);
    let mut at: usize = 0;
    if (starts >= 2048) {
        let mut fp: usize = 0;
        while (at < starts) {
            let mut hit: usize = pcre_next_byte256(a, at, c1);
            if (hit >= starts) {
                return if pcre_charge_work(&mut (*work), limit, (starts - at)) {
                    ScanStep::Miss
                } else {
                    ScanStep::OverBudget
                };
            };
            if !(pcre_charge_work(&mut (*work), limit, ((hit - at) + m))) {
                return ScanStep::OverBudget;
            };
            if pcre_exact_holds(d, (from + hit), bv) {
                return ScanStep::Hit { end: (from + hit) };
            };
            fp += 1;
            at = (hit + 1);
            if (fp >= 8) && (at < (fp * 2048)) {
                break;
            };
        }
    };
    if (o1 == o2) {
        while (at < starts) {
            let mut hit: usize = pcre_next_byte256(a, at, c1);
            if (hit >= starts) {
                return if pcre_charge_work(&mut (*work), limit, (starts - at)) {
                    ScanStep::Miss
                } else {
                    ScanStep::OverBudget
                };
            };
            if !(pcre_charge_work(&mut (*work), limit, ((hit - at) + m))) {
                return ScanStep::OverBudget;
            };
            if pcre_exact_holds(d, (from + hit), bv) {
                return ScanStep::Hit { end: (from + hit) };
            };
            at = (hit + 1);
        }
        return ScanStep::Miss;
    };
    let mut b: &[u8] = (&(d)[(from + o2)..((from + o2) + starts)]);
    while (at < starts) {
        let mut hit: usize = pcre_next_pair128(a, b, at, c1, c2);
        if (hit >= starts) {
            return if pcre_charge_work(&mut (*work), limit, (starts - at)) {
                ScanStep::Miss
            } else {
                ScanStep::OverBudget
            };
        };
        if !(pcre_charge_work(&mut (*work), limit, ((hit - at) + m))) {
            return ScanStep::OverBudget;
        };
        if pcre_exact_holds(d, (from + hit), bv) {
            return ScanStep::Hit { end: (from + hit) };
        };
        at = (hit + 1);
    }
    ScanStep::Miss
}

// pkg/regex/pcre/search.blood:400
#[inline]
pub fn pcre_lit_find_scratch(
    mut lit: &PcreLitSpec,
    mut hay: &[u8],
    mut from: usize,
    mut sc: &mut PcreScratch,
) -> ScanStep {
    let mut limit: usize = (*sc).insn_ceiling;
    let mut out: ScanStep =
        pcre_lit_find_budgeted(&(*lit), hay, from, &mut ((*sc).total_insns), limit);
    if let ScanStep::OverBudget = (out) {
        (*sc).budget_hit = true;
    };
    out
}

// pkg/regex/pcre/search.blood:412
pub fn pcre_search_linear_anchor(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut from: usize,
) -> LinearSearch {
    let mut ops: &[PcreOp] = ((*m).ops).as_slice();
    let mut sets: &[PcreSet] = ((*m).sets).as_slice();
    let mut lits: &[u8] = ((*m).lit_pool).as_slice();
    let mut limit: usize = pcre_search_insn_ceiling(hay.len(), ((*m).ops).len());
    let mut work: usize = 0;
    let mut scan_from: usize = from;
    while (scan_from < hay.len()) {
        let mut k: usize = match pcre_lit_find_budgeted(
            &((*m).plan.anchor.lit),
            hay,
            scan_from,
            &mut (work),
            limit,
        ) {
            ScanStep::Hit { end: end } => end,
            ScanStep::Miss => return LinearSearch::Miss,
            ScanStep::OverBudget => return LinearSearch::OverBudget,
        };
        if let Some(win) = (pcre_anchor_window(&(*m), hay, k, from)) {
            let mut p: usize = win.lo;
            while (p < win.hi) {
                let mut out: ScanStep = pcre_run_linear(
                    &(ops),
                    &(sets),
                    lits,
                    hay,
                    0u32,
                    p,
                    from,
                    &mut (work),
                    limit,
                );
                if let ScanStep::OverBudget = (out) {
                    return LinearSearch::OverBudget;
                };
                if let ScanStep::Hit { end: end } = (out) {
                    return LinearSearch::Hit {
                        span: Span { lo: p, hi: end },
                    };
                };
                p = pcre_step(&(*m), hay, p);
            }
        };
        scan_from = (k + 1);
    }
    LinearSearch::Miss
}

// pkg/regex/pcre/search.blood:443
#[inline]
pub fn pcre_reset_slots(mut sc: &mut PcreScratch) -> () {
    let mut nc: usize = ((*sc).caps).len();
    for i in 0..nc {
        ((*sc).caps)[i] = None;
    }
    let mut no: usize = ((*sc).open_caps).len();
    for i in 0..no {
        ((*sc).open_caps)[i] = None;
    }
    let mut nl: usize = ((*sc).loops).len();
    for i in 0..nl {
        ((*sc).loops)[i] = None;
    }
}

// pkg/regex/pcre/search.blood:457
pub fn pcre_search_anchor(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
    mut sc: &mut PcreScratch,
) -> bool {
    let mut has_state: bool = (((*m).active_captures > 0) || ((*m).loop_slots > 0));
    let mut start_floor: usize = if (at > (*m).plan.min_behind_bytes) {
        at
    } else {
        (*m).plan.min_behind_bytes
    };
    let mut scan_from: usize = start_floor;
    while (scan_from < hay.len()) {
        let mut k: usize =
            match pcre_lit_find_scratch(&((*m).plan.anchor.lit), hay, scan_from, &mut (*sc)) {
                ScanStep::Hit { end: end } => end,
                ScanStep::Miss => return false,
                ScanStep::OverBudget => {
                    ((*sc).trail).clear();
                    if has_state {
                        pcre_reset_slots(&mut (*sc));
                    };
                    return false;
                }
            };
        if let Some(win) = (pcre_anchor_window(&(*m), hay, k, start_floor)) {
            let mut p: usize = win.lo;
            while (p < win.hi) {
                let mut out: ExecOutcome =
                    pcre_run_sub_scratch(&(*m), hay, 0u32, p, p, None, &mut (*sc), 0);
                match out {
                    ExecOutcome::Matched => return true,
                    ExecOutcome::BudgetExceeded => {
                        ((*sc).trail).clear();
                        if has_state {
                            pcre_reset_slots(&mut (*sc));
                        };
                        (*sc).budget_hit = true;
                        return false;
                    }
                    ExecOutcome::NoMatch => {
                        ((*sc).trail).clear();
                        if has_state {
                            pcre_reset_slots(&mut (*sc));
                        };
                    }
                };
                if !(pcre_next_attempt(&mut (*sc))) {
                    return false;
                };
                p = pcre_step(&(*m), hay, p);
            }
        };
        scan_from = (k + 1);
    }
    false
}

// pkg/regex/pcre/search.blood:505
pub fn pcre_search_into_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut from: usize,
    mut sc: &mut PcreScratch,
) -> bool {
    pcre_clear_budget(&mut (*sc), hay.len(), ((*m).ops).len());
    pcre_search_with_budget(&(*m), hay, from, &mut (*sc))
}

// pkg/regex/pcre/search.blood:513
pub fn pcre_search_with_budget(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut from: usize,
    mut sc: &mut PcreScratch,
) -> bool {
    pcre_ensure_slots(&(*m), &mut (*sc));
    (*sc).search_start = from;
    ((*sc).trail).clear();
    ((*sc).choices).clear();
    let mut has_state: bool = (((*m).active_captures > 0) || ((*m).loop_slots > 0));
    if has_state {
        pcre_reset_slots(&mut (*sc));
    };
    if (hay.len() < (*m).plan.min_line_bytes) {
        return false;
    };
    let mut pos = pcre_first_pos(&(*m), hay, from);
    if (pos > hay.len()) {
        return false;
    };
    if (*m).anchored {
        if ((pos > 0) || (hay.len() < (*m).plan.min_match_bytes)) {
            return false;
        };
        if (pos < hay.len()) && !(ByteMask_allows((*m).plan.start_mask, (hay)[pos])) {
            return false;
        };
        if !(pcre_pos_masks_ok((*m).plan.pos_masks, hay, 0)) {
            return false;
        };
        let mut out: ExecOutcome =
            pcre_run_sub_scratch(&(*m), hay, 0u32, 0, 0, None, &mut (*sc), 0);
        if let ExecOutcome::BudgetExceeded = (out) {
            ((*sc).trail).clear();
            if has_state {
                pcre_reset_slots(&mut (*sc));
            };
            (*sc).budget_hit = true;
            return false;
        };
        return matches!(out, ExecOutcome::Matched);
    };
    if (*m).anchored_search {
        if ((pos != from) || ((hay.len() - pos) < (*m).plan.min_match_bytes)) {
            return false;
        };
        if (pos < hay.len()) && !(ByteMask_allows((*m).plan.start_mask, (hay)[pos])) {
            return false;
        };
        if !(pcre_pos_masks_ok((*m).plan.pos_masks, hay, pos)) {
            return false;
        };
        let mut out: ExecOutcome =
            pcre_run_sub_scratch(&(*m), hay, 0u32, pos, pos, None, &mut (*sc), 0);
        if let ExecOutcome::BudgetExceeded = (out) {
            ((*sc).trail).clear();
            if has_state {
                pcre_reset_slots(&mut (*sc));
            };
            (*sc).budget_hit = true;
            return false;
        };
        return matches!(out, ExecOutcome::Matched);
    };
    if (*m).plan.anchor.ok && (*m).plan.anchor.use_lit {
        return pcre_search_anchor(&(*m), hay, pos, &mut (*sc));
    };
    let mut min_m: usize = (*m).plan.min_match_bytes;
    let mut smask: ByteMask = (*m).plan.start_mask;
    let mut pm: PcrePosMasks = (*m).plan.pos_masks;
    let mut covers: bool = (*m).lit_covers_masks;
    let mut skip_pc: u32 = (*m).lit_skip_pc;
    let mut skip_b: usize = (*m).lit_skip_bytes;
    let mut skip_checked: usize = 0;
    {
        loop {
            match (*m).plan.start_scan.clone() {
                PcreStartScan::Lit {
                    lit: lit,
                    behind_shift: behind_shift,
                } => {
                    if (pos < behind_shift) {
                        pos = behind_shift;
                    };
                    if (pos > hay.len()) {
                        return false;
                    };
                    let mut hit: usize = match pcre_lit_find_scratch(
                        &(lit),
                        hay,
                        (pos - behind_shift),
                        &mut (*sc),
                    ) {
                        ScanStep::Hit { end: end } => end,
                        ScanStep::Miss => return false,
                        ScanStep::OverBudget => {
                            ((*sc).trail).clear();
                            if has_state {
                                pcre_reset_slots(&mut (*sc));
                            };
                            return false;
                        }
                    };
                    if ((hit >= hay.len()) || (behind_shift > (hay.len() - hit))) {
                        return false;
                    };
                    pos = (hit + behind_shift);
                }
                PcreStartScan::Skip { kind: kind } => {
                    let mut hit: usize = skip_next(kind, hay, pos);
                    if (hit >= hay.len()) {
                        return false;
                    };
                    pos = hit;
                }
                PcreStartScan::WordStart { .. } => {
                    let mut hit: usize = pcre_next_word_start(hay, pos);
                    if (hit >= hay.len()) {
                        return false;
                    };
                    pos = hit;
                }
                PcreStartScan::None => (),
            };
            if ((hay.len() - pos) < min_m) {
                return false;
            };
            let mut quick_ok: bool = covers;
            if !(quick_ok) {
                quick_ok = true;
                if (pos < hay.len()) && !(ByteMask_allows(smask, (hay)[pos])) {
                    quick_ok = false;
                } else if (pm.len > 0u8) && !(pcre_pos_masks_ok(pm, hay, pos)) {
                    quick_ok = false;
                };
            };
            if quick_ok {
                let mut out: ExecOutcome = pcre_run_sub_scratch(
                    &(*m),
                    hay,
                    skip_pc,
                    (pos + skip_b),
                    pos,
                    None,
                    &mut (*sc),
                    0,
                );
                match out {
                    ExecOutcome::Matched => return true,
                    ExecOutcome::BudgetExceeded => {
                        ((*sc).trail).clear();
                        if has_state {
                            pcre_reset_slots(&mut (*sc));
                        };
                        (*sc).budget_hit = true;
                        return false;
                    }
                    ExecOutcome::NoMatch => (),
                };
                ((*sc).trail).clear();
                if has_state {
                    pcre_reset_slots(&mut (*sc));
                };
                if !(pcre_next_attempt(&mut (*sc))) {
                    return false;
                };
            };
            if (pos >= hay.len()) {
                return false;
            };
            if let Some(skip_to) = (pcre_run_skip(&(*m), hay, pos, &mut (skip_checked))) {
                if (skip_to >= hay.len()) {
                    return false;
                };
                pos = skip_to;
                continue;
            };
            pos = pcre_step(&(*m), hay, pos);
        }
    }
}
