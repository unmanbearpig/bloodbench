// Ported from pkg/regex/pcre.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre.blood:20
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MatchLimitExceeded {}

// pkg/regex/pcre.blood:23
pub const PCRE_STEP_BUDGET: usize = 10_000_000;

// pkg/regex/pcre.blood:29
pub const PCRE_INSN_BUDGET: usize = 33_554_432;

// pkg/regex/pcre.blood:35
pub const PCRE_MAX_TRAIL: usize = 2_097_152;

// pkg/regex/pcre.blood:44
pub const PCRE_SEARCH_STEP_BUDGET: usize = (PCRE_STEP_BUDGET * 4);

// pkg/regex/pcre.blood:49
pub const PCRE_SEARCH_STEP_PER_BYTE: usize = 64;

// pkg/regex/pcre.blood:54
pub const PCRE_SEARCH_INSN_BUDGET: usize = (PCRE_INSN_BUDGET * 4);

// pkg/regex/pcre.blood:58
pub const PCRE_SEARCH_INSN_PER_BYTE: usize = 64;

// pkg/regex/pcre.blood:61
pub const PCRE_UNIT_SHIFT: usize = 4;

// pkg/regex/pcre.blood:64
pub const PCRE_UNIT_STEP: usize = (1usize << PCRE_UNIT_SHIFT);

// pkg/regex/pcre.blood:67
pub const PCRE_UNIT_MASK: usize = (PCRE_UNIT_STEP - 1);

// pkg/regex/pcre.blood:70
pub const PCRE_BACK_LAZY: u32 = 0x8000_0000;

// pkg/regex/pcre.blood:75
pub const PCRE_BACK_ID: u32 = 0x7fff_ffff;

// pkg/regex/pcre.blood:78
pub const PCRE_MAX_REPEAT: usize = 65_535;

// pkg/regex/pcre.blood:81
pub const PCRE_MAX_DEPTH: usize = 250;

// pkg/regex/pcre.blood:85
pub const PCRE_MAX_AST_DEPTH: usize = 1024;

// pkg/regex/pcre.blood:88
pub const PCRE_MAX_NODES: usize = 16_384;

// pkg/regex/pcre.blood:91
pub const PCRE_MAX_OPS: usize = 32_768;

// pkg/regex/pcre.blood:94
pub const PCRE_MAX_LOOKBEHIND: usize = 256;

// pkg/regex/pcre.blood:98
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PcreAnchor {
    StartText,
    StartSearch,
    EndText,
    EndTextOptNl { crlf: bool },
    StartLine,
    EndLine,
    StartLineCrlf,
    EndLineCrlf,
}

// pkg/regex/pcre.blood:111
#[derive(Clone, Debug, PartialEq)]
pub struct PcreSet {
    pub ascii_lo: usize,
    pub ascii_hi: usize,
    pub wide: Vec<Chars>,
}

// pkg/regex/pcre.blood:119
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreLookArm {
    pub entry: u32,
    pub min_width: u16,
    pub max_width: u16,
}

// pkg/regex/pcre.blood:127
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreSub {
    pub kind: PcreLookKind,
    pub entry: u32,
    pub min_width: usize,
    pub max_width: usize,
    pub arms_off: u32,
    pub arms_len: u16,
    pub byte_units: bool,
}

// pkg/regex/pcre.blood:142
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PcreOp {
    Byte {
        b: u8,
    },
    Bytes {
        off: u32,
        len: u16,
    },
    Char {
        ch: u32,
    },
    Set {
        id: u32,
    },
    RepSet {
        set_id: u32,
        min: u32,
        max: u32,
        possessive: bool,
    },
    RepSetLazy {
        set_id: u32,
        min: u32,
        max: u32,
    },
    RepBytes {
        off: u32,
        len: u16,
        min: u32,
        max: u32,
        possessive: bool,
    },
    Anchor {
        kind: PcreAnchor,
    },
    WordBound {
        set_id: u32,
        negate: bool,
    },
    Jump {
        to: u32,
    },
    Split {
        first: u32,
        second: u32,
    },
    Save {
        slot: u16,
    },
    CapOpen {
        group: u16,
    },
    CapClose {
        group: u16,
    },
    LoopEnter {
        slot: u16,
    },
    LoopCheck {
        slot: u16,
        exit: u32,
    },
    AtomSave {
        slot: u16,
    },
    AtomCut {
        slot: u16,
    },
    Backref {
        group: u16,
        icase: bool,
        unicode: bool,
    },
    Look {
        sub_idx: u16,
    },
    LookAheadLit {
        off: u32,
        len: u16,
        positive: bool,
    },
    LookBehindLit {
        off: u32,
        len: u16,
        positive: bool,
    },
    LookAheadSet {
        set_id: u32,
        positive: bool,
    },
    LookBehindSet {
        set_id: u32,
        positive: bool,
    },
    Grapheme {
        unicode: bool,
    },
    MatchAtTarget,
    Match,
}

// pkg/regex/pcre.blood:178
#[derive(Clone, Debug, PartialEq)]
pub struct PcreCapAlias {
    pub name: String,
    pub idx: u32,
}

// pkg/regex/pcre.blood:184
#[derive(Clone, Debug, PartialEq)]
pub struct PcreMatcher {
    pub ops: Vec<PcreOp>,
    pub lit_pool: Vec<u8>,
    pub sets: Vec<PcreSet>,
    pub subs: Vec<PcreSub>,
    pub look_arms: Vec<PcreLookArm>,
    pub folds: Vec<Fold>,
    pub capture_names: Vec<String>,
    pub cap_aliases: Vec<PcreCapAlias>,
    pub captures: usize,
    pub active_captures: usize,
    pub loop_slots: usize,
    pub atom_slots: usize,
    pub lit_skip_pc: u32,
    pub lit_skip_bytes: usize,
    pub anchored: bool,
    pub anchored_search: bool,
    pub has_start_search: bool,
    pub has_reset_start: bool,
    pub is_linear: bool,
    pub unicode: bool,
    pub lit_covers_masks: bool,
    pub plan: PcrePlan,
}

// pkg/regex/pcre.blood:212
#[derive(Clone, Debug, PartialEq)]
pub struct PcreScratch {
    pub caps: Vec<Option<usize>>,
    pub open_caps: Vec<Option<usize>>,
    pub loops: Vec<Option<usize>>,
    pub trail: Vec<PcreTrail>,
    pub choices: Vec<PcreChoice>,
    pub atoms: Vec<u32>,
    pub look_starts: Vec<usize>,
    pub alt_first: usize,
    pub search_start: usize,
    pub steps: usize,
    pub insns: usize,
    pub total_steps: usize,
    pub total_insns: usize,
    pub step_ceiling: usize,
    pub insn_ceiling: usize,
    pub budget_hit: bool,
}

// pkg/regex/pcre.blood:241
pub fn PcreScratch_budget_exceeded(mut sc: &PcreScratch) -> bool {
    (*sc).budget_hit
}

// pkg/regex/pcre.blood:248
pub fn Parsed_allows_whole_buf(mut parsed: &Parsed) -> bool {
    for i in 0..((*parsed).parts).len() {
        match ((*parsed).parts)[i].clone() {
            Part::AtEnd
            | Part::AtStart
            | Part::LineStart { .. }
            | Part::LineEnd { .. }
            | Part::Not { .. }
            | Part::WordBound { .. } => return false,
            _ => (),
        };
    }
    true
}

// pkg/regex/pcre.blood:260
pub fn Parsed_allows_line_mode(mut parsed: &Parsed, mut crlf: bool) -> bool {
    for i in 0..((*parsed).parts).len() {
        match ((*parsed).parts)[i].clone() {
            Part::AtEnd
            | Part::AtStart
            | Part::LineStart { .. }
            | Part::LineEnd { .. }
            | Part::Not { .. } => return false,
            Part::Sym { set: set } => {
                let mut s: Set = ((*parsed).sets)[set].clone();
                if (pcre_raw_set_holds(&(s), 10) || (crlf && pcre_raw_set_holds(&(s), 13))) {
                    return false;
                };
            }
            _ => (),
        };
    }
    true
}

// pkg/regex/pcre.blood:278
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreOptions {
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_all: bool,
    pub crlf: bool,
    pub need_captures: bool,
}

// pkg/regex/pcre.blood:289
pub fn compile_pcre(mut pattern: &str) -> Result<PcreMatcher, Refused> {
    Ok({
        (compile_pcre_with(
            &(pattern),
            PcreOptions {
                case_insensitive: false,
                multi_line: false,
                dot_all: false,
                crlf: false,
                need_captures: true,
            },
        ))?
    })
}

// pkg/regex/pcre.blood:294
pub fn compile_pcre_with(mut pattern: &str, mut opts: PcreOptions) -> Result<PcreMatcher, Refused> {
    Ok({
        (pat_check_bytes(&(pattern), BudgetMode::Runtime))?;
        let mut p: Parser = pat_parser(&(pattern), true);
        p.budget = BudgetMode::Runtime;
        p.pcre_mode = true;
        p.flags.icase = opts.case_insensitive;
        p.flags.multiline = opts.multi_line;
        p.flags.dotall = opts.dot_all;
        let mut u: Unicode = empty_unicode();
        p.flags.crlf = opts.crlf;
        let mut ast = pcre_ast_new();
        let mut root = (pat_tree(&mut (p), &(u), &mut (ast)))?;
        ast.nodes = p.parts.clone();
        p.parts = Vec::<Part>::new();
        (pcre_validate_refs(&(p), &mut (ast)))?;
        if (pcre_node_cost(&(ast), root, 0) > PCRE_MAX_OPS) {
            return Err(Refused {
                from: 0,
                to: p.text.len(),
                why: "pattern exceeds the 32768 instruction budget".to_owned(),
            });
        };
        (pcre_compile_ast(&mut (p), &(u), ast.clone(), root, opts.need_captures))?
    })
}

// pkg/regex/pcre.blood:316
pub fn PcreMatcher_has_reset_start(mut m: &PcreMatcher) -> bool {
    (*m).has_reset_start
}

// pkg/regex/pcre.blood:322
pub fn PcreMatcher_allows_line_mode(mut m: &PcreMatcher, mut crlf: bool) -> bool {
    let mut lits: &[u8] = ((*m).lit_pool).as_slice();
    for i in 0..((*m).ops).len() {
        match ((*m).ops)[i] {
            PcreOp::Byte { b: b } => {
                if ((b == b'\n') || (crlf && (b == b'\r'))) {
                    return false;
                }
            }
            PcreOp::Bytes { off: off, len: len }
            | PcreOp::RepBytes {
                off: off, len: len, ..
            } => {
                let mut o: usize = (off as usize);
                let mut hi: usize = (o + (len as usize));
                for k in o..hi {
                    let mut b: u8 = (lits)[k];
                    if ((b == b'\n') || (crlf && (b == b'\r'))) {
                        return false;
                    };
                }
            }
            PcreOp::Char { ch: ch } => {
                if ((ch == 10u32) || (crlf && (ch == 13u32))) {
                    return false;
                }
            }
            PcreOp::Set { id: id } => {
                let mut s: PcreSet = ((*m).sets)[(id as usize)].clone();
                if (pcre_set_holds_ascii(&(s), 10u8) || (crlf && pcre_set_holds_ascii(&(s), 13u8)))
                {
                    return false;
                };
            }
            PcreOp::RepSet { set_id: set_id, .. } | PcreOp::RepSetLazy { set_id: set_id, .. } => {
                let mut s: PcreSet = ((*m).sets)[(set_id as usize)].clone();
                if (pcre_set_holds_ascii(&(s), 10u8) || (crlf && pcre_set_holds_ascii(&(s), 13u8)))
                {
                    return false;
                };
            }
            PcreOp::Anchor { .. }
            | PcreOp::Look { .. }
            | PcreOp::LookAheadLit { .. }
            | PcreOp::LookBehindLit { .. }
            | PcreOp::LookAheadSet { .. }
            | PcreOp::LookBehindSet { .. }
            | PcreOp::Backref { .. }
            | PcreOp::Grapheme { .. } => return false,
            _ => (),
        };
    }
    true
}

// pkg/regex/pcre.blood:353
pub fn pcre_ensure_slots(mut m: &PcreMatcher, mut sc: &mut PcreScratch) -> () {
    let mut groups = ((*m).active_captures + 1);
    if (((*sc).caps).len() < (groups * 2)) {
        (*sc).caps = vec![None; (groups * 2)];
    };
    if ((*m).active_captures > 0) && (((*sc).open_caps).len() < groups) {
        (*sc).open_caps = vec![None; groups];
    };
    if (((*sc).loops).len() < (*m).loop_slots) {
        (*sc).loops = vec![None; (*m).loop_slots];
    };
    if (((*sc).atoms).len() < (*m).atom_slots) {
        (*sc).atoms = vec![0u32; (*m).atom_slots];
    };
}

// pkg/regex/pcre.blood:363
#[inline]
pub fn pcre_cap_span(mut sc: &PcreScratch, mut group: usize) -> Option<Span> {
    let Some(lo) = (((*sc).caps)[(group * 2)]) else {
        return None;
    };
    let Some(hi) = (((*sc).caps)[((group * 2) + 1)]) else {
        return None;
    };
    Some(Span { lo: lo, hi: hi })
}

// pkg/regex/pcre.blood:369
pub fn pcre_scratch_new() -> PcreScratch {
    PcreScratch {
        caps: vec![],
        open_caps: vec![],
        loops: vec![],
        trail: vec![],
        choices: vec![],
        atoms: vec![],
        look_starts: vec![],
        alt_first: 0,
        search_start: 0,
        steps: 0,
        insns: 0,
        total_steps: 0,
        total_insns: 0,
        step_ceiling: PCRE_SEARCH_STEP_BUDGET,
        insn_ceiling: PCRE_SEARCH_INSN_BUDGET,
        budget_hit: false,
    }
}

// pkg/regex/pcre.blood:376
pub fn PcreMatcher_scratch(mut m: &PcreMatcher) -> PcreScratch {
    let mut sc = pcre_scratch_new();
    if !((*m).is_linear) {
        pcre_ensure_slots(&(*m), &mut (sc));
    };
    sc.clone()
}

// pkg/regex/pcre.blood:385
#[inline]
pub fn pcre_fold_attempt(mut sc: &mut PcreScratch) -> () {
    (*sc).total_steps += (*sc).steps;
    (*sc).total_insns += (*sc).insns;
    (*sc).steps = 0;
    (*sc).insns = 0;
}

// pkg/regex/pcre.blood:397
#[inline]
pub fn pcre_search_per_byte(mut base: usize, mut ops_len: usize) -> usize {
    pat_saturating_add(base, pat_saturating_mul(ops_len, 2))
}

// pkg/regex/pcre.blood:407
#[inline]
pub fn pcre_search_insn_ceiling(mut hay_len: usize, mut ops_len: usize) -> usize {
    pat_saturating_add(
        PCRE_SEARCH_INSN_BUDGET,
        pat_saturating_mul(
            hay_len,
            pcre_search_per_byte(PCRE_SEARCH_INSN_PER_BYTE, ops_len),
        ),
    )
}

// pkg/regex/pcre.blood:418
#[inline]
pub fn pcre_mark_budget_hit(mut sc: &mut PcreScratch) -> () {
    (*sc).budget_hit = true;
}

// pkg/regex/pcre.blood:426
#[inline]
pub fn pcre_clear_budget(mut sc: &mut PcreScratch, mut hay_len: usize, mut ops_len: usize) -> () {
    (*sc).budget_hit = false;
    (*sc).steps = 0;
    (*sc).insns = 0;
    (*sc).total_steps = 0;
    (*sc).total_insns = 0;
    (*sc).step_ceiling = pat_saturating_add(
        PCRE_SEARCH_STEP_BUDGET,
        pat_saturating_mul(
            hay_len,
            pcre_search_per_byte(PCRE_SEARCH_STEP_PER_BYTE, ops_len),
        ),
    );
    (*sc).insn_ceiling = pcre_search_insn_ceiling(hay_len, ops_len);
}

// pkg/regex/pcre.blood:443
#[inline]
pub fn pcre_next_attempt(mut sc: &mut PcreScratch) -> bool {
    pcre_fold_attempt(&mut (*sc));
    if (((*sc).total_steps >= (*sc).step_ceiling) || ((*sc).total_insns >= (*sc).insn_ceiling)) {
        (*sc).budget_hit = true;
        return false;
    };
    true
}

// pkg/regex/pcre.blood:453
pub fn PcreMatcher_capture_names(mut m: &PcreMatcher) -> &[String] {
    (&((*m).capture_names)[0..((*m).capture_names).len()])
}

// pkg/regex/pcre.blood:458
pub fn PcreMatcher_capture_index(mut m: &PcreMatcher, mut name: &str) -> Option<u32> {
    if ((*name).len() == 0) {
        return None;
    };
    for i in 0..((*m).cap_aliases).len() {
        if ((((*m).cap_aliases)[i]).name == name) {
            return Some((((*m).cap_aliases)[i]).idx);
        };
    }
    None
}

// pkg/regex/pcre.blood:469
pub fn PcreMatcher_is_match(mut m: &PcreMatcher, mut hay: &[u8]) -> bool {
    if (*m).is_linear {
        return matches!(pcre_search_linear(&(*m), hay, 0), LinearSearch::Hit { .. });
    };
    matches!(PcreMatcher_find_at(&(*m), hay, 0), Some(_))
}

// pkg/regex/pcre.blood:478
pub fn PcreMatcher_find(mut m: &PcreMatcher, mut hay: &[u8]) -> Option<Span> {
    PcreMatcher_find_at(&(*m), hay, 0)
}

// pkg/regex/pcre.blood:483
pub fn PcreMatcher_find_at_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
    mut sc: &mut PcreScratch,
) -> Option<Span> {
    pcre_clear_budget(&mut (*sc), hay.len(), ((*m).ops).len());
    if (at > hay.len()) {
        return None;
    };
    if (*m).anchored && (at > 0) {
        return None;
    };
    if (*m).is_linear {
        let mut out: LinearSearch = pcre_search_linear(&(*m), hay, at);
        if let LinearSearch::OverBudget = (out) {
            pcre_mark_budget_hit(&mut (*sc));
            return None;
        };
        if let LinearSearch::Hit { span: span } = (out) {
            return Some(span);
        };
        return None;
    };
    if pcre_search_into_scratch(&(*m), hay, at, &mut (*sc)) {
        pcre_cap_span(&(*sc), 0)
    } else {
        None
    }
}

// pkg/regex/pcre.blood:503
pub fn PcreMatcher_find_at(mut m: &PcreMatcher, mut hay: &[u8], mut at: usize) -> Option<Span> {
    if (at > hay.len()) {
        return None;
    };
    if (*m).anchored && (at > 0) {
        return None;
    };
    if (hay.len() < (*m).plan.min_line_bytes) {
        return None;
    };
    if (*m).is_linear {
        if let LinearSearch::Hit { span: span } = (pcre_search_linear(&(*m), hay, at)) {
            return Some(span);
        };
        return None;
    };
    let mut sc: PcreScratch = PcreMatcher_scratch(&(*m));
    if pcre_search_into_scratch(&(*m), hay, at, &mut (sc)) {
        pcre_cap_span(&(sc), 0)
    } else {
        None
    }
}

// pkg/regex/pcre.blood:517
pub fn PcreMatcher_has_multiline_match(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut drop_eof_after_nl: bool,
) -> bool {
    if (hay.len() < (*m).plan.min_line_bytes) {
        return false;
    };
    if (*m).is_linear {
        if let LinearSearch::Hit { span: span } = (pcre_search_linear(&(*m), hay, 0)) {
            let mut end_hi: usize = if (span.hi < span.lo) {
                span.lo
            } else {
                span.hi
            };
            return !(((span.lo == end_hi) && (span.lo == hay.len())) && drop_eof_after_nl);
        };
        return false;
    };
    let mut sc: PcreScratch = PcreMatcher_scratch(&(*m));
    if !(pcre_search_into_scratch(&(*m), hay, 0, &mut (sc))) {
        return false;
    };
    let Some(span) = (pcre_cap_span(&(sc), 0)) else {
        return false;
    };
    let mut hi: usize = if (span.hi < span.lo) {
        span.lo
    } else {
        span.hi
    };
    !(((span.lo == hi) && (span.lo == hay.len())) && drop_eof_after_nl)
}

// pkg/regex/pcre.blood:535
pub fn PcreMatcher_count_all(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut drop_eof_after_nl: bool,
) -> usize {
    if (hay.len() < (*m).plan.min_line_bytes) {
        return 0;
    };
    let mut sc = PcreMatcher_scratch(&(*m));
    pcre_count(&(*m), hay, drop_eof_after_nl, &mut (sc))
}

// pkg/regex/pcre.blood:541
pub fn pcre_find_continue(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
    mut sc: &mut PcreScratch,
) -> Option<Span> {
    if (at > hay.len()) {
        return None;
    };
    if (*m).anchored && (at > 0) {
        return None;
    };
    if (*m).is_linear {
        let mut out: LinearSearch = pcre_search_linear(&(*m), hay, at);
        if let LinearSearch::OverBudget = (out) {
            pcre_mark_budget_hit(&mut (*sc));
            return None;
        };
        if let LinearSearch::Hit { span: span } = (out) {
            return Some(span);
        };
        return None;
    };
    if !(pcre_next_attempt(&mut (*sc))) {
        return None;
    };
    if pcre_search_with_budget(&(*m), hay, at, &mut (*sc)) {
        pcre_cap_span(&(*sc), 0)
    } else {
        None
    }
}

// pkg/regex/pcre.blood:557
pub fn pcre_count(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut drop_eof_after_nl: bool,
    mut sc: &mut PcreScratch,
) -> usize {
    pcre_clear_budget(&mut (*sc), hay.len(), ((*m).ops).len());
    let mut count: usize = 0;
    let mut pos: usize = 0;
    let mut last_end: Option<usize> = None;
    while let Some(sp) = (pcre_find_continue(&(*m), hay, pos, &mut (*sc))) {
        if (sp.lo < sp.hi) {
            count += 1;
            last_end = Some(sp.hi);
            pos = sp.hi;
        } else {
            if (sp.lo == hay.len()) && drop_eof_after_nl {
                break;
            };
            if (last_end != Some(sp.lo)) {
                count += 1;
            };
            if (sp.lo == hay.len()) {
                break;
            };
            pos = (sp.lo + 1);
        };
    }
    count
}

// pkg/regex/pcre.blood:578
pub fn pcre_linear_caps(mut groups: usize, mut span: Span) -> Vec<Option<Span>> {
    let mut out: Vec<Option<Span>> = Vec::<Option<Span>>::with_capacity(groups);
    (out).push(Some(span));
    for _g in 1..groups {
        (out).push(None);
    }
    out.clone()
}

// pkg/regex/pcre.blood:587
pub fn PcreMatcher_captures_at_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
    mut sc: &mut PcreScratch,
) -> Option<Vec<Option<Span>>> {
    pcre_clear_budget(&mut (*sc), hay.len(), ((*m).ops).len());
    if (at > hay.len()) {
        return None;
    };
    if (*m).anchored && (at > 0) {
        return None;
    };
    if (hay.len() < (*m).plan.min_line_bytes) {
        return None;
    };
    let mut groups: usize = ((*m).captures + 1);
    if (*m).is_linear {
        let mut out: LinearSearch = pcre_search_linear(&(*m), hay, at);
        if let LinearSearch::OverBudget = (out) {
            pcre_mark_budget_hit(&mut (*sc));
            return None;
        };
        if let LinearSearch::Hit { span: span } = (out) {
            return Some(pcre_linear_caps(groups, span));
        };
        return None;
    };
    if !(pcre_search_into_scratch(&(*m), hay, at, &mut (*sc))) {
        return None;
    };
    let mut out: Vec<Option<Span>> = Vec::<Option<Span>>::with_capacity(groups);
    for g in 0..groups {
        if (g <= (*m).active_captures) {
            (out).push(pcre_cap_span(&(*sc), g));
        } else {
            (out).push(None);
        };
    }
    Some(out.clone())
}

// pkg/regex/pcre.blood:620
pub fn PcreMatcher_try_captures_at_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
    mut sc: &mut PcreScratch,
) -> Result<Option<Vec<Option<Span>>>, MatchLimitExceeded> {
    Ok({
        let mut hit = PcreMatcher_captures_at_scratch(&(*m), hay, at, &mut (*sc));
        if PcreScratch_budget_exceeded(&(*sc)) {
            return Err(MatchLimitExceeded {});
        };
        hit.clone()
    })
}

// pkg/regex/pcre.blood:629
pub fn PcreMatcher_try_captures_at(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
) -> Result<Option<Vec<Option<Span>>>, MatchLimitExceeded> {
    Ok({
        if (at > hay.len()) {
            return Ok(None);
        };
        if (*m).anchored && (at > 0) {
            return Ok(None);
        };
        if (hay.len() < (*m).plan.min_line_bytes) {
            return Ok(None);
        };
        if (*m).is_linear {
            let mut out: LinearSearch = pcre_search_linear(&(*m), hay, at);
            if let LinearSearch::OverBudget = (out) {
                return Err(MatchLimitExceeded {});
            };
            if let LinearSearch::Hit { span: span } = (out) {
                return Ok(Some(pcre_linear_caps(((*m).captures + 1), span)));
            };
            return Ok(None);
        };
        let mut sc: PcreScratch = PcreMatcher_scratch(&(*m));
        (PcreMatcher_try_captures_at_scratch(&(*m), hay, at, &mut (sc)))?
    })
}

// pkg/regex/pcre.blood:647
pub fn PcreMatcher_captures_at(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
) -> Option<Vec<Option<Span>>> {
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({ (PcreMatcher_try_captures_at(&(*m), hay, at))? })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => None,
    }
}

// pkg/regex/pcre.blood:652
pub fn PcreMatcher_try_is_match(
    mut m: &PcreMatcher,
    mut hay: &[u8],
) -> Result<bool, MatchLimitExceeded> {
    Ok({
        if (*m).is_linear {
            let mut out: LinearSearch = pcre_search_linear(&(*m), hay, 0);
            if let LinearSearch::OverBudget = (out) {
                return Err(MatchLimitExceeded {});
            };
            return Ok(matches!(out, LinearSearch::Hit { .. }));
        };
        matches!((PcreMatcher_try_find_at(&(*m), hay, 0))?, Some(_))
    })
}

// pkg/regex/pcre.blood:662
pub fn PcreMatcher_try_find(
    mut m: &PcreMatcher,
    mut hay: &[u8],
) -> Result<Option<Span>, MatchLimitExceeded> {
    Ok({ (PcreMatcher_try_find_at(&(*m), hay, 0))? })
}

// pkg/regex/pcre.blood:667
pub fn PcreMatcher_try_find_at_scratch(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
    mut sc: &mut PcreScratch,
) -> Result<Option<Span>, MatchLimitExceeded> {
    Ok({
        let mut hit = PcreMatcher_find_at_scratch(&(*m), hay, at, &mut (*sc));
        if PcreScratch_budget_exceeded(&(*sc)) {
            return Err(MatchLimitExceeded {});
        };
        hit
    })
}

// pkg/regex/pcre.blood:676
pub fn PcreMatcher_try_find_at(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut at: usize,
) -> Result<Option<Span>, MatchLimitExceeded> {
    Ok({
        if (at > hay.len()) {
            return Ok(None);
        };
        if (*m).anchored && (at > 0) {
            return Ok(None);
        };
        if (hay.len() < (*m).plan.min_line_bytes) {
            return Ok(None);
        };
        if (*m).is_linear {
            let mut out: LinearSearch = pcre_search_linear(&(*m), hay, at);
            if let LinearSearch::OverBudget = (out) {
                return Err(MatchLimitExceeded {});
            };
            if let LinearSearch::Hit { span: span } = (out) {
                return Ok(Some(span));
            };
            return Ok(None);
        };
        let mut sc: PcreScratch = PcreMatcher_scratch(&(*m));
        (PcreMatcher_try_find_at_scratch(&(*m), hay, at, &mut (sc)))?
    })
}

// pkg/regex/pcre.blood:691
pub fn PcreMatcher_try_has_multiline_match(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut drop_eof_after_nl: bool,
) -> Result<bool, MatchLimitExceeded> {
    Ok({
        if (hay.len() < (*m).plan.min_line_bytes) {
            return Ok(false);
        };
        if (*m).is_linear {
            let mut out: LinearSearch = pcre_search_linear(&(*m), hay, 0);
            if let LinearSearch::OverBudget = (out) {
                return Err(MatchLimitExceeded {});
            };
            if let LinearSearch::Hit { span: span } = (out) {
                let mut end_hi: usize = if (span.hi < span.lo) {
                    span.lo
                } else {
                    span.hi
                };
                return Ok(!(((span.lo == end_hi) && (span.lo == hay.len())) && drop_eof_after_nl));
            };
            return Ok(false);
        };
        let mut sc: PcreScratch = PcreMatcher_scratch(&(*m));
        if !(pcre_search_into_scratch(&(*m), hay, 0, &mut (sc))) {
            if PcreScratch_budget_exceeded(&(sc)) {
                return Err(MatchLimitExceeded {});
            };
            return Ok(false);
        };
        let Some(span) = (pcre_cap_span(&(sc), 0)) else {
            return Ok(false);
        };
        let mut hi: usize = if (span.hi < span.lo) {
            span.lo
        } else {
            span.hi
        };
        !(((span.lo == hi) && (span.lo == hay.len())) && drop_eof_after_nl)
    })
}

// pkg/regex/pcre.blood:715
pub fn PcreMatcher_try_count_all(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut drop_eof_after_nl: bool,
) -> Result<usize, MatchLimitExceeded> {
    Ok({
        if (hay.len() < (*m).plan.min_line_bytes) {
            return Ok(0);
        };
        let mut sc = PcreMatcher_scratch(&(*m));
        let mut count = pcre_count(&(*m), hay, drop_eof_after_nl, &mut (sc));
        if PcreScratch_budget_exceeded(&(sc)) {
            return Err(MatchLimitExceeded {});
        };
        count
    })
}
