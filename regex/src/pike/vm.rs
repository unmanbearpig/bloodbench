// Ported from pkg/regex/pike/vm.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pike/vm.blood:8
#[inline]
pub fn pike_step(mut alpha: &Alphabet, mut d: &[u8], mut at: usize) -> WideStep {
    let mut b: u8 = (d)[at];
    if (b < 128u8) {
        return WideStep {
            width: 1,
            cls: (((*alpha).ascii)[(b as usize)] as usize),
        };
    };
    let mut width: usize = match_utf8(d, at);
    if (width < 2) {
        if !((*alpha).raw_ill) {
            return WideStep {
                width: 0,
                cls: PIKE_CLS_NONE,
            };
        };
        if (((*alpha).pages).len() == 0) {
            return WideStep {
                width: 1,
                cls: (((*alpha).cells)[0] as usize),
            };
        };
        let mut sc: usize = (0xdc00 + (b as usize));
        return WideStep {
            width: 1,
            cls: (((*alpha).cells)[(((((*alpha).pages)[(sc >> 8)] as usize) << 8) | (sc & 255))]
                as usize),
        };
    };
    if (((*alpha).pages).len() == 0) {
        return WideStep {
            width: width,
            cls: (((*alpha).cells)[0] as usize),
        };
    };
    let mut c1: usize = (((d)[(at + 1)] & 63u8) as usize);
    let mut sc: usize = if (width == 2) {
        ((((b & 31u8) as usize) << 6) | c1)
    } else if (width == 3) {
        (((((b & 15u8) as usize) << 12) | (c1 << 6)) | (((d)[(at + 2)] & 63u8) as usize))
    } else {
        ((((((b & 7u8) as usize) << 18) | (c1 << 12)) | ((((d)[(at + 2)] & 63u8) as usize) << 6))
            | (((d)[(at + 3)] & 63u8) as usize))
    };
    WideStep {
        width: width,
        cls: (((*alpha).cells)[(((((*alpha).pages)[(sc >> 8)] as usize) << 8) | (sc & 255))]
            as usize),
    }
}

// pkg/regex/pike/vm.blood:29
pub fn pike_prev_cls(mut alpha: &Alphabet, mut d: &[u8], mut pos: usize) -> usize {
    if (pos == 0) {
        return PIKE_CLS_NONE;
    };
    let mut p: usize = (pos - 1);
    let mut back: usize = 0;
    while (p > 0) && (back < 3) && (((d)[p] & 192u8) == 128u8) {
        p = (p - 1);
        back = (back + 1);
    }
    let mut ws: WideStep = pike_step(&(*alpha), d, p);
    if (ws.width == (pos - p)) {
        ws.cls
    } else {
        PIKE_CLS_NONE
    }
}

// pkg/regex/pike/vm.blood:41
pub fn pike_prev_dl(mut alpha: &Alphabet, mut d: &[u8], mut pos: usize) -> usize {
    if (pos == 0) {
        return PIKE_CLS_NONE;
    };
    let mut p: usize = (pos - 1);
    let mut back: usize = 0;
    while (p > 0) && (back < 3) && (((d)[p] & 192u8) == 128u8) {
        p = (p - 1);
        back = (back + 1);
    }
    let mut b: u8 = (d)[p];
    if (b < 128u8) {
        return (((*alpha).ascii)[(b as usize)] as usize);
    };
    let mut ws: WideStep = pike_step(&(*alpha), d, p);
    if ((ws.width == 0) || ((p + ws.width) > pos)) {
        PIKE_CLS_NONE
    } else {
        ws.cls
    }
}

// pkg/regex/pike/vm.blood:53
pub fn pike_ensure_work(mut prog: &PikeProg, mut w: &mut PikeWork, mut nslots: usize) -> () {
    let mut nops: usize = ((*prog).ops).len();
    if (((*w).seen).len() < nops) {
        ((*w).seen).reserve((nops - ((*w).seen).len()));
    };
    while (((*w).seen).len() < nops) {
        ((*w).seen).push(0u32);
    }
    if (((*w).nxt_seen).len() < nops) {
        ((*w).nxt_seen).reserve((nops - ((*w).nxt_seen).len()));
    };
    while (((*w).nxt_seen).len() < nops) {
        ((*w).nxt_seen).push(0u32);
    }
    if (((*w).scratch).len() < nslots) {
        ((*w).scratch).reserve((nslots - ((*w).scratch).len()));
    };
    while (((*w).scratch).len() < nslots) {
        ((*w).scratch).push(PIKE_UNSET);
    }
    if (((*w).best_slots).len() < nslots) {
        ((*w).best_slots).reserve((nslots - ((*w).best_slots).len()));
    };
    while (((*w).best_slots).len() < nslots) {
        ((*w).best_slots).push(PIKE_UNSET);
    }
}

// pkg/regex/pike/vm.blood:66
#[inline]
pub fn pike_bump_gen(mut seen: &mut Vec<u32>, mut _gen: &mut u32) -> u32 {
    if ((*_gen) >= 0xffff_fffeu32) {
        for i in 0..(*seen).len() {
            (*seen)[i] = 0u32;
        }
        (*_gen) = 1u32;
    } else {
        (*_gen) = ((*_gen) + 1u32);
    };
    (*_gen)
}

// pkg/regex/pike/vm.blood:80
#[inline]
pub fn pike_seed(mut w: &mut PikeWork, mut entry: u32, mut at: usize, mut nslots: usize) -> bool {
    if (((*w).seen)[(entry as usize)] == (*w)._gen) {
        return false;
    };
    if (nslots > 0) {
        ((*w).scratch)[0] = at;
        for s in 1..nslots {
            ((*w).scratch)[s] = PIKE_UNSET;
        }
    };
    true
}

// pkg/regex/pike/vm.blood:92
#[inline]
pub fn pike_accept(mut w: &mut PikeWork, mut at: usize, mut nslots: usize) -> () {
    if (nslots == 0) {
        return ();
    };
    ((*w).best_slots)[0] = ((*w).scratch)[0];
    ((*w).best_slots)[1] = at;
    for s in 2..nslots {
        ((*w).best_slots)[s] = ((*w).scratch)[s];
    }
}

// pkg/regex/pike/vm.blood:100
#[inline]
pub fn pike_accept_longest(
    mut w: &mut PikeWork,
    mut lo: usize,
    mut at: usize,
    mut nslots: usize,
) -> () {
    if (nslots == 0) {
        return ();
    };
    ((*w).best_slots)[0] = lo;
    if (nslots >= 2) {
        ((*w).best_slots)[1] = at;
    };
}

// pkg/regex/pike/vm.blood:109
pub fn pike_add_thread(
    mut prog: &PikeProg,
    mut w: &mut PikeWork,
    mut ops: &[PikeOp],
    mut d: &[u8],
    mut start_pc: u32,
    mut at: usize,
    mut prev_cls: usize,
    mut prev_dl: usize,
    mut next_cls: usize,
    mut nslots: usize,
    mut full: bool,
) -> bool {
    ((*w).stack_pc).truncate(0);
    ((*w).undo_slot).truncate(0);
    ((*w).undo_val).truncate(0);
    ((*w).stack_pc).push(start_pc);
    let mut longest: bool = (((*prog).longest && !(full)) && (nslots == 2));
    let mut found: bool = false;
    let mut _gen: u32 = (*w)._gen;
    while (((*w).stack_pc).len() > 0) {
        let mut pc: u32 = ((*w).stack_pc).pop().expect("nonempty buffer");
        if (pc == PIKE_UNDO_TAG) {
            let mut sl: usize = (((*w).undo_slot).pop().expect("nonempty buffer") as usize);
            let mut old: usize = ((*w).undo_val).pop().expect("nonempty buffer");
            ((*w).scratch)[sl] = old;
            continue;
        };
        let mut pcu: usize = (pc as usize);
        if (((*w).seen)[pcu] == _gen) {
            if let PikeOp::Loop { exit: exit, .. } = ((ops)[pcu]) {
                ((*w).stack_pc).push(exit);
            };
            continue;
        };
        ((*w).seen)[pcu] = _gen;
        match (ops)[pcu] {
            PikeOp::Match => {
                if (!(full) || (at == d.len())) {
                    if !(longest) {
                        pike_accept(&mut (*w), at, nslots);
                        return true;
                    };
                    found = true;
                };
            }
            PikeOp::Sym { mask: mask, .. } => {
                if (next_cls < 64usize) && (((mask >> next_cls) & 1usize) != 0) {
                    ((*w).cur_pc).push(pc);
                    for s in 0..nslots {
                        ((*w).cur_slots).push(((*w).scratch)[s]);
                    }
                };
            }
            PikeOp::Fork {
                first: first,
                second: second,
            } => {
                ((*w).stack_pc).push(second);
                ((*w).stack_pc).push(first);
            }
            PikeOp::Loop {
                first: first,
                second: second,
                ..
            } => {
                ((*w).stack_pc).push(second);
                ((*w).stack_pc).push(first);
            }
            PikeOp::Save { slot: slot, to: to } => {
                let mut sl: usize = (slot as usize);
                if (sl < nslots) {
                    ((*w).undo_slot).push(slot);
                    ((*w).undo_val).push(((*w).scratch)[sl]);
                    ((*w).stack_pc).push(PIKE_UNDO_TAG);
                    ((*w).scratch)[sl] = at;
                };
                ((*w).stack_pc).push(to);
            }
            PikeOp::Assert { kind: kind, to: to } => {
                if pike_assertion(kind, d, at) {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::Ahead {
                mask: mask,
                inv: inv,
                to: to,
            } => {
                let mut ok: bool = if (next_cls <= (*prog).eof_cls) {
                    (((mask >> next_cls) & 1usize) != 0)
                } else {
                    inv
                };
                if ok {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::WordBound {
                mask: mask,
                kind: kind,
                unicode: unicode,
                to: to,
            } => {
                let mut pc: usize = if unicode { prev_dl } else { prev_cls };
                let mut pw: bool = ((pc < (*prog).eof_cls) && (((mask >> pc) & 1usize) != 0));
                let mut nw: bool =
                    ((next_cls < (*prog).eof_cls) && (((mask >> next_cls) & 1usize) != 0));
                let mut ok: bool = match kind {
                    WordBoundKind::Boundary => (pw != nw),
                    WordBoundKind::NotBoundary => {
                        if unicode {
                            let mut prev_ok: bool = ((at == 0) || (prev_dl < (*prog).eof_cls));
                            let mut next_ok: bool =
                                ((at == d.len()) || (next_cls < (*prog).eof_cls));
                            ((prev_ok && next_ok) && (pw == nw))
                        } else {
                            (pw == nw)
                        }
                    }
                    WordBoundKind::Start => (!(pw) && nw),
                    WordBoundKind::End => (pw && !(nw)),
                    WordBoundKind::StartHalf => !(pw),
                    WordBoundKind::EndHalf => !(nw),
                };
                if ok {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::PrevNotWord {
                mask: mask,
                inv: inv,
                to: to,
            } => {
                let mut ok: bool = (((at == 0) || (inv && (prev_cls == PIKE_CLS_NONE)))
                    || ((prev_cls < (*prog).eof_cls) && (((mask >> prev_cls) & 1usize) == 0)));
                if ok {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::NextNotWord {
                mask: mask,
                inv: inv,
                to: to,
            } => {
                let mut ok: bool = ((inv && (next_cls == PIKE_CLS_NONE))
                    || ((next_cls <= (*prog).eof_cls) && (((mask >> next_cls) & 1usize) == 0)));
                if ok {
                    ((*w).stack_pc).push(to);
                };
            }
            _ => (),
        };
    }
    found
}

// pkg/regex/pike/vm.blood:220
#[inline]
pub fn pike_is_ascii_word(mut b: u8) -> bool {
    is_ascii_word_byte(b)
}

// pkg/regex/pike/vm.blood:224
#[inline]
pub fn pike_raw_decode_utf8(mut d: &[u8], mut at: usize) -> (u32, usize) {
    if (at >= d.len()) {
        return (0u32, 0);
    };
    let mut b: u8 = (d)[at];
    if (b < 128u8) {
        return ((b as u32), 1);
    };
    let mut w: usize = match_utf8(d, at);
    if (w < 2) {
        return (0u32, 0);
    };
    let mut c1: u32 = (((d)[(at + 1)] & 63u8) as u32);
    let mut sc: u32 = if (w == 2) {
        ((((b & 31u8) as u32) << 6) | c1)
    } else if (w == 3) {
        (((((b & 15u8) as u32) << 12) | (c1 << 6)) | (((d)[(at + 2)] & 63u8) as u32))
    } else {
        ((((((b & 7u8) as u32) << 18) | (c1 << 12)) | ((((d)[(at + 2)] & 63u8) as u32) << 6))
            | (((d)[(at + 3)] & 63u8) as u32))
    };
    (sc, w)
}

// pkg/regex/pike/vm.blood:248
pub fn pike_raw_prev_word(
    mut d: &[u8],
    mut at: usize,
    mut unicode: bool,
    mut decode_last: bool,
) -> (bool, bool) {
    if (at == 0) {
        return (true, false);
    };
    let mut lb: u8 = (d)[(at - 1)];
    if (!(unicode) || (lb < 128u8)) {
        return (true, pike_is_ascii_word(lb));
    };
    let mut p: usize = (at - 1);
    let mut back: usize = 0;
    while (p > 0) && (back < 3) && (((d)[p] & 192u8) == 128u8) {
        p = (p - 1);
        back = (back + 1);
    }
    let (sc, w): (u32, usize) = pike_raw_decode_utf8(d, p);
    if (w > 0)
        && (if decode_last {
            ((p + w) <= at)
        } else {
            ((p + w) == at)
        })
    {
        (true, is_word_scalar(sc))
    } else {
        (false, false)
    }
}

// pkg/regex/pike/vm.blood:269
pub fn pike_raw_next_word(mut d: &[u8], mut at: usize, mut unicode: bool) -> (bool, bool) {
    if (at >= d.len()) {
        return (true, false);
    };
    let mut rb: u8 = (d)[at];
    if (!(unicode) || (rb < 128u8)) {
        return (true, pike_is_ascii_word(rb));
    };
    let (sc, w): (u32, usize) = pike_raw_decode_utf8(d, at);
    if (w > 0) {
        (true, is_word_scalar(sc))
    } else {
        (false, false)
    }
}

// pkg/regex/pike/vm.blood:283
pub fn pike_raw_set_matches_at(
    mut s: &Set,
    mut d: &[u8],
    mut at: usize,
    mut raw_ill: bool,
) -> bool {
    if (at >= d.len()) {
        return false;
    };
    let mut b: u8 = (d)[at];
    if (b < 128u8) {
        return pat_holds(&(*s), (b as usize));
    };
    if pat_holds(&(*s), (PAT_RAW_BASE + ((b as usize) - 128))) {
        return true;
    };
    let (sc, w): (u32, usize) = pike_raw_decode_utf8(d, at);
    if (w > 0) {
        return pat_holds(&(*s), (sc as usize));
    };
    ((raw_ill && (align_utf8_ceil(d, at) == at)) && pat_holds(&(*s), (0xdc00 + (b as usize))))
}

// pkg/regex/pike/vm.blood:294
pub fn pike_add_thread_raw(
    mut prog: &PikeProg,
    mut w: &mut PikeWork,
    mut ops: &[PikeOp],
    mut d: &[u8],
    mut start_pc: u32,
    mut at: usize,
    mut nslots: usize,
    mut full: bool,
) -> bool {
    ((*w).stack_pc).truncate(0);
    ((*w).undo_slot).truncate(0);
    ((*w).undo_val).truncate(0);
    ((*w).stack_pc).push(start_pc);
    let mut longest: bool = (((*prog).longest && !(full)) && (nslots == 2));
    let mut found: bool = false;
    let mut _gen: u32 = (*w)._gen;
    while (((*w).stack_pc).len() > 0) {
        let mut pc: u32 = ((*w).stack_pc).pop().expect("nonempty buffer");
        if (pc == PIKE_UNDO_TAG) {
            let mut sl: usize = (((*w).undo_slot).pop().expect("nonempty buffer") as usize);
            let mut old: usize = ((*w).undo_val).pop().expect("nonempty buffer");
            ((*w).scratch)[sl] = old;
            continue;
        };
        let mut pcu: usize = (pc as usize);
        if (((*w).seen)[pcu] == _gen) {
            if let PikeOp::Loop { exit: exit, .. } = ((ops)[pcu]) {
                ((*w).stack_pc).push(exit);
            };
            continue;
        };
        ((*w).seen)[pcu] = _gen;
        match (ops)[pcu] {
            PikeOp::Match => {
                if (!(full) || (at == d.len())) {
                    if !(longest) {
                        pike_accept(&mut (*w), at, nslots);
                        return true;
                    };
                    found = true;
                };
            }
            PikeOp::ByteSym { set_id: set_id, .. } => {
                if (at < d.len())
                    && byte_mask256_holds(((*prog).byte_sets)[(set_id as usize)], (d)[at])
                {
                    ((*w).cur_pc).push(pc);
                    for s in 0..nslots {
                        ((*w).cur_slots).push(((*w).scratch)[s]);
                    }
                };
            }
            PikeOp::IllByteSym { set_id: set_id, .. } => {
                if (at < d.len())
                    && byte_mask256_holds(((*prog).byte_sets)[(set_id as usize)], (d)[at])
                    && (match_utf8(d, at) == 0)
                    && (align_utf8_ceil(d, at) == at)
                {
                    ((*w).cur_pc).push(pc);
                    for s in 0..nslots {
                        ((*w).cur_slots).push(((*w).scratch)[s]);
                    }
                };
            }
            PikeOp::Fork {
                first: first,
                second: second,
            } => {
                ((*w).stack_pc).push(second);
                ((*w).stack_pc).push(first);
            }
            PikeOp::Loop {
                first: first,
                second: second,
                ..
            } => {
                ((*w).stack_pc).push(second);
                ((*w).stack_pc).push(first);
            }
            PikeOp::Save { slot: slot, to: to } => {
                let mut sl: usize = (slot as usize);
                if (sl < nslots) {
                    ((*w).undo_slot).push(slot);
                    ((*w).undo_val).push(((*w).scratch)[sl]);
                    ((*w).stack_pc).push(PIKE_UNDO_TAG);
                    ((*w).scratch)[sl] = at;
                };
                ((*w).stack_pc).push(to);
            }
            PikeOp::Assert { kind: kind, to: to } => {
                if pike_assertion(kind, d, at) {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::RawNot {
                set_id: set_id,
                reject_ill: reject_ill,
                to: to,
            } => {
                let mut bad_utf8: bool = (((reject_ill && (at < d.len())) && ((d)[at] >= 128u8))
                    && (match_utf8(d, at) == 0));
                if !(bad_utf8)
                    && !(pike_raw_set_matches_at(
                        &(((*prog).raw_not_sets)[(set_id as usize)]),
                        d,
                        at,
                        (*prog).raw_ill,
                    ))
                {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::RawWordBound {
                unicode: unicode,
                kind: kind,
                to: to,
            } => {
                let (pv, pw): (bool, bool) = pike_raw_prev_word(d, at, unicode, unicode);
                let (nv, nw): (bool, bool) = pike_raw_next_word(d, at, unicode);
                let mut ok: bool = match kind {
                    WordBoundKind::Boundary => (pw != nw),
                    WordBoundKind::NotBoundary => {
                        if unicode {
                            ((pv && nv) && (pw == nw))
                        } else {
                            (pw == nw)
                        }
                    }
                    WordBoundKind::Start => (!(pw) && nw),
                    WordBoundKind::End => (pw && !(nw)),
                    WordBoundKind::StartHalf => !(pw),
                    WordBoundKind::EndHalf => !(nw),
                };
                if ok {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::RawPrevNotWord {
                unicode: unicode,
                to: to,
            } => {
                let (pv, pw): (bool, bool) = pike_raw_prev_word(d, at, unicode, false);
                if pv && !(pw) {
                    ((*w).stack_pc).push(to);
                };
            }
            PikeOp::RawNextNotWord {
                unicode: unicode,
                to: to,
            } => {
                let (nv, nw): (bool, bool) = pike_raw_next_word(d, at, unicode);
                if nv && !(nw) {
                    ((*w).stack_pc).push(to);
                };
            }
            _ => (),
        };
    }
    found
}

// pkg/regex/pike/vm.blood:399
pub fn pike_exec_raw(
    mut prog: &PikeProg,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
    mut nslots: usize,
    mut full: bool,
    mut start_only: bool,
    mut raw_from: bool,
) -> bool {
    if ((from > d.len()) || (((*prog).ops).len() == 0)) {
        return false;
    };
    if ((*prog).anchored || full) && (from > 0) {
        return false;
    };
    if ((d.len() - from) < (*prog).min_bytes) {
        return false;
    };
    pike_ensure_work(&(*prog), &mut (*w), nslots);
    ((*w).raw_cur_pc).truncate(0);
    ((*w).raw_cur_slots).truncate(0);
    for s in 0..nslots {
        ((*w).best_slots)[s] = PIKE_UNSET;
    }
    let mut ops: &[PikeOp] = (&((*prog).ops)[0..((*prog).ops).len()]);
    let mut bsets: &[ByteMask256] = (&((*prog).byte_sets)[0..((*prog).byte_sets).len()]);
    let mut anchored: bool = (((*prog).anchored || full) || start_only);
    let mut use_inner: bool = (!(anchored) && inner_ready((*prog).inner, d, from));
    let mut use_lead: bool =
        ((!(anchored) && !(use_inner)) && !(matches!((*prog).lead, LeadSkip::None)));
    let mut use_skip: bool = (((!(anchored) && !(use_inner)) && !(use_lead))
        && !(matches!((*prog).skip, SkipKind::None)));
    let mut min_b: usize = inner_min_before((*prog).inner);
    let mut lead_lit: &[u8] = ((*prog).lead_lit).as_bytes();
    let mut has_hit: bool = false;
    let mut next_hit: usize = 0;
    let mut matched: bool = false;
    let mut at: usize = from;
    {
        loop {
            if !(anchored) && !(matched) && (((*w).raw_cur_pc).len() == 0) && (at < d.len()) {
                let mut jump: usize = at;
                if let Some(td) = ((*prog).teddy.as_ref()) {
                    jump = Teddy_find_candidate_at(&(td), d, at);
                    if (jump >= d.len()) {
                        break;
                    };
                } else if use_inner && (!(has_hit) || ((at + min_b) > next_hit)) {
                    let mut hit: usize = inner_find_hit((*prog).inner, d, at);
                    if (hit >= d.len()) {
                        break;
                    };
                    has_hit = true;
                    next_hit = hit;
                    jump = inner_start_floor((*prog).inner, d, at, hit);
                } else if use_lead {
                    jump = lead_next((*prog).lead, lead_lit, d, at);
                    if (jump >= d.len()) {
                        break;
                    };
                } else if use_skip && !(skip_hits_byte((*prog).skip, (d)[at])) {
                    jump = skip_next((*prog).skip, d, (at + 1));
                    if (jump >= d.len()) {
                        break;
                    };
                };
                if (jump > at) {
                    at = jump;
                };
                if ((d.len() - at) < (*prog).min_bytes) {
                    break;
                };
            };
            (*w)._gen = pike_bump_gen(&mut ((*w).seen), &mut ((*w)._gen));
            ((*w).cur_pc).truncate(0);
            ((*w).cur_slots).truncate(0);
            let mut longest: bool = (((*prog).longest && !(full)) && (nslots == 2));
            let mut nraw: usize = ((*w).raw_cur_pc).len();
            for ti in 0..nraw {
                let mut base: usize = (ti * nslots);
                let mut lo: usize = if longest {
                    ((*w).raw_cur_slots)[base]
                } else {
                    0
                };
                if longest && matched && (lo > ((*w).best_slots)[0]) {
                    break;
                };
                for s in 0..nslots {
                    ((*w).scratch)[s] = ((*w).raw_cur_slots)[(base + s)];
                }
                if {
                    let a_4 = ((*w).raw_cur_pc)[ti];
                    pike_add_thread_raw(&(*prog), &mut (*w), &(ops), d, a_4, at, nslots, full)
                } {
                    if !(longest) {
                        matched = true;
                        break;
                    };
                    if ((!(matched) || (lo < ((*w).best_slots)[0]))
                        || ((lo == ((*w).best_slots)[0]) && (at > ((*w).best_slots)[1])))
                    {
                        pike_accept_longest(&mut (*w), lo, at, nslots);
                    };
                    matched = true;
                };
            }
            if !(matched)
                && (!(anchored) || (at == from))
                && (((raw_from && !((*prog).raw_ill)) || (*prog).byte_mode)
                    || (align_utf8_ceil(d, at) == at))
                && pike_seed(&mut (*w), (*prog).start, at, nslots)
            {
                if pike_add_thread_raw(
                    &(*prog),
                    &mut (*w),
                    &(ops),
                    d,
                    (*prog).start,
                    at,
                    nslots,
                    full,
                ) {
                    if longest {
                        pike_accept_longest(&mut (*w), at, at, nslots);
                    };
                    matched = true;
                };
            };
            if matched && (nslots == 0) {
                return true;
            };
            if (at >= d.len()) {
                break;
            };
            if (((*w).cur_pc).len() == 0) && (matched || anchored) {
                break;
            };
            ((*w).raw_nxt_pc).truncate(0);
            ((*w).raw_nxt_slots).truncate(0);
            (*w).nxt_gen = pike_bump_gen(&mut ((*w).nxt_seen), &mut ((*w).nxt_gen));
            let mut ngen: u32 = (*w).nxt_gen;
            let mut cur_b: u8 = (d)[at];
            let mut ncur: usize = ((*w).cur_pc).len();
            for ti in 0..ncur {
                match (ops)[(((*w).cur_pc)[ti] as usize)] {
                    PikeOp::ByteSym {
                        set_id: set_id,
                        to: to,
                    } => {
                        if byte_mask256_holds((bsets)[(set_id as usize)], cur_b)
                            && (((*w).nxt_seen)[(to as usize)] != ngen)
                        {
                            ((*w).nxt_seen)[(to as usize)] = ngen;
                            ((*w).raw_nxt_pc).push(to);
                            let mut base: usize = (ti * nslots);
                            for s in 0..nslots {
                                ((*w).raw_nxt_slots).push(((*w).cur_slots)[(base + s)]);
                            }
                        };
                    }
                    PikeOp::IllByteSym { to: to, .. } => {
                        if (((*w).nxt_seen)[(to as usize)] != ngen) {
                            ((*w).nxt_seen)[(to as usize)] = ngen;
                            ((*w).raw_nxt_pc).push(to);
                            let mut base: usize = (ti * nslots);
                            for s in 0..nslots {
                                ((*w).raw_nxt_slots).push(((*w).cur_slots)[(base + s)]);
                            }
                        };
                    }
                    _ => (),
                };
            }
            std::mem::swap(&mut w.raw_cur_pc, &mut w.raw_nxt_pc);
            std::mem::swap(&mut w.raw_cur_slots, &mut w.raw_nxt_slots);
            if (((*w).raw_cur_pc).len() == 0) && (matched || anchored) {
                break;
            };
            at = (at + 1);
        }
    };
    matched
}

// pkg/regex/pike/vm.blood:519
#[inline]
pub fn pike_ascii_guard(
    mut op: PikeOp,
    mut eof: usize,
    mut d: &[u8],
    mut at: usize,
    mut prev_cls: usize,
    mut next_cls: usize,
) -> Option<u32> {
    match op {
        PikeOp::Assert { kind: kind, to: to } => {
            if pike_assertion(kind, d, at) {
                Some(to)
            } else {
                None
            }
        }
        PikeOp::Ahead {
            mask: mask, to: to, ..
        } => {
            if (((mask >> next_cls) & 1usize) != 0usize) {
                Some(to)
            } else {
                None
            }
        }
        PikeOp::PrevNotWord {
            mask: mask, to: to, ..
        } => {
            if ((at == 0usize) || (((mask >> prev_cls) & 1usize) == 0usize)) {
                Some(to)
            } else {
                None
            }
        }
        PikeOp::NextNotWord {
            mask: mask, to: to, ..
        } => {
            if (((mask >> next_cls) & 1usize) == 0usize) {
                Some(to)
            } else {
                None
            }
        }
        PikeOp::WordBound {
            mask: mask,
            kind: kind,
            to: to,
            ..
        } => {
            let mut pw: bool = ((prev_cls < eof) && (((mask >> prev_cls) & 1usize) != 0usize));
            let mut nw: bool = ((next_cls < eof) && (((mask >> next_cls) & 1usize) != 0usize));
            let mut ok: bool = match kind {
                WordBoundKind::Boundary => (pw != nw),
                WordBoundKind::NotBoundary => (pw == nw),
                WordBoundKind::Start => (!(pw) && nw),
                WordBoundKind::End => (pw && !(nw)),
                WordBoundKind::StartHalf => !(pw),
                WordBoundKind::EndHalf => !(nw),
            };
            if ok { Some(to) } else { None }
        }
        _ => None,
    }
}

// pkg/regex/pike/vm.blood:540
pub fn pike_onepass_probe(
    mut ops: &[PikeOp],
    mut eof: usize,
    mut d: &[u8],
    mut pc: u32,
    mut at: usize,
    mut prev_cls: usize,
    mut next_cls: usize,
    mut depth: usize,
) -> u8 {
    let mut cur: u32 = pc;
    let mut dd: usize = depth;
    while (dd < 12usize) {
        let mut op: PikeOp = (ops)[(cur as usize)];
        match op {
            PikeOp::Match => return 2u8,
            PikeOp::Sym { mask: mask, .. } => {
                return if (at < d.len())
                    && (next_cls < eof)
                    && (((mask >> next_cls) & 1usize) != 0usize)
                {
                    1u8
                } else {
                    0u8
                };
            }
            PikeOp::Save { to: to, .. } => {
                cur = to;
                dd = (dd + 1usize);
            }
            PikeOp::Fork {
                first: first,
                second: second,
            }
            | PikeOp::Loop {
                first: first,
                second: second,
                ..
            } => {
                let mut r1: u8 = pike_onepass_probe(
                    &(ops),
                    eof,
                    d,
                    first,
                    at,
                    prev_cls,
                    next_cls,
                    (dd + 1usize),
                );
                if (r1 == 3u8) {
                    return 3u8;
                };
                return (r1
                    | pike_onepass_probe(
                        &(ops),
                        eof,
                        d,
                        second,
                        at,
                        prev_cls,
                        next_cls,
                        (dd + 1usize),
                    ));
            }
            PikeOp::Assert { .. }
            | PikeOp::Ahead { .. }
            | PikeOp::WordBound { .. }
            | PikeOp::PrevNotWord { .. }
            | PikeOp::NextNotWord { .. } => {
                match pike_ascii_guard(op, eof, d, at, prev_cls, next_cls) {
                    Some(nxt) => {
                        cur = nxt;
                        dd = (dd + 1usize);
                    }
                    None => return 0u8,
                };
            }
            _ => return 3u8,
        };
    }
    3u8
}

// pkg/regex/pike/vm.blood:568
pub fn pike_try_onepass_slots(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut d: &[u8],
    mut lo: usize,
    mut nslots: usize,
    mut slots: &mut [usize; 16],
) -> bool {
    if (((((*prog).raw_bytes || (*prog).longest) || matches!((*prog).run, Some(_)))
        || (((*prog).ops).len() == 0usize))
        || (lo > d.len()))
    {
        return false;
    };
    if (((*prog).anchored && (lo > 0usize)) || ((d.len() - lo) < (*prog).min_bytes)) {
        return false;
    };
    let mut eof: usize = (*prog).eof_cls;
    let mut prev_cls: usize = if (lo == 0usize) {
        PIKE_CLS_NONE
    } else if ((d)[(lo - 1usize)] < 128u8) {
        (((*alpha).ascii)[((d)[(lo - 1usize)] as usize)] as usize)
    } else {
        return false;
    };
    if (nslots > 0usize) {
        (*slots)[0] = lo;
    };
    let mut ops: &[PikeOp] = (&((*prog).ops)[0..((*prog).ops).len()]);
    let mut pc: u32 = (*prog).start;
    let mut at: usize = lo;
    let mut eps: usize = 0usize;
    let mut next_cls: usize = if (at >= d.len()) {
        eof
    } else if ((d)[at] < 128u8) {
        (((*alpha).ascii)[((d)[at] as usize)] as usize)
    } else {
        return false;
    };
    {
        loop {
            let mut op: PikeOp = (ops)[(pc as usize)];
            match op {
                PikeOp::Sym { mask: mask, to: to } => {
                    if ((next_cls >= eof) || (((mask >> next_cls) & 1usize) == 0usize)) {
                        return false;
                    };
                    prev_cls = next_cls;
                    at = (at + 1usize);
                    pc = to;
                    eps = 0usize;
                    if (at >= d.len()) {
                        next_cls = eof;
                    } else {
                        let mut nb: u8 = (d)[at];
                        if (nb >= 128u8) {
                            return false;
                        };
                        next_cls = (((*alpha).ascii)[((nb as usize) & 127usize)] as usize);
                    };
                }
                PikeOp::Save { slot: slot, to: to } => {
                    let mut su: usize = (slot as usize);
                    if (su < nslots) {
                        (*slots)[(su & 15usize)] = at;
                    };
                    pc = to;
                    eps = (eps + 1usize);
                    if (eps > 64usize) {
                        return false;
                    };
                }
                PikeOp::Match => {
                    if (nslots >= 2usize) {
                        (*slots)[1] = at;
                    };
                    return true;
                }
                PikeOp::Fork {
                    first: first,
                    second: second,
                }
                | PikeOp::Loop {
                    first: first,
                    second: second,
                    ..
                } => {
                    if let PikeOp::Loop { .. } = (op)
                        && let PikeOp::Sym { mask: lm, to: lto } = ((ops)[(first as usize)])
                        && (lto == pc)
                    {
                        let mut ex: u32 = second;
                        let mut ex_ok: bool = false;
                        let mut ex_steps: usize = 0usize;
                        while (ex_steps < 6usize) {
                            match (ops)[(ex as usize)] {
                                PikeOp::Save { to: nt, .. } => {
                                    ex = nt;
                                    ex_steps = (ex_steps + 1usize);
                                }
                                PikeOp::Match => {
                                    ex_ok = true;
                                    break;
                                }
                                PikeOp::Sym { mask: em, .. } => {
                                    ex_ok = ((em & lm) == 0usize);
                                    break;
                                }
                                _ => break,
                            };
                        }
                        if ex_ok {
                            while (next_cls < eof) && (((lm >> next_cls) & 1usize) != 0usize) {
                                prev_cls = next_cls;
                                at = (at + 1usize);
                                if (at >= d.len()) {
                                    next_cls = eof;
                                } else {
                                    let mut nb: u8 = (d)[at];
                                    if (nb >= 128u8) {
                                        return false;
                                    };
                                    next_cls =
                                        (((*alpha).ascii)[((nb as usize) & 127usize)] as usize);
                                };
                            }
                            pc = second;
                            eps = 0usize;
                            continue;
                        };
                    };
                    eps = (eps + 1usize);
                    if (eps > 64usize) {
                        return false;
                    };
                    let mut c1: u8 =
                        pike_onepass_probe(&(ops), eof, d, first, at, prev_cls, next_cls, 0usize);
                    if (c1 == 3u8) {
                        return false;
                    };
                    let mut c2: u8 =
                        pike_onepass_probe(&(ops), eof, d, second, at, prev_cls, next_cls, 0usize);
                    if (c2 == 3u8) {
                        return false;
                    };
                    if ((((c1 != 0u8) && (c2 == 0u8)) || ((c1 == 1u8) && (c2 == 2u8)))
                        || ((c1 == 2u8) && (c2 == 1u8)))
                    {
                        pc = first;
                    } else if (c1 == 0u8) && (c2 != 0u8) {
                        pc = second;
                    } else {
                        return false;
                    };
                }
                _ => match pike_ascii_guard(op, eof, d, at, prev_cls, next_cls) {
                    Some(nxt) => {
                        pc = nxt;
                        eps = (eps + 1usize);
                        if (eps > 64usize) {
                            return false;
                        };
                    }
                    None => return false,
                },
            };
        }
    }
}

// pkg/regex/pike/vm.blood:641
pub fn pike_solo_ascii(mut alpha: &Alphabet, mut want: u8, mut cls: usize) -> bool {
    for b in 0..128 {
        if (b != (want as usize)) && ((((*alpha).ascii)[b] as usize) == cls) {
            return false;
        };
    }
    true
}

// pkg/regex/pike/vm.blood:649
pub fn pike_extract_lit(
    mut ops: &[PikeOp],
    mut alpha: &Alphabet,
    mut eof: usize,
    mut wide_cls: usize,
    mut start: u32,
    mut lit: &mut [u8; 16],
) -> (u8, bool) {
    let mut llen: usize = 0usize;
    let mut cur: u32 = start;
    let mut steps: usize = 0usize;
    while (steps < 24usize) {
        steps = (steps + 1usize);
        match (ops)[(cur as usize)] {
            PikeOp::Match => return ((llen as u8), true),
            PikeOp::Save {
                slot: slot,
                to: nxt,
            } => {
                if (slot >= 2u16) {
                    cur = nxt;
                } else {
                    break;
                }
            }
            PikeOp::Sym { mask: em, to: nxt } => {
                if ((llen >= 16usize) || (((em).count_ones() as usize) != 1usize)) {
                    break;
                };
                let mut ec: usize = ((em).trailing_zeros() as usize);
                if ((ec >= eof) || (ec == wide_cls)) {
                    break;
                };
                let mut found_b: u8 = 0u8;
                let mut cnt: usize = 0usize;
                for b in 0..128 {
                    if ((((*alpha).ascii)[b] as usize) == ec) {
                        found_b = (b as u8);
                        cnt = (cnt + 1usize);
                        if (cnt > 1usize) {
                            break;
                        };
                    };
                }
                if (cnt != 1usize) {
                    break;
                };
                (*lit)[llen] = found_b;
                llen = (llen + 1usize);
                cur = nxt;
            }
            _ => break,
        };
    }
    ((llen as u8), false)
}

// pkg/regex/pike/vm.blood:680
pub fn pike_sole_line(
    mut ops: &[PikeOp],
    mut start: u32,
    mut accel_pc: u32,
    mut nl_bit: usize,
) -> bool {
    for i in 0..ops.len() {
        match (ops)[i] {
            PikeOp::Sym { mask: mask, .. } => {
                if ((mask & nl_bit) != 0usize) {
                    return false;
                }
            }
            PikeOp::ByteSym { .. }
            | PikeOp::IllByteSym { .. }
            | PikeOp::RawNot { .. }
            | PikeOp::RawWordBound { .. }
            | PikeOp::RawPrevNotWord { .. }
            | PikeOp::RawNextNotWord { .. } => return false,
            _ => (),
        };
    }
    let mut vis: [bool; 256] = [false; 256];
    let mut stk: [u32; 256] = [0u32; 256];
    let mut sp: usize = 0usize;
    if ((start as usize) < ops.len()) && (start != accel_pc) {
        (vis)[((start as usize) & 255usize)] = true;
        (stk)[0] = start;
        sp = 1usize;
    };
    while (sp > 0usize) {
        sp -= 1usize;
        let mut pc: usize = ((stk)[(sp & 255usize)] as usize);
        let mut t0: u32 = accel_pc;
        let mut t1: u32 = accel_pc;
        let mut t2: u32 = accel_pc;
        match (ops)[pc] {
            PikeOp::Match => return false,
            PikeOp::Sym { to: to, .. }
            | PikeOp::Ahead { to: to, .. }
            | PikeOp::WordBound { to: to, .. }
            | PikeOp::PrevNotWord { to: to, .. }
            | PikeOp::NextNotWord { to: to, .. }
            | PikeOp::Save { to: to, .. }
            | PikeOp::Assert { to: to, .. } => {
                t0 = to;
            }
            PikeOp::Fork {
                first: first,
                second: second,
            } => {
                t0 = first;
                t1 = second;
            }
            PikeOp::Loop {
                first: first,
                second: second,
                exit: exit,
            } => {
                t0 = first;
                t1 = second;
                t2 = exit;
            }
            _ => return false,
        };
        if (t0 != accel_pc) && ((t0 as usize) < ops.len()) && !((vis)[((t0 as usize) & 255usize)]) {
            (vis)[((t0 as usize) & 255usize)] = true;
            (stk)[(sp & 255usize)] = t0;
            sp += 1usize;
        };
        if (t1 != accel_pc) && ((t1 as usize) < ops.len()) && !((vis)[((t1 as usize) & 255usize)]) {
            (vis)[((t1 as usize) & 255usize)] = true;
            (stk)[(sp & 255usize)] = t1;
            sp += 1usize;
        };
        if (t2 != accel_pc) && ((t2 as usize) < ops.len()) && !((vis)[((t2 as usize) & 255usize)]) {
            (vis)[((t2 as usize) & 255usize)] = true;
            (stk)[(sp & 255usize)] = t2;
            sp += 1usize;
        };
    }
    true
}

// pkg/regex/pike/vm.blood:713
pub fn pike_init_accel(mut prog: &mut PikeProg, mut alpha: &Alphabet) -> () {
    if ((((*prog).raw_bytes || matches!((*prog).run, Some(_))) || ((*prog).eof_cls == 0usize))
        || ((*prog).eof_cls >= 64usize))
    {
        return ();
    };
    let mut ops: &[PikeOp] = (&((*prog).ops)[0..((*prog).ops).len()]);
    if ((ops.len() == 0usize) || (ops.len() > 256usize)) {
        return ();
    };
    let mut all_ne: usize = ((1usize << (*prog).eof_cls) - 1usize);
    let mut nl_cls: usize = (((*alpha).ascii)[10] as usize);
    let mut all_no_nl: usize = (all_ne ^ (1usize << nl_cls));
    let mut solo_nl: bool = pike_solo_ascii(&(*alpha), 10u8, nl_cls);
    let mut flat_wide: bool =
        ((((*alpha).pages).len() == 0usize) && (((*alpha).cells).len() <= 1usize));
    let mut wide_cls: usize = if (((*alpha).cells).len() == 1usize) {
        (((*alpha).cells)[0] as usize)
    } else {
        255usize
    };
    for i in 0..ops.len() {
        let mut pc0: u32 = (i as u32);
        let PikeOp::Loop {
            first: first,
            second: second,
            ..
        } = ((ops)[i])
        else {
            continue;
        };
        if let PikeOp::Sym { mask: mask, to: to } = ((ops)[(first as usize)])
            && (to == pc0)
        {
            if (mask == all_no_nl)
                && solo_nl
                && let PikeOp::Assert {
                    kind: AssertKind::EndLine { crlf: false },
                    to: t2,
                } = ((ops)[(second as usize)])
                && let PikeOp::Match = ((ops)[(t2 as usize)])
            {
                (*prog).accel_pc = pc0;
                (*prog).accel_kind = 1u8;
                return ();
            };
            if flat_wide && ((mask == all_ne) || ((mask == all_no_nl) && solo_nl)) {
                let mut lit: [u8; 16] = [0u8; 16];
                let (raw_len, _em) = pike_extract_lit(
                    &(ops),
                    &(*alpha),
                    (*prog).eof_cls,
                    wide_cls,
                    second,
                    &mut (lit),
                );
                let mut llen: u8 = raw_len;
                if (mask != all_ne) {
                    for k in 0usize..16usize {
                        if (k >= (llen as usize)) {
                            break;
                        };
                        if ((lit)[k] == 10u8) {
                            llen = (k as u8);
                            break;
                        };
                    }
                };
                if (llen >= 1u8) {
                    (*prog).accel_pc = pc0;
                    (*prog).accel_kind = if (mask == all_ne) { 5u8 } else { 4u8 };
                    (*prog).accel_len = llen;
                    (*prog).accel_lit = lit;
                    (*prog).accel_sole_line = (((mask != all_ne) && !((*alpha).raw_ill))
                        && pike_sole_line(&(ops), (*prog).start, pc0, (1usize << nl_cls)));
                    return ();
                };
            };
        };
        if flat_wide
            && let PikeOp::Sym { mask: mask, to: to } = ((ops)[(second as usize)])
            && (to == pc0)
            && ((mask == all_ne) || ((mask == all_no_nl) && solo_nl))
        {
            let mut lit: [u8; 16] = [0u8; 16];
            let (mut llen, ends_match) = pike_extract_lit(
                &(ops),
                &(*alpha),
                (*prog).eof_cls,
                wide_cls,
                first,
                &mut (lit),
            );
            if ends_match && (llen >= 1u8) {
                (*prog).accel_pc = pc0;
                (*prog).accel_kind = if (mask == all_ne) { 3u8 } else { 2u8 };
                (*prog).accel_len = llen;
                (*prog).accel_lit = lit;
                return ();
            };
            if (mask != all_ne) {
                for k in 0usize..16usize {
                    if (k >= (llen as usize)) {
                        break;
                    };
                    if ((lit)[k] == 10u8) {
                        llen = (k as u8);
                        break;
                    };
                }
            };
            if (llen >= 1u8) {
                (*prog).accel_pc = pc0;
                (*prog).accel_kind = if (mask == all_ne) { 7u8 } else { 6u8 };
                (*prog).accel_len = llen;
                (*prog).accel_lit = lit;
                (*prog).accel_sole_line = (((mask != all_ne) && !((*alpha).raw_ill))
                    && pike_sole_line(&(ops), (*prog).start, pc0, (1usize << nl_cls)));
                return ();
            };
        };
    }
}

// pkg/regex/pike/vm.blood:770
#[inline]
pub fn pike_find_lit(
    mut d: &[u8],
    mut from: usize,
    mut to: usize,
    mut lit: [u8; 16],
    mut llen: usize,
) -> usize {
    if (llen == 1usize) {
        std_bytes_find_byte(&(d), from, to, (lit)[0])
    } else {
        std_bytes_find(d, from, to, &(&(lit)[0..llen]))
    }
}

// pkg/regex/pike/vm.blood:781
pub fn pike_exec(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
    mut nslots: usize,
    mut full: bool,
    mut start_only: bool,
    mut raw_from: bool,
) -> bool {
    if let Some(run) = ((*prog).run.clone()) {
        let mut q: RunQuery = if full {
            RunQuery::Whole
        } else if (nslots == 0) {
            RunQuery::Any
        } else if (*prog).longest && (nslots == 2) {
            RunQuery::Longest
        } else {
            RunQuery::First
        };
        let Some(sp) = (run_find(&(run), &(*alpha), d, from, q)) else {
            return false;
        };
        if start_only && (sp.lo != from) {
            return false;
        };
        if (nslots == 0) {
            return true;
        };
        pike_ensure_work(&(*prog), &mut (*w), nslots);
        run_slots(&(run), d, sp, nslots, &mut (*w));
        return true;
    };
    if (*prog).raw_bytes {
        return pike_exec_raw(
            &(*prog),
            &mut (*w),
            d,
            from,
            nslots,
            full,
            start_only,
            raw_from,
        );
    };
    if ((from > d.len()) || (((*prog).ops).len() == 0)) {
        return false;
    };
    if ((*prog).anchored || full) && (from > 0) {
        return false;
    };
    let mut start: usize = if ((raw_from && !((*alpha).raw_ill)) || (*prog).byte_mode) {
        from
    } else {
        align_utf8_ceil(d, from)
    };
    if start_only && (start != from) {
        return false;
    };
    if ((d.len() - start) < (*prog).min_bytes) {
        return false;
    };
    pike_ensure_work(&(*prog), &mut (*w), nslots);
    ((*w).raw_cur_pc).truncate(0);
    ((*w).raw_cur_slots).truncate(0);
    for s in 0..nslots {
        ((*w).best_slots)[s] = PIKE_UNSET;
    }
    let mut ops: &[PikeOp] = (&((*prog).ops)[0..((*prog).ops).len()]);
    let mut anchored: bool = (((*prog).anchored || full) || start_only);
    let mut use_inner: bool = (!(anchored) && inner_ready((*prog).inner, d, start));
    let mut use_lead: bool =
        ((!(anchored) && !(use_inner)) && !(matches!((*prog).lead, LeadSkip::None)));
    let mut use_skip: bool = (((!(anchored) && !(use_inner)) && !(use_lead))
        && !(matches!((*prog).skip, SkipKind::None)));
    let mut min_b: usize = inner_min_before((*prog).inner);
    let mut lead_lit: &[u8] = ((*prog).lead_lit).as_bytes();
    let mut has_hit: bool = false;
    let mut next_hit: usize = 0;
    let mut accel_until: usize = 0;
    let mut accel_nl_end: usize = 0;
    let mut accel_nl_valid: bool = false;
    let mut matched: bool = false;
    let mut start_line: bool = matches!(
        (ops)[((*prog).start as usize)],
        PikeOp::Assert {
            kind: AssertKind::StartLine { crlf: false },
            ..
        }
    );
    let mut nl_cls: usize = (((*alpha).ascii)[10] as usize);
    let mut prev_cls: usize = pike_prev_cls(&(*alpha), d, start);
    let mut prev_dl: usize = pike_prev_dl(&(*alpha), d, start);
    let mut at: usize = start;
    {
        loop {
            if !(anchored) && !(matched) && (((*w).raw_cur_pc).len() == 0) && (at < d.len()) {
                let mut jump: usize = at;
                if let Some(td) = ((*prog).teddy.as_ref()) {
                    jump = Teddy_find_candidate_at(&(td), d, at);
                    if (jump >= d.len()) {
                        break;
                    };
                } else if use_inner && (!(has_hit) || ((at + min_b) > next_hit)) {
                    let mut hit: usize = inner_find_hit((*prog).inner, d, at);
                    if (hit >= d.len()) {
                        break;
                    };
                    has_hit = true;
                    next_hit = hit;
                    jump = inner_start_floor((*prog).inner, d, at, hit);
                } else if use_lead {
                    jump = lead_next((*prog).lead, lead_lit, d, at);
                    if (jump >= d.len()) {
                        break;
                    };
                } else if use_skip && !(skip_hits_byte((*prog).skip, (d)[at])) {
                    jump = skip_next((*prog).skip, d, (at + 1));
                    if (jump >= d.len()) {
                        break;
                    };
                };
                if (jump > at) {
                    at = jump;
                    prev_cls = pike_prev_cls(&(*alpha), d, at);
                    prev_dl = pike_prev_dl(&(*alpha), d, at);
                };
                if start_line && (at > 0usize) && (at < d.len()) && ((d)[(at - 1usize)] != 10u8) {
                    let mut nl: usize = std_bytes_find_byte(&(d), at, d.len(), 10u8);
                    if (nl >= d.len()) {
                        break;
                    };
                    at = (nl + 1usize);
                    prev_cls = nl_cls;
                    prev_dl = nl_cls;
                    continue;
                };
            } else if ((*prog).accel_kind != 0u8)
                && (((*w).raw_cur_pc).len() == 1usize)
                && (((*w).raw_cur_pc)[0] == (*prog).accel_pc)
                && !(matched)
                && !(full)
                && !((*prog).longest)
                && (at >= accel_until)
                && (at < d.len())
            {
                let mut ak: u8 = (*prog).accel_kind;
                if (ak == 1u8) && (nslots <= 2usize) {
                    let mut nl: usize = std_bytes_find_byte(&(d), at, d.len(), 10u8);
                    if ((nl == at) || std_bytes_is_ascii(&(&(d)[at..nl]))) {
                        if (nslots >= 2usize) {
                            ((*w).best_slots)[0usize] = ((*w).raw_cur_slots)[0];
                            ((*w).best_slots)[1usize] = nl;
                        };
                        return true;
                    };
                    accel_until = if (nl < d.len()) {
                        (nl + 1usize)
                    } else {
                        d.len()
                    };
                } else if ((ak == 2u8) || (ak == 3u8)) && (nslots <= 2usize) {
                    let mut llen: usize = ((*prog).accel_len as usize);
                    let mut stop: usize = pike_find_lit(d, at, d.len(), (*prog).accel_lit, llen);
                    if (stop < d.len())
                        && ((stop == at) || std_bytes_is_ascii(&(&(d)[at..stop])))
                        && ((ak == 3u8) || (std_bytes_find_byte(&(d), at, stop, 10u8) == stop))
                    {
                        if (nslots >= 2usize) {
                            ((*w).best_slots)[0usize] = ((*w).raw_cur_slots)[0];
                            ((*w).best_slots)[1usize] = (stop + llen);
                        };
                        return true;
                    };
                    accel_until = if (stop < d.len()) {
                        (stop + 1usize)
                    } else {
                        d.len()
                    };
                } else if ((((ak == 4u8) || (ak == 6u8))
                    && ((anchored || (*prog).accel_sole_line)
                        || ((start_line && (at > 0usize)) && ((d)[(at - 1usize)] != 10u8))))
                    || (((ak == 5u8) || (ak == 7u8)) && anchored))
                {
                    let mut lim: usize = if ((ak == 4u8) || (ak == 6u8)) {
                        if (!(accel_nl_valid) || (at > accel_nl_end)) {
                            accel_nl_end = std_bytes_find_byte(&(d), at, d.len(), 10u8);
                            accel_nl_valid = true;
                        };
                        accel_nl_end
                    } else {
                        d.len()
                    };
                    let mut llen: usize = ((*prog).accel_len as usize);
                    let mut stop: usize = pike_find_lit(d, at, lim, (*prog).accel_lit, llen);
                    if (stop >= lim) {
                        if (anchored || (lim >= d.len())) {
                            break;
                        };
                        ((*w).raw_cur_pc).truncate(0);
                        ((*w).raw_cur_slots).truncate(0);
                        at = (lim + 1usize);
                        prev_cls = nl_cls;
                        prev_dl = nl_cls;
                        continue;
                    };
                    if (stop == at) {
                        accel_until = (at + 1usize);
                    } else if std_bytes_is_ascii(&(&(d)[at..stop])) {
                        accel_until = (stop + 1usize);
                        at = stop;
                        prev_cls = (((*alpha).ascii)[((d)[(stop - 1usize)] as usize)] as usize);
                        prev_dl = prev_cls;
                    } else {
                        accel_until = if (lim < d.len()) {
                            (lim + 1usize)
                        } else {
                            d.len()
                        };
                    };
                };
            };
            let mut step: WideStep = if (at < d.len()) {
                pike_step(&(*alpha), d, at)
            } else {
                WideStep {
                    width: 0,
                    cls: (*prog).eof_cls,
                }
            };
            (*w)._gen = pike_bump_gen(&mut ((*w).seen), &mut ((*w)._gen));
            ((*w).cur_pc).truncate(0);
            ((*w).cur_slots).truncate(0);
            let mut longest: bool = (((*prog).longest && !(full)) && (nslots == 2));
            let mut nraw: usize = ((*w).raw_cur_pc).len();
            for ti in 0..nraw {
                let mut base: usize = (ti * nslots);
                let mut lo: usize = if longest {
                    ((*w).raw_cur_slots)[base]
                } else {
                    0
                };
                if longest && matched && (lo > ((*w).best_slots)[0]) {
                    break;
                };
                for s in 0..nslots {
                    ((*w).scratch)[s] = ((*w).raw_cur_slots)[(base + s)];
                }
                if {
                    let a_4 = ((*w).raw_cur_pc)[ti];
                    pike_add_thread(
                        &(*prog),
                        &mut (*w),
                        &(ops),
                        d,
                        a_4,
                        at,
                        prev_cls,
                        prev_dl,
                        step.cls,
                        nslots,
                        full,
                    )
                } {
                    if !(longest) {
                        matched = true;
                        break;
                    };
                    if ((!(matched) || (lo < ((*w).best_slots)[0]))
                        || ((lo == ((*w).best_slots)[0]) && (at > ((*w).best_slots)[1])))
                    {
                        pike_accept_longest(&mut (*w), lo, at, nslots);
                    };
                    matched = true;
                };
            }
            if !(matched)
                && (!(anchored) || (at == start))
                && ((!(start_line) || (at == 0usize)) || ((d)[(at - 1usize)] == 10u8))
                && pike_seed(&mut (*w), (*prog).start, at, nslots)
            {
                if pike_add_thread(
                    &(*prog),
                    &mut (*w),
                    &(ops),
                    d,
                    (*prog).start,
                    at,
                    prev_cls,
                    prev_dl,
                    step.cls,
                    nslots,
                    full,
                ) {
                    if longest {
                        pike_accept_longest(&mut (*w), at, at, nslots);
                    };
                    matched = true;
                };
            };
            if matched && (nslots == 0) {
                return true;
            };
            if (at >= d.len()) {
                break;
            };
            if (((*w).cur_pc).len() == 0) && (matched || anchored) {
                break;
            };
            ((*w).raw_nxt_pc).truncate(0);
            ((*w).raw_nxt_slots).truncate(0);
            if (step.width == 0) {
                if (matched || anchored) {
                    break;
                };
                ((*w).raw_cur_pc).truncate(0);
                ((*w).raw_cur_slots).truncate(0);
                prev_cls = PIKE_CLS_NONE;
                at = (at + 1);
                prev_dl = pike_prev_dl(&(*alpha), d, at);
                continue;
            };
            (*w).nxt_gen = pike_bump_gen(&mut ((*w).nxt_seen), &mut ((*w).nxt_gen));
            let mut ngen: u32 = (*w).nxt_gen;
            let mut cls_bit: usize = (1usize << step.cls);
            let mut ncur: usize = ((*w).cur_pc).len();
            for ti in 0..ncur {
                if let PikeOp::Sym { mask: mask, to: to } = ((ops)[(((*w).cur_pc)[ti] as usize)]) {
                    if ((mask & cls_bit) != 0) && (((*w).nxt_seen)[(to as usize)] != ngen) {
                        ((*w).nxt_seen)[(to as usize)] = ngen;
                        ((*w).raw_nxt_pc).push(to);
                        let mut base: usize = (ti * nslots);
                        for s in 0..nslots {
                            ((*w).raw_nxt_slots).push(((*w).cur_slots)[(base + s)]);
                        }
                    };
                };
            }
            std::mem::swap(&mut w.raw_cur_pc, &mut w.raw_nxt_pc);
            std::mem::swap(&mut w.raw_cur_slots, &mut w.raw_nxt_slots);
            if (((*w).raw_cur_pc).len() == 0) && (matched || anchored) {
                break;
            };
            prev_cls = step.cls;
            prev_dl = step.cls;
            at = (at + step.width);
        }
    };
    matched
}
