// Ported from pkg/regex/pike.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pike.blood:12
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum AssertKind {
    StartText,
    EndText,
    StartLine { crlf: bool },
    EndLine { crlf: bool },
}

// pkg/regex/pike.blood:21
#[inline]
pub fn pike_assertion(mut kind: AssertKind, mut d: &[u8], mut at: usize) -> bool {
    match kind {
        AssertKind::StartText => (at == 0),
        AssertKind::EndText => (at == (d).len()),
        AssertKind::StartLine { crlf: crlf } => {
            (((at == 0) || ((d)[(at - 1)] == b'\n'))
                || ((crlf && ((d)[(at - 1)] == b'\r'))
                    && ((at == (d).len()) || ((d)[at] != b'\n'))))
        }
        AssertKind::EndLine { crlf: crlf } => {
            (((at == (d).len()) || (crlf && ((d)[at] == b'\r')))
                || (((d)[at] == b'\n') && ((!(crlf) || (at == 0)) || ((d)[(at - 1)] != b'\r'))))
        }
    }
}

// pkg/regex/pike.blood:34
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ByteMask256 {
    pub w0: usize,
    pub w1: usize,
    pub w2: usize,
    pub w3: usize,
}

// pkg/regex/pike.blood:42
#[inline]
pub fn byte_mask256_empty() -> ByteMask256 {
    ByteMask256 {
        w0: 0,
        w1: 0,
        w2: 0,
        w3: 0,
    }
}

// pkg/regex/pike.blood:47
#[inline]
pub fn byte_mask256_holds(mut m: ByteMask256, mut b: u8) -> bool {
    let mut v: usize = (b as usize);
    if (v < 64) {
        (((m.w0 >> v) & 1usize) != 0)
    } else if (v < 128) {
        (((m.w1 >> (v - 64)) & 1usize) != 0)
    } else if (v < 192) {
        (((m.w2 >> (v - 128)) & 1usize) != 0)
    } else {
        (((m.w3 >> (v - 192)) & 1usize) != 0)
    }
}

// pkg/regex/pike.blood:60
pub fn byte_mask256_set_range(mut m: &mut ByteMask256, mut lo: u8, mut hi_incl: u8) -> () {
    let mut c: usize = (lo as usize);
    let mut stop: usize = ((hi_incl as usize) + 1);
    while (c < stop) {
        if (c < 64) {
            (*m).w0 = ((*m).w0 | (1usize << c));
        } else if (c < 128) {
            (*m).w1 = ((*m).w1 | (1usize << (c - 64)));
        } else if (c < 192) {
            (*m).w2 = ((*m).w2 | (1usize << (c - 128)));
        } else {
            (*m).w3 = ((*m).w3 | (1usize << (c - 192)));
        };
        c = (c + 1);
    }
}

// pkg/regex/pike.blood:79
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PikeOp {
    Sym {
        mask: usize,
        to: u32,
    },
    ByteSym {
        set_id: u32,
        to: u32,
    },
    IllByteSym {
        set_id: u32,
        to: u32,
    },
    Ahead {
        mask: usize,
        inv: bool,
        to: u32,
    },
    RawNot {
        set_id: u32,
        reject_ill: bool,
        to: u32,
    },
    WordBound {
        mask: usize,
        kind: WordBoundKind,
        unicode: bool,
        to: u32,
    },
    RawWordBound {
        unicode: bool,
        kind: WordBoundKind,
        to: u32,
    },
    PrevNotWord {
        mask: usize,
        inv: bool,
        to: u32,
    },
    NextNotWord {
        mask: usize,
        inv: bool,
        to: u32,
    },
    RawPrevNotWord {
        unicode: bool,
        to: u32,
    },
    RawNextNotWord {
        unicode: bool,
        to: u32,
    },
    Fork {
        first: u32,
        second: u32,
    },
    Loop {
        first: u32,
        second: u32,
        exit: u32,
    },
    Save {
        slot: u16,
        to: u32,
    },
    Assert {
        kind: AssertKind,
        to: u32,
    },
    Match,
}

// pkg/regex/pike.blood:121
pub const PIKE_UNSET: usize = usize::MAX;

// pkg/regex/pike.blood:123
pub const PIKE_CLS_NONE: usize = 64;

// pkg/regex/pike.blood:125
pub const PIKE_MAX_OPS: usize = (MAX_NODES + 8);

// pkg/regex/pike.blood:127
pub const PIKE_RUNTIME_MAX_OPS: usize = 2097152;

// pkg/regex/pike.blood:129
pub const PIKE_UNDO_TAG: u32 = 0xffff_ffffu32;

// pkg/regex/pike.blood:132
#[derive(Clone, Debug, PartialEq)]
pub struct PikeProg {
    pub run: Option<CountedRun>,
    pub ops: Vec<PikeOp>,
    pub byte_sets: Vec<ByteMask256>,
    pub raw_not_sets: Vec<Set>,
    pub raw_bytes: bool,
    pub byte_mode: bool,
    pub min_bytes: usize,
    pub start: u32,
    pub eof_cls: usize,
    pub all_mask: usize,
    pub anchored: bool,
    pub captures: usize,
    pub names: Vec<String>,
    pub has_names: bool,
    pub lead: LeadSkip,
    pub lead_lit: String,
    pub skip: SkipKind,
    pub inner: InnerSkip,
    pub teddy: Option<Teddy>,
    pub teddy_full: bool,
    pub longest: bool,
    pub raw_ill: bool,
    pub accel_pc: u32,
    pub accel_kind: u8,
    pub accel_len: u8,
    pub accel_sole_line: bool,
    pub accel_lit: [u8; 16],
}

// pkg/regex/pike.blood:165
#[derive(Clone, Debug, PartialEq)]
pub struct Pike {
    pub prog: PikeProg,
    pub alphabet: Alphabet,
}

// pkg/regex/pike.blood:171
#[derive(Clone, Debug, PartialEq)]
pub struct PikeWork {
    pub raw_cur_pc: Vec<u32>,
    pub raw_cur_slots: Vec<usize>,
    pub raw_nxt_pc: Vec<u32>,
    pub raw_nxt_slots: Vec<usize>,
    pub cur_pc: Vec<u32>,
    pub cur_slots: Vec<usize>,
    pub seen: Vec<u32>,
    pub nxt_seen: Vec<u32>,
    pub _gen: u32,
    pub nxt_gen: u32,
    pub stack_pc: Vec<u32>,
    pub undo_slot: Vec<u16>,
    pub undo_val: Vec<usize>,
    pub scratch: Vec<usize>,
    pub best_slots: Vec<usize>,
}

// pkg/regex/pike.blood:190
pub const CAP_INLINE_SLOTS: usize = 16;

// pkg/regex/pike.blood:194
#[derive(Clone, Debug, PartialEq)]
pub struct Captures {
    pub nslots: usize,
    pub inline_slots: [usize; 16],
    pub extra: Vec<usize>,
    pub names: Vec<String>,
}

// pkg/regex/pike.blood:202
pub fn empty_pike_prog() -> PikeProg {
    PikeProg {
        ops: Vec::<PikeOp>::new(),
        byte_sets: Vec::<ByteMask256>::new(),
        raw_not_sets: Vec::<Set>::new(),
        raw_bytes: false,
        byte_mode: false,
        min_bytes: 0,
        start: 0u32,
        eof_cls: 0,
        all_mask: 0,
        anchored: false,
        captures: 0,
        names: Vec::<String>::new(),
        has_names: false,
        lead: LeadSkip::None,
        lead_lit: "".to_owned(),
        skip: SkipKind::None,
        inner: InnerSkip::None,
        teddy: None,
        teddy_full: false,
        run: None,
        longest: false,
        raw_ill: false,
        accel_pc: 0xffff_ffffu32,
        accel_kind: 0u8,
        accel_len: 0u8,
        accel_sole_line: false,
        accel_lit: [0u8; 16],
    }
}

// pkg/regex/pike.blood:227
pub fn pike(mut text: &str, mut u: &Unicode) -> Result<Pike, Refused> {
    Ok({ (pike_from_parsed(&((parse(&(text), &(*u)))?)))? })
}

// pkg/regex/pike.blood:232
pub fn pike_unicode(mut text: &str) -> Result<Pike, Refused> {
    Ok({ (pike_from_parsed(&((parse_unicode(&(text)))?)))? })
}

// pkg/regex/pike.blood:237
pub fn pike_from_parsed(mut parsed: &Parsed) -> Result<Pike, Refused> {
    Ok({
        let mut plan: PrefilterPlan = extract_prefilter_plan(&(*parsed));
        let mut tex: TeddyExtract =
            extract_teddy(&(*parsed), false, !(matches!(plan.inner, InnerSkip::None)));
        if !((*parsed).raw_bytes) {
            let mut words = pat_sig_words(((*parsed).sets).len());
            let mut sig = vec![0; words];
            let mut split =
                pat_partition_mode(&((*parsed).sets), &mut (sig), words, (*parsed).raw_ill);
            let mut pieces = pat_compact(
                &(if (*parsed).raw_ill {
                    split.clone()
                } else {
                    pat_coalesce_surrogates(split.clone())
                }),
                &mut (sig),
                words,
            );
            let mut count = ((sig).len() / words);
            if ((count + 1) <= PAT_CLASSES) {
                let mut masks = pat_masks(&(sig), words, ((*parsed).sets).len());
                let mut prog = match counted_program(&(*parsed), &(masks)) {
                    Some(run) => run.clone(),
                    None => {
                        (pike_compile_prog_with_cap(
                            &(*parsed),
                            &(masks),
                            count,
                            0,
                            false,
                            false,
                            plan.inner,
                            tex.teddy.clone(),
                            tex.full,
                            PIKE_RUNTIME_MAX_OPS,
                        ))?
                    }
                };
                let mut alphabet: Alphabet = pat_alphabet_mode(&(pieces), (*parsed).raw_ill);
                if let None = (prog.run) {
                    pike_init_accel(&mut (prog), &(alphabet));
                };
                return Ok(Pike {
                    prog: prog,
                    alphabet: alphabet.clone(),
                });
            };
            if !((*parsed).builtin) {
                return Err(Refused {
                    from: 0,
                    to: (*parsed).text_len,
                    why: "the pattern names more classes than one mask holds".to_owned(),
                });
            };
        };
        let mut prog = (pike_compile_raw_prog(
            &(*parsed),
            false,
            false,
            plan.inner,
            tex.teddy.clone(),
            tex.full,
            PIKE_RUNTIME_MAX_OPS,
        ))?;
        let mut pieces = vec![Piece {
            lo: 0,
            hi: PAT_SCALARS,
            class: 0,
        }];
        Pike {
            prog: prog.clone(),
            alphabet: pat_alphabet_mode(&(pieces), (*parsed).raw_ill),
        }
    })
}

// pkg/regex/pike.blood:266
pub fn pike_work_empty() -> PikeWork {
    PikeWork {
        raw_cur_pc: Vec::<u32>::new(),
        raw_cur_slots: Vec::<usize>::new(),
        raw_nxt_pc: Vec::<u32>::new(),
        raw_nxt_slots: Vec::<usize>::new(),
        cur_pc: Vec::<u32>::new(),
        cur_slots: Vec::<usize>::new(),
        seen: Vec::<u32>::new(),
        nxt_seen: Vec::<u32>::new(),
        _gen: 0u32,
        nxt_gen: 0u32,
        stack_pc: Vec::<u32>::new(),
        undo_slot: Vec::<u16>::new(),
        undo_val: Vec::<usize>::new(),
        scratch: Vec::<usize>::new(),
        best_slots: Vec::<usize>::new(),
    }
}

// pkg/regex/pike.blood:287
pub fn pike_work_for(mut prog: &PikeProg) -> PikeWork {
    let mut nops: usize = ((*prog).ops).len();
    let mut nslots: usize = (((*prog).captures + 1) * 2);
    PikeWork {
        raw_cur_pc: Vec::<u32>::new(),
        raw_cur_slots: Vec::<usize>::new(),
        raw_nxt_pc: Vec::<u32>::new(),
        raw_nxt_slots: Vec::<usize>::new(),
        cur_pc: Vec::<u32>::new(),
        cur_slots: Vec::<usize>::new(),
        seen: vec![0u32; nops],
        nxt_seen: vec![0u32; nops],
        _gen: 0u32,
        nxt_gen: 0u32,
        stack_pc: Vec::<u32>::new(),
        undo_slot: Vec::<u16>::new(),
        undo_val: Vec::<usize>::new(),
        scratch: vec![PIKE_UNSET; nslots],
        best_slots: vec![PIKE_UNSET; nslots],
    }
}

// pkg/regex/pike.blood:310
pub fn Pike_work(mut p: &Pike) -> PikeWork {
    pike_work_for(&((*p).prog))
}

// pkg/regex/pike.blood:313
#[inline]
pub fn cap_slot(mut c: &Captures, mut idx: usize) -> usize {
    if ((*c).nslots <= CAP_INLINE_SLOTS) {
        ((*c).inline_slots)[idx]
    } else {
        ((*c).extra)[idx]
    }
}

// pkg/regex/pike.blood:318
pub fn Captures_span(mut lo: usize, mut hi: usize) -> Captures {
    let mut inline_slots: [usize; 16] = [PIKE_UNSET; 16];
    (inline_slots)[0] = lo;
    (inline_slots)[1] = hi;
    Captures {
        nslots: 2,
        inline_slots: inline_slots,
        extra: Vec::<usize>::new(),
        names: Vec::<String>::new(),
    }
}

// pkg/regex/pike.blood:327
#[inline]
pub fn Captures_len(mut c: &Captures) -> usize {
    ((*c).nslots / 2)
}

// pkg/regex/pike.blood:331
#[inline]
pub fn Captures_get(mut c: &Captures, mut idx: usize) -> Option<Span> {
    if (idx >= ((*c).nslots / 2)) {
        return None;
    };
    let mut base: usize = (idx * 2);
    let mut lo: usize = cap_slot(&(*c), base);
    let mut hi: usize = cap_slot(&(*c), (base + 1));
    if (((lo == PIKE_UNSET) || (hi == PIKE_UNSET)) || (lo > hi)) {
        None
    } else {
        Some(Span { lo: lo, hi: hi })
    }
}

// pkg/regex/pike.blood:344
pub fn Captures_group(mut c: &Captures, mut idx: usize) -> Option<(usize, usize)> {
    match Captures_get(&(*c), idx) {
        Some(sp) => Some((sp.lo, sp.hi)),
        None => None,
    }
}

// pkg/regex/pike.blood:352
pub fn Captures_name(mut c: &Captures, mut name: &str) -> Option<Span> {
    match pike_name_index(&((*c).names), &(name)) {
        Some(idx) => Captures_get(&(*c), idx),
        None => None,
    }
}

// pkg/regex/pike.blood:360
pub fn Captures_named(mut c: &Captures, mut name: &str) -> Option<(usize, usize)> {
    match Captures_name(&(*c), &(name)) {
        Some(sp) => Some((sp.lo, sp.hi)),
        None => None,
    }
}

// pkg/regex/pike.blood:368
pub fn Captures_text(mut c: &Captures, mut hay: &str, mut idx: usize) -> Option<String> {
    match Captures_get(&(*c), idx) {
        Some(sp) => {
            if (sp.hi <= (*hay).len()) && (sp.lo <= sp.hi) {
                let mut bytes: &[u8] = (hay).as_bytes();
                Some(String::from_utf8_lossy(&(&(bytes)[sp.lo..sp.hi])).into_owned())
            } else {
                None
            }
        }
        None => None,
    }
}

// pkg/regex/pike.blood:383
pub fn captures(mut p: &Pike, mut w: &mut PikeWork, mut s: &str) -> Option<Captures> {
    pike_captures_bytes(&((*p).prog), &((*p).alphabet), &mut (*w), (s).as_bytes(), 0)
}

// pkg/regex/pike.blood:388
pub fn captures_bytes(
    mut p: &Pike,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
) -> Option<Captures> {
    pike_captures_bytes(&((*p).prog), &((*p).alphabet), &mut (*w), d, from)
}

// pkg/regex/pike.blood:393
pub fn captures_all_bytes(mut p: &Pike, mut w: &mut PikeWork, mut d: &[u8]) -> Vec<Captures> {
    pike_prog_captures_all(&((*p).prog), &((*p).alphabet), &mut (*w), d, false)
}

// pkg/regex/pike.blood:399
pub fn pike_captures_all_bytes(mut m: &Matcher, mut d: &[u8]) -> Vec<Captures> {
    if (d.len() < (*m).prog.min_bytes) {
        return Vec::<Captures>::new();
    };
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    pike_prog_captures_all(&((*m).prog), &((*m).alphabet), &mut (w), d, false)
}

// pkg/regex/pike.blood:407
pub fn pike_captures_all_bytes_raw(mut m: &Matcher, mut d: &[u8]) -> Vec<Captures> {
    if (d.len() < (*m).prog.min_bytes) {
        return Vec::<Captures>::new();
    };
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    pike_prog_captures_all(&((*m).prog), &((*m).alphabet), &mut (w), d, true)
}

// pkg/regex/pike.blood:415
pub fn pike_find_all_bytes(mut m: &Matcher, mut d: &[u8]) -> Vec<Span> {
    if (d.len() < (*m).prog.min_bytes) {
        return Vec::<Span>::new();
    };
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    pike_find_all_first(&((*m).prog), &((*m).alphabet), &mut (w), d, false)
}

// pkg/regex/pike.blood:423
pub fn pike_find_all_bytes_raw(mut m: &Matcher, mut d: &[u8]) -> Vec<Span> {
    if (d.len() < (*m).prog.min_bytes) {
        return Vec::<Span>::new();
    };
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    pike_find_all_first(&((*m).prog), &((*m).alphabet), &mut (w), d, true)
}

// pkg/regex/pike.blood:430
pub fn find_first_bytes(
    mut p: &Pike,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    pike_find_first_bytes(&((*p).prog), &((*p).alphabet), &mut (*w), d, from)
}

// pkg/regex/pike.blood:435
pub fn find_all_first_bytes(mut p: &Pike, mut w: &mut PikeWork, mut d: &[u8]) -> Vec<Span> {
    pike_find_all_first(&((*p).prog), &((*p).alphabet), &mut (*w), d, false)
}
