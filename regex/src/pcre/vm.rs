// Ported from pkg/regex/pcre/vm.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/vm.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ExecOutcome {
    Matched,
    NoMatch,
    BudgetExceeded,
}

// pkg/regex/pcre/vm.blood:17
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ScanStep {
    Hit { end: usize },
    Miss,
    OverBudget,
}

// pkg/regex/pcre/vm.blood:26
#[inline]
pub fn pcre_in_bt(mut sc: &PcreScratch, mut choice_base: usize, mut depth: usize) -> bool {
    ((((*sc).choices).len() > choice_base) || (depth > 0))
}

// pkg/regex/pcre/vm.blood:35
#[inline]
pub fn pcre_rep_cap(mut sc: &PcreScratch, mut max_u: usize, mut in_bt: bool) -> Option<usize> {
    if !(in_bt) {
        return Some(max_u);
    };
    if ((*sc).steps >= PCRE_STEP_BUDGET) {
        return None;
    };
    let mut rem_scaled: usize = ((PCRE_STEP_BUDGET - (*sc).steps) * PCRE_UNIT_STEP);
    Some(if (max_u < rem_scaled) {
        max_u
    } else {
        rem_scaled
    })
}

// pkg/regex/pcre/vm.blood:48
#[inline]
pub fn pcre_charge_units(
    mut sc: &mut PcreScratch,
    mut units: usize,
    mut in_bt: bool,
    mut capped: bool,
) -> bool {
    if in_bt {
        (*sc).steps += (units >> PCRE_UNIT_SHIFT);
        return !(capped && ((*sc).steps >= PCRE_STEP_BUDGET));
    };
    (*sc).total_insns += units;
    ((*sc).total_insns < (*sc).insn_ceiling)
}

// pkg/regex/pcre/vm.blood:61
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreChoice {
    pub pc: u32,
    pub trail_len: u32,
    pub back_step: u32,
    pub pos: usize,
    pub back_min: Option<usize>,
}

// pkg/regex/pcre/vm.blood:71
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PcreTrailKind {
    Cap,
    OpenCap,
    Loop,
}

// pkg/regex/pcre/vm.blood:79
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreTrail {
    pub kind: PcreTrailKind,
    pub slot: u16,
    pub prev: Option<usize>,
}

// pkg/regex/pcre/vm.blood:86
pub fn pcre_unwind(
    mut trail: &mut Vec<PcreTrail>,
    mut target_len: usize,
    mut caps: &mut Vec<Option<usize>>,
    mut open_caps: &mut Vec<Option<usize>>,
    mut loops: &mut Vec<Option<usize>>,
) -> () {
    while ((*trail).len() > target_len) {
        let mut t: PcreTrail =
            match (|| -> Result<_, NotFound> { Ok({ ((*trail).pop().ok_or(NotFound {}))? }) })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
        match t.kind {
            PcreTrailKind::Cap => {
                (*caps)[(t.slot as usize)] = t.prev;
            }
            PcreTrailKind::OpenCap => {
                (*open_caps)[(t.slot as usize)] = t.prev;
            }
            PcreTrailKind::Loop => {
                (*loops)[(t.slot as usize)] = t.prev;
            }
        };
    }
}

// pkg/regex/pcre/vm.blood:107
#[inline]
pub fn pcre_trail_push(mut sc: &mut PcreScratch, mut t: PcreTrail) -> bool {
    if (((*sc).trail).len() >= PCRE_MAX_TRAIL) {
        return false;
    };
    ((*sc).trail).push(t);
    true
}

// pkg/regex/pcre/vm.blood:114
pub fn pcre_eval_look_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut sub: PcreSub,
    mut pos: usize,
    mut sc: &mut PcreScratch,
    mut depth: usize,
) -> ExecOutcome {
    if (depth >= PCRE_MAX_DEPTH) {
        return ExecOutcome::NoMatch;
    };
    match sub.kind {
        PcreLookKind::PosAhead | PcreLookKind::NegAhead => {
            let mut mark: usize = ((*sc).trail).len();
            let mut res: ExecOutcome = pcre_run_sub_scratch(
                &(*m),
                hay,
                sub.entry,
                pos,
                pos,
                None,
                &mut (*sc),
                (depth + 1),
            );
            match res {
                ExecOutcome::BudgetExceeded => ExecOutcome::BudgetExceeded,
                ExecOutcome::Matched => {
                    if let PcreLookKind::PosAhead = (sub.kind) {
                        ExecOutcome::Matched
                    } else {
                        pcre_unwind(
                            &mut ((*sc).trail),
                            mark,
                            &mut ((*sc).caps),
                            &mut ((*sc).open_caps),
                            &mut ((*sc).loops),
                        );
                        ExecOutcome::NoMatch
                    }
                }
                ExecOutcome::NoMatch => {
                    pcre_unwind(
                        &mut ((*sc).trail),
                        mark,
                        &mut ((*sc).caps),
                        &mut ((*sc).open_caps),
                        &mut ((*sc).loops),
                    );
                    if let PcreLookKind::PosAhead = (sub.kind) {
                        ExecOutcome::NoMatch
                    } else {
                        ExecOutcome::Matched
                    }
                }
            }
        }
        PcreLookKind::PosBehind | PcreLookKind::NegBehind => {
            let mut is_pos: bool = matches!(sub.kind, PcreLookKind::PosBehind);
            if (sub.min_width == sub.max_width) {
                let mut cur: usize = pos;
                let mut ok_back: bool = true;
                if sub.byte_units {
                    if (sub.min_width <= pos) {
                        cur = (pos - sub.min_width);
                    } else {
                        ok_back = false;
                    };
                } else {
                    for _i in 0..sub.min_width {
                        if (cur > 0) && ((hay)[(cur - 1)] < 128u8) {
                            cur -= 1;
                        } else {
                            match pcre_prev_scalar(hay, cur) {
                                Some(prev) => {
                                    cur = prev;
                                }
                                None => {
                                    ok_back = false;
                                    break;
                                }
                            };
                        };
                    }
                };
                if !(ok_back) {
                    return if is_pos {
                        ExecOutcome::NoMatch
                    } else {
                        ExecOutcome::Matched
                    };
                };
                let mut mark: usize = ((*sc).trail).len();
                let mut res: ExecOutcome = pcre_run_sub_scratch(
                    &(*m),
                    hay,
                    sub.entry,
                    cur,
                    cur,
                    Some(pos),
                    &mut (*sc),
                    (depth + 1),
                );
                return match res {
                    ExecOutcome::BudgetExceeded => ExecOutcome::BudgetExceeded,
                    ExecOutcome::Matched => {
                        if is_pos {
                            ExecOutcome::Matched
                        } else {
                            pcre_unwind(
                                &mut ((*sc).trail),
                                mark,
                                &mut ((*sc).caps),
                                &mut ((*sc).open_caps),
                                &mut ((*sc).loops),
                            );
                            ExecOutcome::NoMatch
                        }
                    }
                    ExecOutcome::NoMatch => {
                        pcre_unwind(
                            &mut ((*sc).trail),
                            mark,
                            &mut ((*sc).caps),
                            &mut ((*sc).open_caps),
                            &mut ((*sc).loops),
                        );
                        if is_pos {
                            ExecOutcome::NoMatch
                        } else {
                            ExecOutcome::Matched
                        }
                    }
                };
            };
            let mut starts_base: usize = ((*sc).look_starts).len();
            ((*sc).look_starts).push(pos);
            if sub.byte_units {
                let mut span: usize = if (sub.max_width > pos) {
                    pos
                } else {
                    sub.max_width
                };
                let mut w: usize = 1;
                while (w <= span) {
                    ((*sc).look_starts).push((pos - w));
                    w += 1;
                }
            } else {
                let mut cur: usize = pos;
                for _i in 0..sub.max_width {
                    if (cur > 0) && ((hay)[(cur - 1)] < 128u8) {
                        cur -= 1;
                        ((*sc).look_starts).push(cur);
                    } else {
                        match pcre_prev_scalar(hay, cur) {
                            Some(prev) => {
                                cur = prev;
                                ((*sc).look_starts).push(cur);
                            }
                            None => break,
                        };
                    };
                }
            };
            let mut avail: usize = ((((*sc).look_starts).len() - starts_base) - 1);
            if (avail < sub.min_width) {
                ((*sc).look_starts).truncate(starts_base);
                return if is_pos {
                    ExecOutcome::NoMatch
                } else {
                    ExecOutcome::Matched
                };
            };
            if (sub.arms_len > 0u16) {
                let mut base_arm: usize = (sub.arms_off as usize);
                let mut n_arms: usize = (sub.arms_len as usize);
                for ai in 0..n_arms {
                    let mut arm: PcreLookArm = ((*m).look_arms)[(base_arm + ai)];
                    let mut amin: usize = (arm.min_width as usize);
                    if (avail < amin) {
                        continue;
                    };
                    let mut amax: usize = (arm.max_width as usize);
                    let mut w: usize = if (avail < amax) { avail } else { amax };
                    {
                        loop {
                            let mut start_off: usize = ((*sc).look_starts)[(starts_base + w)];
                            let mut mark: usize = ((*sc).trail).len();
                            let mut res: ExecOutcome = pcre_run_sub_scratch(
                                &(*m),
                                hay,
                                arm.entry,
                                start_off,
                                start_off,
                                Some(pos),
                                &mut (*sc),
                                (depth + 1),
                            );
                            match res {
                                ExecOutcome::BudgetExceeded => {
                                    ((*sc).look_starts).truncate(starts_base);
                                    return ExecOutcome::BudgetExceeded;
                                }
                                ExecOutcome::Matched => {
                                    ((*sc).look_starts).truncate(starts_base);
                                    if is_pos {
                                        return ExecOutcome::Matched;
                                    } else {
                                        pcre_unwind(
                                            &mut ((*sc).trail),
                                            mark,
                                            &mut ((*sc).caps),
                                            &mut ((*sc).open_caps),
                                            &mut ((*sc).loops),
                                        );
                                        return ExecOutcome::NoMatch;
                                    };
                                }
                                ExecOutcome::NoMatch => {
                                    pcre_unwind(
                                        &mut ((*sc).trail),
                                        mark,
                                        &mut ((*sc).caps),
                                        &mut ((*sc).open_caps),
                                        &mut ((*sc).loops),
                                    );
                                }
                            };
                            if (w == amin) {
                                break;
                            };
                            w -= 1;
                        }
                    };
                }
                ((*sc).look_starts).truncate(starts_base);
                return if is_pos {
                    ExecOutcome::NoMatch
                } else {
                    ExecOutcome::Matched
                };
            };
            let mut w: usize = avail;
            {
                loop {
                    let mut start_off: usize = ((*sc).look_starts)[(starts_base + w)];
                    let mut mark: usize = ((*sc).trail).len();
                    let mut res: ExecOutcome = pcre_run_sub_scratch(
                        &(*m),
                        hay,
                        sub.entry,
                        start_off,
                        start_off,
                        Some(pos),
                        &mut (*sc),
                        (depth + 1),
                    );
                    match res {
                        ExecOutcome::BudgetExceeded => {
                            ((*sc).look_starts).truncate(starts_base);
                            return ExecOutcome::BudgetExceeded;
                        }
                        ExecOutcome::Matched => {
                            ((*sc).look_starts).truncate(starts_base);
                            if is_pos {
                                return ExecOutcome::Matched;
                            } else {
                                pcre_unwind(
                                    &mut ((*sc).trail),
                                    mark,
                                    &mut ((*sc).caps),
                                    &mut ((*sc).open_caps),
                                    &mut ((*sc).loops),
                                );
                                return ExecOutcome::NoMatch;
                            };
                        }
                        ExecOutcome::NoMatch => {
                            pcre_unwind(
                                &mut ((*sc).trail),
                                mark,
                                &mut ((*sc).caps),
                                &mut ((*sc).open_caps),
                                &mut ((*sc).loops),
                            );
                        }
                    };
                    if (w == sub.min_width) {
                        break;
                    };
                    w -= 1;
                }
            };
            ((*sc).look_starts).truncate(starts_base);
            if is_pos {
                ExecOutcome::NoMatch
            } else {
                ExecOutcome::Matched
            }
        }
    }
}

// pkg/regex/pcre/vm.blood:304
pub fn pcre_run_sub_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut entry_pc: u32,
    mut start_pos: usize,
    mut match_start: usize,
    mut target_pos: Option<usize>,
    mut sc: &mut PcreScratch,
    mut depth: usize,
) -> ExecOutcome {
    if (depth == 0) && (*m).has_reset_start {
        ((*sc).caps)[0] = Some(match_start);
    };
    let mut ops: &[PcreOp] = ((*m).ops).as_slice();
    let mut sets: &[PcreSet] = ((*m).sets).as_slice();
    let mut lits: &[u8] = ((*m).lit_pool).as_slice();
    let mut choice_base: usize = ((*sc).choices).len();
    let mut pc: u32 = entry_pc;
    let mut pos: usize = start_pos;
    {
        loop {
            (*sc).insns += 1;
            if ((*sc).insns >= PCRE_INSN_BUDGET) {
                ((*sc).choices).truncate(choice_base);
                return ExecOutcome::BudgetExceeded;
            };
            let mut ok: bool = true;
            match (ops)[(pc as usize)] {
                PcreOp::Byte { b: b } => {
                    if (pos < hay.len()) && ((hay)[pos] == b) {
                        pos += 1;
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::Bytes { off: off, len: len } => {
                    let mut o: usize = (off as usize);
                    let mut l: usize = (len as usize);
                    if pcre_exact_holds(hay, pos, &(&(lits)[o..(o + l)])) {
                        pos += l;
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::Char { ch: ch } => {
                    let (sc_val, w): (usize, usize) = pcre_decode_utf8(hay, pos);
                    if (w > 0) && (sc_val == (ch as usize)) {
                        pos += w;
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::Set { id: id } => {
                    let mut w: usize = pcre_set_unit(&((sets)[(id as usize)]), hay, pos);
                    if (w > 0) {
                        pos += w;
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::RepSet {
                    set_id: set_id,
                    min: min,
                    max: max,
                    possessive: possessive,
                } => {
                    let mut set: PcreSet = (sets)[(set_id as usize)].clone();
                    let mut min_u: usize = (min as usize);
                    let mut max_u: usize = if (max == u32::MAX) {
                        usize::MAX
                    } else {
                        (max as usize)
                    };
                    let mut in_bt: bool = pcre_in_bt(&(*sc), choice_base, depth);
                    let Some(cap_u) = (pcre_rep_cap(&(*sc), max_u, in_bt)) else {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    let mut byte_unit: bool = pcre_set_byte_units(&(set));
                    let mut matched: usize = 0;
                    let mut min_pos: usize = pos;
                    let mut prev_pos: usize = pos;
                    while (matched < cap_u) && (pos < hay.len()) {
                        let mut w: usize = pcre_set_unit(&(set), hay, pos);
                        if (w == 0) {
                            break;
                        };
                        prev_pos = pos;
                        pos += w;
                        matched += 1;
                        if (matched == min_u) {
                            min_pos = pos;
                        };
                    }
                    if !(pcre_charge_units(
                        &mut (*sc),
                        matched,
                        in_bt,
                        ((matched >= cap_u) && (cap_u < max_u)),
                    )) {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    if (matched < min_u) {
                        ok = false;
                    } else {
                        if !(possessive) && (matched > min_u) {
                            ((*sc).choices).push(PcreChoice {
                                pc: (pc + 1u32),
                                trail_len: (((*sc).trail).len() as u32),
                                back_step: if byte_unit { 1u32 } else { 0u32 },
                                pos: prev_pos,
                                back_min: Some(min_pos),
                            });
                        };
                        pc += 1u32;
                    };
                }
                PcreOp::RepSetLazy {
                    set_id: set_id,
                    min: min,
                    max: max,
                } => {
                    let mut set: PcreSet = (sets)[(set_id as usize)].clone();
                    let mut min_u: usize = (min as usize);
                    let mut in_bt: bool = pcre_in_bt(&(*sc), choice_base, depth);
                    let Some(cap_u) = (pcre_rep_cap(&(*sc), min_u, in_bt)) else {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    let mut matched: usize = 0;
                    while (matched < cap_u) && (pos < hay.len()) {
                        let mut w: usize = pcre_set_unit(&(set), hay, pos);
                        if (w == 0) {
                            break;
                        };
                        pos += w;
                        matched += 1;
                    }
                    if !(pcre_charge_units(
                        &mut (*sc),
                        matched,
                        in_bt,
                        ((matched >= cap_u) && (cap_u < min_u)),
                    )) {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    if (matched < min_u) {
                        ok = false;
                    } else {
                        let mut can_grow: bool = ((max == u32::MAX) || (max > min));
                        if can_grow && (pos < hay.len()) {
                            let mut next_w: usize = pcre_set_unit(&(set), hay, pos);
                            if (next_w > 0) {
                                let mut next_rem: Option<usize> = if (max == u32::MAX) {
                                    None
                                } else {
                                    Some((((max - min) - 1) as usize))
                                };
                                ((*sc).choices).push(PcreChoice {
                                    pc: (pc + 1u32),
                                    trail_len: (((*sc).trail).len() as u32),
                                    back_step: (set_id | PCRE_BACK_LAZY),
                                    pos: (pos + next_w),
                                    back_min: next_rem,
                                });
                            };
                        };
                        pc += 1u32;
                    };
                }
                PcreOp::RepBytes {
                    off: off,
                    len: len,
                    min: min,
                    max: max,
                    possessive: possessive,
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
                    let mut in_bt: bool = pcre_in_bt(&(*sc), choice_base, depth);
                    let Some(cap_u) = (pcre_rep_cap(&(*sc), max_u, in_bt)) else {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    let mut base_pos: usize = pos;
                    let mut matched: usize = 0;
                    while (matched < cap_u) && pcre_exact_holds(hay, pos, pat_sl) {
                        pos += l;
                        matched += 1;
                    }
                    if !(pcre_charge_units(
                        &mut (*sc),
                        matched,
                        in_bt,
                        ((matched >= cap_u) && (cap_u < max_u)),
                    )) {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    if (matched < min_u) {
                        ok = false;
                    } else {
                        if !(possessive) && (matched > min_u) {
                            ((*sc).choices).push(PcreChoice {
                                pc: (pc + 1u32),
                                trail_len: (((*sc).trail).len() as u32),
                                back_step: (l as u32),
                                pos: (pos - l),
                                back_min: Some((base_pos + (min_u * l))),
                            });
                        };
                        pc += 1u32;
                    };
                }
                PcreOp::Anchor { kind: kind } => {
                    if pcre_check_anchor(kind, hay, pos, (*sc).search_start) {
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::Grapheme { unicode: unicode } => {
                    let mut in_bt: bool = pcre_in_bt(&(*sc), choice_base, depth);
                    match pcre_grapheme_end(hay, pos, unicode, in_bt, &mut (*sc)) {
                        ScanStep::Hit { end: end } => {
                            pos = end;
                            pc += 1u32;
                        }
                        ScanStep::Miss => {
                            ok = false;
                        }
                        ScanStep::OverBudget => {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        }
                    };
                }
                PcreOp::WordBound {
                    set_id: set_id,
                    negate: negate,
                } => {
                    if pcre_check_word_bound(&((sets)[(set_id as usize)]), negate, hay, pos) {
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::Jump { to: to } => {
                    pc = to;
                }
                PcreOp::Split {
                    first: first,
                    second: second,
                } => {
                    if ((*sc).steps >= PCRE_STEP_BUDGET) {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    (*sc).steps += 1;
                    ((*sc).choices).push(PcreChoice {
                        pc: second,
                        trail_len: (((*sc).trail).len() as u32),
                        back_step: 0u32,
                        pos: pos,
                        back_min: None,
                    });
                    pc = first;
                }
                PcreOp::Save { slot: slot } => {
                    let mut s: usize = (slot as usize);
                    if ((((*sc).choices).len() > 0) || (depth > 0)) {
                        if !({
                            let a_1 = PcreTrail {
                                kind: PcreTrailKind::Cap,
                                slot: slot,
                                prev: ((*sc).caps)[s],
                            };
                            pcre_trail_push(&mut (*sc), a_1)
                        }) {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        };
                    };
                    ((*sc).caps)[s] = Some(pos);
                    pc += 1u32;
                }
                PcreOp::CapOpen { group: group } => {
                    let mut g: usize = (group as usize);
                    if ((((*sc).choices).len() > 0) || (depth > 0)) {
                        if !({
                            let a_1 = PcreTrail {
                                kind: PcreTrailKind::OpenCap,
                                slot: group,
                                prev: ((*sc).open_caps)[g],
                            };
                            pcre_trail_push(&mut (*sc), a_1)
                        }) {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        };
                    };
                    ((*sc).open_caps)[g] = Some(pos);
                    pc += 1u32;
                }
                PcreOp::CapClose { group: group } => {
                    let mut g: usize = (group as usize);
                    let mut base: usize = (g * 2);
                    if ((((*sc).choices).len() > 0) || (depth > 0)) {
                        let mut lo_ok: bool = {
                            let a_1 = PcreTrail {
                                kind: PcreTrailKind::Cap,
                                slot: (base as u16),
                                prev: ((*sc).caps)[base],
                            };
                            pcre_trail_push(&mut (*sc), a_1)
                        };
                        let mut hi_ok: bool = {
                            let a_1 = PcreTrail {
                                kind: PcreTrailKind::Cap,
                                slot: ((base + 1) as u16),
                                prev: ((*sc).caps)[(base + 1)],
                            };
                            pcre_trail_push(&mut (*sc), a_1)
                        };
                        if (!(lo_ok) || !(hi_ok)) {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        };
                    };
                    ((*sc).caps)[base] = ((*sc).open_caps)[g];
                    ((*sc).caps)[(base + 1)] = Some(pos);
                    pc += 1u32;
                }
                PcreOp::LoopEnter { slot: slot } => {
                    let mut s: usize = (slot as usize);
                    if ((((*sc).choices).len() > 0) || (depth > 0)) {
                        if !({
                            let a_1 = PcreTrail {
                                kind: PcreTrailKind::Loop,
                                slot: slot,
                                prev: ((*sc).loops)[s],
                            };
                            pcre_trail_push(&mut (*sc), a_1)
                        }) {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        };
                    };
                    ((*sc).loops)[s] = Some(pos);
                    pc += 1u32;
                }
                PcreOp::LoopCheck {
                    slot: slot,
                    exit: exit,
                } => {
                    if (((*sc).loops)[(slot as usize)] == Some(pos)) {
                        pc = exit;
                    } else {
                        pc += 1u32;
                    };
                }
                PcreOp::AtomSave { slot: slot } => {
                    ((*sc).atoms)[(slot as usize)] = (((*sc).choices).len() as u32);
                    pc += 1u32;
                }
                PcreOp::AtomCut { slot: slot } => {
                    let mut cut: usize = (((*sc).atoms)[(slot as usize)] as usize);
                    if (((*sc).choices).len() > cut) {
                        ((*sc).choices).truncate(cut);
                    };
                    pc += 1u32;
                }
                PcreOp::Backref {
                    group: group,
                    icase: icase,
                    unicode: unicode,
                } => {
                    let mut base: usize = ((group as usize) * 2);
                    let mut in_bt: bool = pcre_in_bt(&(*sc), choice_base, depth);
                    match pcre_match_backref(
                        &(*m),
                        hay,
                        pos,
                        ((*sc).caps)[base],
                        ((*sc).caps)[(base + 1)],
                        icase,
                        unicode,
                        in_bt,
                        &mut (*sc),
                    ) {
                        ScanStep::Hit { end: end } => {
                            pos = end;
                            pc += 1u32;
                        }
                        ScanStep::Miss => {
                            ok = false;
                        }
                        ScanStep::OverBudget => {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        }
                    };
                }
                PcreOp::Look { sub_idx: sub_idx } => {
                    if ((*sc).steps >= PCRE_STEP_BUDGET) {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::BudgetExceeded;
                    };
                    (*sc).steps += 1;
                    let mut sub: PcreSub = ((*m).subs)[(sub_idx as usize)];
                    match pcre_eval_look_scratch(&(*m), hay, sub, pos, &mut (*sc), depth) {
                        ExecOutcome::Matched => {
                            pc += 1u32;
                        }
                        ExecOutcome::NoMatch => {
                            ok = false;
                        }
                        ExecOutcome::BudgetExceeded => {
                            ((*sc).choices).truncate(choice_base);
                            return ExecOutcome::BudgetExceeded;
                        }
                    };
                }
                PcreOp::LookAheadLit {
                    off: off,
                    len: len,
                    positive: positive,
                } => {
                    let mut o: usize = (off as usize);
                    let mut l: usize = (len as usize);
                    if (pcre_exact_holds(hay, pos, &(&(lits)[o..(o + l)])) == positive) {
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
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
                    if (hit == positive) {
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::LookAheadSet {
                    set_id: set_id,
                    positive: positive,
                } => {
                    let mut hit: bool = (pcre_set_unit(&((sets)[(set_id as usize)]), hay, pos) > 0);
                    if (hit == positive) {
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::LookBehindSet {
                    set_id: set_id,
                    positive: positive,
                } => {
                    let mut hit: bool =
                        (pcre_set_prev_unit(&((sets)[(set_id as usize)]), hay, pos) > 0);
                    if (hit == positive) {
                        pc += 1u32;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::MatchAtTarget => {
                    if (target_pos == Some(pos)) {
                        ((*sc).choices).truncate(choice_base);
                        return ExecOutcome::Matched;
                    } else {
                        ok = false;
                    };
                }
                PcreOp::Match => {
                    if (depth == 0) {
                        if !((*m).has_reset_start) {
                            ((*sc).caps)[0] = Some(match_start);
                        };
                        ((*sc).caps)[1] = Some(pos);
                    };
                    ((*sc).choices).truncate(choice_base);
                    return ExecOutcome::Matched;
                }
            };
            if !(ok) {
                if (((*sc).choices).len() == choice_base) {
                    return ExecOutcome::NoMatch;
                };
                if ((*sc).steps >= PCRE_STEP_BUDGET) {
                    ((*sc).choices).truncate(choice_base);
                    return ExecOutcome::BudgetExceeded;
                };
                (*sc).steps += 1;
                let mut c: PcreChoice = match (|| -> Result<_, NotFound> {
                    Ok({ (((*sc).choices).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => return ExecOutcome::NoMatch,
                };
                pcre_unwind(
                    &mut ((*sc).trail),
                    (c.trail_len as usize),
                    &mut ((*sc).caps),
                    &mut ((*sc).open_caps),
                    &mut ((*sc).loops),
                );
                if ((c.back_step & PCRE_BACK_LAZY) != 0u32) {
                    let mut has_more: bool = match c.back_min {
                        None => true,
                        Some(rem) => (rem > 0),
                    };
                    if has_more && (c.pos < hay.len()) {
                        let mut lset: PcreSet =
                            (sets)[((c.back_step & PCRE_BACK_ID) as usize)].clone();
                        let mut nw: usize = pcre_set_unit(&(lset), hay, c.pos);
                        if (nw > 0) {
                            let mut next_rem: Option<usize> = match c.back_min {
                                None => None,
                                Some(rem) => Some((rem - 1)),
                            };
                            ((*sc).choices).push(PcreChoice {
                                pc: c.pc,
                                trail_len: c.trail_len,
                                back_step: c.back_step,
                                pos: (c.pos + nw),
                                back_min: next_rem,
                            });
                        };
                    };
                } else if let Some(bmin) = (c.back_min) {
                    if (c.pos > bmin) {
                        if (c.back_step > 0u32) {
                            let mut sb: usize = (c.back_step as usize);
                            if (c.pos >= (bmin + sb)) {
                                ((*sc).choices).push(PcreChoice {
                                    pc: c.pc,
                                    trail_len: c.trail_len,
                                    back_step: c.back_step,
                                    pos: (c.pos - sb),
                                    back_min: Some(bmin),
                                });
                            };
                        } else if (c.pos > 0) && ((hay)[(c.pos - 1)] < 128u8) {
                            let mut prev_p: usize = (c.pos - 1);
                            if (prev_p >= bmin) {
                                ((*sc).choices).push(PcreChoice {
                                    pc: c.pc,
                                    trail_len: c.trail_len,
                                    back_step: 0u32,
                                    pos: prev_p,
                                    back_min: Some(bmin),
                                });
                            };
                        } else if let Some(prev_p) = (pcre_prev_scalar(hay, c.pos)) {
                            if (prev_p >= bmin) {
                                ((*sc).choices).push(PcreChoice {
                                    pc: c.pc,
                                    trail_len: c.trail_len,
                                    back_step: 0u32,
                                    pos: prev_p,
                                    back_min: Some(bmin),
                                });
                            };
                        };
                    };
                };
                pc = c.pc;
                pos = c.pos;
            };
        }
    }
}
