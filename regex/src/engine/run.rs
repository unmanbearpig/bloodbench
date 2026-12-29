// Ported from pkg/regex/engine/run.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/engine/run.blood:5
#[derive(Clone, Debug, PartialEq)]
pub enum RunAtom {
    Bytes {
        set: std_bytes_ByteSet,
    },
    Scalars {
        ascii: std_bytes_ByteSet,
        wide: usize,
        starts: std_bytes_ByteSet,
    },
    Literal {
        unit: String,
    },
}

// pkg/regex/engine/run.blood:14
#[derive(Clone, Debug, PartialEq)]
pub struct CountedRun {
    pub atom: RunAtom,
    pub min: usize,
    pub max: usize,
    pub lazy: bool,
    pub single: u16,
    pub groups: RunGroups,
}

// pkg/regex/engine/run.blood:25
pub fn run_single_of(mut set: &std_bytes_ByteSet) -> u16 {
    if !(matches!((*set).mode(), ByteMode::Single)) {
        return 256u16;
    };
    let mut bm: [usize; 4] = (*set).bitmap();
    for w in 0..4 {
        if ((bm)[w] != 0usize) {
            return (((w * 64usize) + (((bm)[w]).trailing_zeros() as usize)) as u16);
        };
    }
    256u16
}

// pkg/regex/engine/run.blood:40
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RunPrefix {
    pub required: usize,
    pub room: usize,
}

// pkg/regex/engine/run.blood:43
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RunSave {
    pub slot: usize,
    pub prefix: RunPrefix,
}

// pkg/regex/engine/run.blood:45
#[derive(Clone, Debug, PartialEq)]
pub enum RunGroups {
    Unit { outer: usize },
    Sequence { saves: Vec<RunSave> },
}

// pkg/regex/engine/run.blood:50
pub fn add_copies(mut base: RunPrefix, mut body: RunPrefix, mut copies: usize) -> RunPrefix {
    RunPrefix {
        required: (base.required + (body.required * copies)),
        room: pat_saturating_add(base.room, pat_saturating_mul(body.room, copies)),
    }
}

// pkg/regex/engine/run.blood:59
pub fn run_sequence(
    mut parts: &Vec<Part>,
    mut id: usize,
    mut at: &mut RunPrefix,
    mut saves: &mut Vec<RunSave>,
) -> bool {
    match (*parts)[id].clone() {
        Part::Sym { .. } => (*at).required += 1,
        Part::Capture {
            idx: idx,
            body: body,
            ..
        } => {
            (*saves).push(RunSave {
                slot: (2 * idx),
                prefix: (*at),
            });
            if !(run_sequence(&(*parts), body, &mut (*at), &mut (*saves))) {
                return false;
            };
            (*saves).push(RunSave {
                slot: ((2 * idx) + 1),
                prefix: (*at),
            });
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                if !(run_sequence(&(*parts), (kids)[i], &mut (*at), &mut (*saves))) {
                    return false;
                };
            }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: false,
            lazy: false,
        } => {
            if let Part::Sym { .. } = ((*parts)[body].clone()) {
                (*at).required += min;
                (*at).room = pat_saturating_add((*at).room, (max - min));
            } else {
                if ((min == 0) || (min != max)) {
                    return false;
                };
                let mut start = (*saves).len();
                let mut unit = RunPrefix {
                    required: 0,
                    room: 0,
                };
                if !(run_sequence(&(*parts), body, &mut (unit), &mut (*saves))) {
                    return false;
                };
                let mut prefix = add_copies((*at), unit, (min - 1));
                for i in start..(*saves).len() {
                    ((*saves)[i]).prefix = add_copies(prefix, ((*saves)[i]).prefix, 1);
                }
                (*at) = add_copies(prefix, unit, 1);
            };
        }
        _ => return false,
    };
    true
}

// pkg/regex/engine/run.blood:93
pub fn sequence_plan(mut p: &Parsed, mut masks: &Vec<usize>) -> Option<CountedRun> {
    if (((*p).sets).len() != 1) {
        return None;
    };
    let Some(RunAtom::Bytes { set: ascii }) = (run_symbol(&(*p), &(*masks), 0)) else {
        return None;
    };
    let mut at = RunPrefix {
        required: 0,
        room: 0,
    };
    let mut saves: Vec<RunSave> = vec![];
    if !(run_sequence(&((*p).parts), (*p).root, &mut (at), &mut (saves))) {
        return None;
    };
    let mut max: usize = pat_saturating_add(at.required, at.room);
    let mut min_req: usize = if (at.room > 0usize) && (max >= 16usize) {
        8usize
    } else {
        64usize
    };
    if (at.required < min_req) {
        return None;
    };
    let mut single: u16 = run_single_of(&(ascii));
    Some(CountedRun {
        atom: RunAtom::Bytes { set: ascii.clone() },
        min: at.required,
        max: max,
        lazy: false,
        single: single,
        groups: RunGroups::Sequence {
            saves: saves.clone(),
        },
    })
}

// pkg/regex/engine/run.blood:117
pub fn run_symbol(mut p: &Parsed, mut masks: &Vec<usize>, mut set: usize) -> Option<RunAtom> {
    if (*p).raw_bytes {
        let (bm, wide) = pike_byte_mask(&(((*p).sets)[set]));
        if wide {
            return None;
        };
        return Some(RunAtom::Bytes {
            set: std_bytes_ByteSet_from_bitmap(&([bm.w0, bm.w1, bm.w2, bm.w3])),
        });
    };
    let mut mask = set_to_mask(&(((*p).sets)[set]));
    let mut ascii = std_bytes_ByteSet_from_bitmap(&([mask.lo, mask.hi, 0, 0]));
    if !(mask.wide) {
        return Some(RunAtom::Bytes { set: ascii });
    };
    let mut starts = std_bytes_ByteSet_from_bitmap(&([mask.lo, mask.hi, usize::MAX, usize::MAX]));
    Some(RunAtom::Scalars {
        ascii: ascii,
        wide: (*masks)[set],
        starts: starts,
    })
}

// pkg/regex/engine/run.blood:131
pub fn run_atom(mut p: &Parsed, mut masks: &Vec<usize>, mut body: usize) -> Option<RunAtom> {
    if let Part::Sym { set: set } = (((*p).parts)[body].clone()) {
        return run_symbol(&(*p), &(*masks), set);
    };
    if pat_has_capture(&((*p).parts), body) {
        return None;
    };
    let Some(unit) = (pat_literal_arm(&((*p).parts), &((*p).sets), body)) else {
        return None;
    };
    if (((unit).len() == 0) || ((unit).len() > PREFILTER_MAX_REQS)) {
        return None;
    };
    Some(RunAtom::Literal {
        unit: unit.to_owned(),
    })
}

// pkg/regex/engine/run.blood:143
pub fn run_plan(mut p: &Parsed, mut masks: &Vec<usize>) -> Option<CountedRun> {
    let mut id = (*p).root;
    let mut outer: usize = 0;
    while let Part::Capture { body: body, .. } = (((*p).parts)[id].clone()) {
        outer += 1;
        id = body;
    }
    if let Part::Series { .. } = (((*p).parts)[id].clone()) {
        return sequence_plan(&(*p), &(*masks));
    };
    let Part::Repeat {
        body: body,
        min: min,
        max: max,
        possessive: false,
        lazy: lazy,
    } = (((*p).parts)[id].clone())
    else {
        return None;
    };
    if (min == 0) {
        return None;
    };
    let mut inner = pat_bare_root(&((*p).parts), body);
    if (min == max) && !(matches!(((*p).parts)[inner], Part::Sym { .. })) {
        if let Some(seq) = (sequence_plan(&(*p), &(*masks))) {
            return Some(seq.clone());
        };
    };
    if (min < 16) && ((max < 16) || (max == usize::MAX)) {
        if (((min != 1) || (max != usize::MAX)) || lazy) {
            return None;
        };
        if !(matches!(((*p).parts)[inner], Part::Sym { .. })) {
            return None;
        };
    };
    let Some(atom) = (run_atom(&(*p), &(*masks), inner)) else {
        return None;
    };
    let mut width: usize = match atom.clone() {
        RunAtom::Bytes { .. } | RunAtom::Scalars { .. } => 1,
        RunAtom::Literal { unit: unit } => (unit).len(),
    };
    let mut single: u16 = if let RunAtom::Bytes { set: set } = (atom.clone()) {
        run_single_of(&(set))
    } else {
        256u16
    };
    Some(CountedRun {
        atom: atom.clone(),
        min: (min * width),
        max: pat_saturating_mul(max, width),
        lazy: lazy,
        single: single,
        groups: RunGroups::Unit { outer: outer },
    })
}

// pkg/regex/engine/run.blood:173
pub fn counted_program(mut p: &Parsed, mut masks: &Vec<usize>) -> Option<PikeProg> {
    let Some(run) = (run_plan(&(*p), &(*masks))) else {
        return None;
    };
    let mut prog = empty_pike_prog();
    prog.min_bytes = run.min;
    prog.byte_mode = ((*p).raw_bytes || (*p).byte_mode);
    prog.captures = (*p).captures;
    prog.names = pike_clone_names(&((*p).capture_names));
    prog.has_names = pike_has_names(&(prog.names));
    prog.run = Some(run.clone());
    Some(prog.clone())
}

// pkg/regex/engine/run.blood:186
pub const RUN_BLOCK: usize = 64;

// pkg/regex/engine/run.blood:191
#[inline]
pub fn run_find_not_byte(mut c: u8, mut d: &[u8], mut from: usize, mut end: usize) -> usize {
    let mut rem: usize = (end - from);
    if (rem >= 32usize) {
        let mut pos: usize = from;
        let mut lim: usize = (end - 32usize);
        while (pos < lim) {
            let mut m: u32 = ((Lane::<32>::load(d, pos)).nev(Lane::splat(c))).bitmask();
            if (m != 0u32) {
                return (pos + ((m).trailing_zeros() as usize));
            };
            pos += 32usize;
        }
        let mut tail: u32 = ((Lane::<32>::load(d, lim)).nev(Lane::splat(c))).bitmask();
        if (tail != 0u32) {
            return (lim + ((tail).trailing_zeros() as usize));
        };
        return end;
    };
    if (rem >= 16usize) {
        let mut m0: u32 = ((Lane::<16>::load(d, from)).nev(Lane::splat(c))).bitmask();
        if (m0 != 0u32) {
            return (from + ((m0).trailing_zeros() as usize));
        };
        let mut lim: usize = (end - 16usize);
        if (lim > from) {
            let mut m1: u32 = ((Lane::<16>::load(d, lim)).nev(Lane::splat(c))).bitmask();
            if (m1 != 0u32) {
                return (lim + ((m1).trailing_zeros() as usize));
            };
        };
        return end;
    };
    let mut pos: usize = from;
    while (pos < end) {
        if ((d)[pos] != c) {
            return pos;
        };
        pos += 1usize;
    }
    end
}

// pkg/regex/engine/run.blood:227
pub fn run_skip_pair(mut c: u8, mut d: &[u8], mut from: usize, mut need: usize) -> usize {
    let mut starts: usize = ((d.len() - need) + 1usize);
    let mut probe: usize = (need - 1usize);
    let mut s1: &[u8] = (&(d)[0..starts]);
    let mut s2: &[u8] = (&(d)[probe..(probe + starts)]);
    if ((s1.len() != starts) || (s2.len() != starts)) {
        return from;
    };
    let mut vc: Lane<32> = Lane::<32>::splat(c);
    let mut at: usize = from;
    if (starts >= 128usize) {
        let mut lim128: usize = (starts - 128usize);
        while (at <= lim128) {
            let mut c0 = (Lane::<32>::load(s1, at)).eqv(vc);
            let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vc);
            let mut c2 = (Lane::<32>::load(s1, (at + 64usize))).eqv(vc);
            let mut c3 = (Lane::<32>::load(s1, (at + 96usize))).eqv(vc);
            if (((c0 | c1) | (c2 | c3)).bitmask() != 0u32) {
                let mut ha: usize = (((c0 & ((Lane::<32>::load(s2, at)).eqv(vc))).bitmask()
                    as usize)
                    | (((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vc))).bitmask()
                        as usize)
                        << 32usize));
                if (ha != 0usize) {
                    return (at + ((ha).trailing_zeros() as usize));
                };
                let mut hb: usize = (((c2 & ((Lane::<32>::load(s2, (at + 64usize))).eqv(vc)))
                    .bitmask() as usize)
                    | (((c3 & ((Lane::<32>::load(s2, (at + 96usize))).eqv(vc))).bitmask()
                        as usize)
                        << 32usize));
                if (hb != 0usize) {
                    return ((at + 64usize) + ((hb).trailing_zeros() as usize));
                };
            };
            at += 128usize;
        }
    };
    if (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        while (at <= lim32) {
            let mut m: u32 = (((Lane::<32>::load(s1, at)).eqv(vc))
                & ((Lane::<32>::load(s2, at)).eqv(vc)))
            .bitmask();
            if (m != 0u32) {
                return (at + ((m).trailing_zeros() as usize));
            };
            at += 32usize;
        }
    };
    at
}

// pkg/regex/engine/run.blood:266
pub fn run_single_byte(
    mut c: u8,
    mut d: &[u8],
    mut from: usize,
    mut need: usize,
    mut limit: usize,
) -> Option<Span> {
    let mut len: usize = d.len();
    let mut at: usize = from;
    let mut probe_off: usize = (need - 1usize);
    while (need <= (len - at)) {
        if ((d)[(at + probe_off)] != c) {
            at += need;
            let mut left: usize = (len - at);
            if (need > left) {
                return None;
            };
            if (need < RUN_BLOCK) {
                if (need == 1usize) {
                    at = std_bytes_find_byte(&(d), at, len, c);
                } else if (left >= (need + 31usize)) {
                    at = run_skip_pair(c, d, at, need);
                };
            };
            continue;
        };
        let mut rem: usize = (len - at);
        let mut end: usize = (at + (if (limit < rem) { limit } else { rem }));
        let mut stop: usize = run_find_not_byte(c, d, at, end);
        if ((stop - at) >= need) {
            return Some(Span { lo: at, hi: stop });
        };
        at = (stop + 1usize);
    }
    None
}

// pkg/regex/engine/run.blood:295
pub fn run_bytes(
    mut set: &std_bytes_ByteSet,
    mut d: &[u8],
    mut from: usize,
    mut need: usize,
    mut limit: usize,
) -> Option<Span> {
    let mut at = from;
    while (need <= ((d).len() - at)) {
        if !((*set).contains((d)[((at + need) - 1)])) {
            at += need;
            if (need < RUN_BLOCK) && (at < (d).len()) {
                at = ((*set).find_first(d, at)).unwrap_or_else(|| (d).len());
            };
            continue;
        };
        let mut end = (at + std::cmp::min(limit, ((d).len() - at)));
        let mut stop = ((*set).find_first_not((&(d)[0..end]), at)).unwrap_or_else(|| end);
        if ((stop - at) >= need) {
            return Some(Span { lo: at, hi: stop });
        };
        at = (stop + 1);
    }
    None
}

// pkg/regex/engine/run.blood:313
pub fn run_scalars(
    mut ascii: &std_bytes_ByteSet,
    mut mask: usize,
    mut starts: &std_bytes_ByteSet,
    mut alpha: &Alphabet,
    mut d: &[u8],
    mut from: usize,
    mut need: usize,
    mut limit: usize,
) -> Option<Span> {
    let mut at = if (*alpha).raw_ill {
        align_utf8_ceil(d, from)
    } else {
        from
    };
    let mut no_ascii = matches!((*ascii).mode(), ByteMode::Empty);
    while (need <= ((d).len() - at)) {
        if no_ascii {
            at = std_bytes_find_non_ascii(&(d), at, (d).len());
            if (need > ((d).len() - at)) {
                break;
            };
        };
        let mut probe = (d)[((at + need) - 1)];
        if (probe < 128) && !((*ascii).contains(probe)) {
            at += need;
            if (need < RUN_BLOCK) {
                at = ((*starts).find_first(d, at)).unwrap_or_else(|| (d).len());
            };
            continue;
        };
        let mut lo = at;
        let mut n: usize = 0;
        while (at < (d).len()) && (n < limit) {
            if ((d)[at] < 128) {
                let mut end = (at + std::cmp::min((limit - n), ((d).len() - at)));
                let mut stop = ((*ascii).find_first_not((&(d)[0..end]), at)).unwrap_or_else(|| end);
                n += (stop - at);
                at = stop;
                if ((at == end) || ((d)[at] < 128)) {
                    break;
                };
            };
            let mut step = pike_step(&(*alpha), d, at);
            if ((step.width == 0) || (((mask >> step.cls) & 1) == 0)) {
                break;
            };
            n += 1;
            at += step.width;
        }
        if (n >= need) {
            return Some(Span { lo: lo, hi: at });
        };
        if (at == (d).len()) {
            break;
        };
        at = if (*alpha).raw_ill {
            align_utf8_ceil(d, (at + 1))
        } else {
            (at + 1)
        };
    }
    None
}

// pkg/regex/engine/run.blood:353
pub fn run_period_end(mut d: &[u8], mut start: usize, mut width: usize, mut end: usize) -> usize {
    let mut pos = (start + width);
    while ((end - pos) >= 32) {
        let mut a = Lane::<32>::load(d, (pos - width));
        let mut b = Lane::<32>::load(d, pos);
        let mut diff = ((a).nev(b)).bitmask();
        if (diff != 0) {
            return (pos + ((diff as usize).trailing_zeros() as usize));
        };
        pos += 32;
    }
    while (pos < end) && ((d)[pos] == (d)[(pos - width)]) {
        pos += 1;
    }
    pos
}

// pkg/regex/engine/run.blood:366
pub fn run_literal(
    mut unit: &[u8],
    mut d: &[u8],
    mut from: usize,
    mut need: usize,
    mut limit: usize,
) -> Option<Span> {
    let mut at = from;
    let mut last = ((d).len() - need);
    while (at <= last) {
        let mut lo = std_bytes_find(d, at, (last + (unit).len()), unit);
        if (lo > last) {
            break;
        };
        let mut end = (lo + std::cmp::min(limit, ((d).len() - lo)));
        let mut stop = run_period_end(d, lo, (unit).len(), end);
        if ((stop - lo) >= need) {
            return Some(Span {
                lo: lo,
                hi: (stop - ((stop - lo) % (unit).len())),
            });
        };
        at = ((stop - (unit).len()) + 1);
    }
    None
}

// pkg/regex/engine/run.blood:385
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum RunQuery {
    Any,
    First,
    Longest,
    Whole,
}

// pkg/regex/engine/run.blood:388
#[inline]
pub fn run_find(
    mut run: &CountedRun,
    mut alpha: &Alphabet,
    mut d: &[u8],
    mut from: usize,
    mut query: RunQuery,
) -> Option<Span> {
    let mut n: usize = d.len();
    if (((from > n) || ((*run).min == 0usize)) || ((*run).min > (n - from))) {
        return None;
    };
    let mut whole = matches!(query, RunQuery::Whole);
    let mut shortest = (matches!(query, RunQuery::Any)
        || (if (*run).lazy
            && let RunQuery::First = (query)
        {
            true
        } else {
            false
        }));
    let mut limit = if shortest { (*run).min } else { (*run).max };
    if ((*run).single < 256u16) {
        if whole && (n > limit) {
            return None;
        };
        if whole && (n == 0usize) {
            return None;
        };
        let mut need: usize = if whole { n } else { (*run).min };
        let mut hit = run_single_byte(((*run).single as u8), d, from, need, limit);
        if whole
            && let Some(sp) = (hit)
            && ((sp.lo != 0usize) || (sp.hi != n))
        {
            return None;
        };
        return hit;
    };
    let mut hit: Option<Span> = match (*run).atom.clone() {
        RunAtom::Bytes { set: set } => {
            if whole && (n > limit) {
                return None;
            };
            run_bytes(&(set), d, from, if whole { n } else { (*run).min }, limit)
        }
        RunAtom::Scalars {
            ascii: ascii,
            wide: wide,
            starts: starts,
        } => run_scalars(
            &(ascii),
            wide,
            &(starts),
            &(*alpha),
            d,
            from,
            (*run).min,
            limit,
        ),
        RunAtom::Literal { unit: unit } => {
            if whole && ((n > limit) || ((n % (unit).len()) != 0)) {
                return None;
            };
            run_literal(
                (unit).as_bytes(),
                d,
                from,
                if whole { n } else { (*run).min },
                limit,
            )
        }
    };
    if whole
        && let Some(sp) = (hit)
        && ((sp.lo != 0) || (sp.hi != n))
    {
        return None;
    };
    hit
}

// pkg/regex/engine/run.blood:418
pub fn run_slots(
    mut run: &CountedRun,
    mut d: &[u8],
    mut sp: Span,
    mut nslots: usize,
    mut w: &mut PikeWork,
) -> () {
    if (nslots < 2) {
        return ();
    };
    ((*w).best_slots)[0] = sp.lo;
    ((*w).best_slots)[1] = sp.hi;
    if (nslots == 2) {
        return ();
    };
    match (*run).groups.clone() {
        RunGroups::Unit { outer: outer } => {
            let mut last = match (*run).atom.clone() {
                RunAtom::Bytes { .. } => (sp.hi - 1),
                RunAtom::Scalars { .. } => {
                    let mut p = align_utf8_floor(d, sp.lo, (sp.hi - 1));
                    if (match_utf8(d, p) == (sp.hi - p)) {
                        p
                    } else {
                        (sp.hi - 1)
                    }
                }
                RunAtom::Literal { unit: unit } => (sp.hi - (unit).len()),
            };
            for i in 1..(nslots / 2) {
                ((*w).best_slots)[(i * 2)] = if (i <= outer) { sp.lo } else { last };
                ((*w).best_slots)[((i * 2) + 1)] = sp.hi;
            }
        }
        RunGroups::Sequence { saves: saves } => {
            let mut extra = ((sp.hi - sp.lo) - (*run).min);
            for save in (saves).iter().cloned() {
                let mut n = (save.prefix.required + std::cmp::min(save.prefix.room, extra));
                ((*w).best_slots)[save.slot] = (sp.lo + n);
            }
        }
    };
}
