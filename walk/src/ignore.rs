// Ported from pkg/walk/ignore.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/ignore.blood:13
pub const NO_SUB: usize = 18446744073709551615usize;

// pkg/walk/ignore.blood:16
pub const MAX_FAST_PAT: usize = 65535usize;

// pkg/walk/ignore.blood:19
pub const SCORE_SEQ_MASK: usize = 0x00ff_ffff_ffff_ffffusize;

// pkg/walk/ignore.blood:22
pub const FLAG_NEGATED: u8 = 1u8;

// pkg/walk/ignore.blood:23
pub const FLAG_DIR_ONLY: u8 = 2u8;

// pkg/walk/ignore.blood:24
pub const FLAG_EFF_ANCHORED: u8 = 4u8;

// pkg/walk/ignore.blood:25
pub const FLAG_IS_ANCESTOR: u8 = 8u8;

// pkg/walk/ignore.blood:26
pub const FLAG_IS_GIT_TIER: u8 = 16u8;

// pkg/walk/ignore.blood:27
pub const FLAG_HAS_FIRST_HINT: u8 = 32u8;

// pkg/walk/ignore.blood:28
pub const FLAG_EMPTY_BASE: u8 = 64u8;

// pkg/walk/ignore.blood:31
pub const MK_ALWAYS: u8 = 0u8;

// pkg/walk/ignore.blood:32
pub const MK_LEAF_SUFFIX: u8 = 1u8;

// pkg/walk/ignore.blood:33
pub const MK_LEAF_PREFIX: u8 = 2u8;

// pkg/walk/ignore.blood:34
pub const MK_LEAF_AFFIX: u8 = 3u8;

// pkg/walk/ignore.blood:35
pub const MK_LEAF_CONTAINS: u8 = 4u8;

// pkg/walk/ignore.blood:36
pub const MK_LEAF_GLOB: u8 = 5u8;

// pkg/walk/ignore.blood:37
pub const MK_PATH_LIT: u8 = 6u8;

// pkg/walk/ignore.blood:38
pub const MK_PATH_PREFIX: u8 = 7u8;

// pkg/walk/ignore.blood:39
pub const MK_GLOB: u8 = 8u8;

// pkg/walk/ignore.blood:40
pub const MK_PATH_CONTAINS: u8 = 9u8;

// pkg/walk/ignore.blood:45
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Tier {
    Global,
    Exclude,
    Gitignore,
    Ignore,
    Rgignore,
    FdIgnore,
}

// pkg/walk/ignore.blood:54
pub fn tier_rank(mut t: Tier) -> u8 {
    match t {
        Tier::Global => 0u8,
        Tier::Exclude => 1u8,
        Tier::Gitignore => 2u8,
        Tier::Ignore => 3u8,
        Tier::Rgignore => 4u8,
        Tier::FdIgnore => 5u8,
    }
}

// pkg/walk/ignore.blood:67
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BaseKind {
    UnderRoot,
    Ancestor,
}

// pkg/walk/ignore.blood:71
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Bucket {
    General,
    Exact,
    Ext,
}

// pkg/walk/ignore.blood:75
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub base: usize,
    pub pattern: String,
    pub negated: bool,
    pub dir_only: bool,
    pub anchored: bool,
    pub tier: u8,
}

// pkg/walk/ignore.blood:87
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RuleMeta {
    pub score: usize,
    pub base: usize,
    pub flags: u8,
    pub match_kind: u8,
    pub hint: u8,
    pub bucket: Bucket,
    pub key_off: u16,
    pub key_len: u16,
    pub p_off: u16,
    pub p_len: u16,
    pub s_off: u16,
    pub s_len: u16,
}

// pkg/walk/ignore.blood:104
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FilterSnap {
    pub at_rule: usize,
    pub exact_b0: usize,
    pub exact_b1: usize,
    pub ext_b0: usize,
    pub ext_b1: usize,
    pub max_ext_score: usize,
    pub max_gen_score: usize,
    pub max_tier: u8,
}

// pkg/walk/ignore.blood:107
#[derive(Clone, Debug, PartialEq)]
pub struct HintBucket {
    pub hints: Vec<u8>,
    pub idxs: Vec<u32>,
}

// pkg/walk/ignore.blood:110
#[derive(Clone, Debug, PartialEq)]
pub struct MaskBucket {
    pub masks: Vec<u32>,
    pub idxs: Vec<u32>,
}

// pkg/walk/ignore.blood:112
pub fn trunc_rule_idxs(mut idxs: &mut Vec<u32>, mut at_rule: usize) -> usize {
    let mut n: usize = (*idxs).len();
    while (n > 0usize) && (((*idxs)[(n - 1usize)] as usize) >= at_rule) {
        n -= 1usize;
    }
    (*idxs).truncate(n);
    n
}

// pkg/walk/ignore.blood:120
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RulePlan {
    pub bucket: Bucket,
    pub match_kind: u8,
    pub eff_anchored: bool,
    pub has_first_hint: bool,
    pub hint: u8,
    pub key_off: u16,
    pub key_len: u16,
    pub p_off: u16,
    pub p_len: u16,
    pub s_off: u16,
    pub s_len: u16,
}

// pkg/walk/ignore.blood:137
#[derive(Clone, Debug, PartialEq)]
pub struct RawRule {
    pub base: usize,
    pub pattern: Bytes,
    pub negated: bool,
    pub dir_only: bool,
    pub anchored: bool,
    pub score: usize,
    pub is_anc: bool,
    pub is_git: bool,
}

// pkg/walk/ignore.blood:148
#[derive(Clone, Debug, PartialEq)]
pub struct Ignore {
    pub bases: Vec<Bytes>,
    pub rules: Vec<Rule>,
    pub raw_rules: Vec<RawRule>,
    pub is_ancestor: Vec<bool>,
    pub git_floor: usize,
    pub exact: HashMap<String, usize>,
    pub ext: HashMap<String, usize>,
    pub prev_rule: Vec<usize>,
    pub meta: Vec<RuleMeta>,
    pub general: Vec<usize>,
    pub case_mode: CaseMode,
    pub exact_files: usize,
    pub ext_files: usize,
    pub general_files: usize,
    pub exact_b0: usize,
    pub exact_b1: usize,
    pub ext_b0: usize,
    pub ext_b1: usize,
    pub max_ext_score: usize,
    pub max_gen_score: usize,
    pub max_tier: u8,
    pub gen_fb: HintBucket,
    pub gen_lb: HintBucket,
    pub gen_pf: HintBucket,
    pub gen_nc: MaskBucket,
    pub gen_pc: MaskBucket,
    pub gen_rest: Vec<u32>,
    pub snaps: Vec<FilterSnap>,
}

// pkg/walk/ignore.blood:186
pub fn Ignore_empty() -> Ignore {
    Ignore {
        bases: Vec::<Bytes>::new(),
        rules: Vec::<Rule>::new(),
        raw_rules: Vec::<RawRule>::new(),
        is_ancestor: Vec::<bool>::new(),
        git_floor: 0usize,
        exact: HashMap::new(),
        ext: HashMap::new(),
        prev_rule: Vec::<usize>::new(),
        meta: Vec::<RuleMeta>::new(),
        general: Vec::<usize>::new(),
        case_mode: CaseMode::Sensitive,
        exact_files: 0usize,
        ext_files: 0usize,
        general_files: 0usize,
        exact_b0: 0usize,
        exact_b1: 0usize,
        ext_b0: 0usize,
        ext_b1: 0usize,
        max_ext_score: 0usize,
        max_gen_score: 0usize,
        max_tier: 0u8,
        gen_fb: HintBucket {
            hints: vec![],
            idxs: vec![],
        },
        gen_lb: HintBucket {
            hints: vec![],
            idxs: vec![],
        },
        gen_pf: HintBucket {
            hints: vec![],
            idxs: vec![],
        },
        gen_nc: MaskBucket {
            masks: vec![],
            idxs: vec![],
        },
        gen_pc: MaskBucket {
            masks: vec![],
            idxs: vec![],
        },
        gen_rest: vec![],
        snaps: Vec::<FilterSnap>::new(),
    }
}

// pkg/walk/ignore.blood:202
#[inline]
pub fn Ignore_total_rules(mut ig: &Ignore) -> usize {
    (((*ig).rules).len() + ((*ig).raw_rules).len())
}

// pkg/walk/ignore.blood:208
#[inline]
pub fn Ignore_has_any_rules(mut ig: &Ignore) -> bool {
    ((((*ig).rules).len() > 0usize) || (((*ig).raw_rules).len() > 0usize))
}

// pkg/walk/ignore.blood:214
pub fn Ignore_set_fold(mut ig: &mut Ignore, mut case_mode: CaseMode) -> () {
    if Ignore_has_any_rules(&(*ig)) {
        return ();
    };
    (*ig).case_mode = case_mode;
}

// pkg/walk/ignore.blood:221
#[inline]
pub fn Ignore_is_fold(mut ig: &Ignore) -> bool {
    matches!((*ig).case_mode, CaseMode::Insensitive)
}

// pkg/walk/ignore.blood:224
pub fn Ignore_rebuild_filters(mut ig: &mut Ignore) -> () {
    (*ig).exact_b0 = 0usize;
    (*ig).exact_b1 = 0usize;
    (*ig).ext_b0 = 0usize;
    (*ig).ext_b1 = 0usize;
    (*ig).max_ext_score = 0usize;
    (*ig).max_gen_score = 0usize;
    (*ig).max_tier = 0u8;
    for i in 0..((*ig).meta).len() {
        let mut m: RuleMeta = ((*ig).meta)[i];
        let mut tr: u8 = ((m.score >> 56usize) as u8);
        if (tr > (*ig).max_tier) {
            (*ig).max_tier = tr;
        };
        match m.bucket {
            Bucket::Exact => {
                let mut klo: usize = (m.key_off as usize);
                let (b0, b1) = bloom_bits(
                    ((((*ig).rules)[i]).pattern).as_bytes(),
                    klo,
                    (klo + (m.key_len as usize)),
                    (*ig).case_mode,
                );
                (*ig).exact_b0 = ((*ig).exact_b0 | b0);
                (*ig).exact_b1 = ((*ig).exact_b1 | b1);
            }
            Bucket::Ext => {
                let mut klo: usize = (m.key_off as usize);
                let (b0, b1) = bloom_bits(
                    ((((*ig).rules)[i]).pattern).as_bytes(),
                    klo,
                    (klo + (m.key_len as usize)),
                    (*ig).case_mode,
                );
                (*ig).ext_b0 = ((*ig).ext_b0 | b0);
                (*ig).ext_b1 = ((*ig).ext_b1 | b1);
                if (m.score > (*ig).max_ext_score) {
                    (*ig).max_ext_score = m.score;
                };
            }
            Bucket::General => {
                if (m.score > (*ig).max_gen_score) {
                    (*ig).max_gen_score = m.score;
                }
            }
        };
    }
    for r in ((*ig).raw_rules).iter().cloned() {
        let mut tr: u8 = ((r.score >> 56usize) as u8);
        if (tr > (*ig).max_tier) {
            (*ig).max_tier = tr;
        };
    }
}

// pkg/walk/ignore.blood:251
#[inline]
pub fn Ignore_mark(mut ig: &Ignore) -> (usize, usize) {
    (((*ig).bases).len(), ((*ig).rules).len())
}

// pkg/walk/ignore.blood:254
pub fn Ignore_rewind(mut ig: &mut Ignore, mut mark: (usize, usize)) -> () {
    let (at_base, at_rule) = mark;
    if (at_base == ((*ig).bases).len()) && (at_rule == ((*ig).rules).len()) {
        return ();
    };
    let mut i: usize = ((*ig).rules).len();
    let mut restored_filters: bool = false;
    if (at_base == 0usize) && (at_rule == 0usize) {
        (*ig).exact_b0 = 0usize;
        (*ig).exact_b1 = 0usize;
        (*ig).ext_b0 = 0usize;
        (*ig).ext_b1 = 0usize;
        (*ig).max_ext_score = 0usize;
        (*ig).max_gen_score = 0usize;
        (*ig).max_tier = 0u8;
        restored_filters = true;
    } else if (at_base < ((*ig).snaps).len()) && ((((*ig).snaps)[at_base]).at_rule == at_rule) {
        let mut sn: FilterSnap = ((*ig).snaps)[at_base];
        (*ig).exact_b0 = sn.exact_b0;
        (*ig).exact_b1 = sn.exact_b1;
        (*ig).ext_b0 = sn.ext_b0;
        (*ig).ext_b1 = sn.ext_b1;
        (*ig).max_ext_score = sn.max_ext_score;
        (*ig).max_gen_score = sn.max_gen_score;
        (*ig).max_tier = sn.max_tier;
        restored_filters = true;
    };
    let mut popped_gen: bool = false;
    if (at_rule == 0usize) && (i > 64usize) {
        if (((*ig).exact).len() > 0usize) {
            ((*ig).exact).clear();
        };
        if (((*ig).ext).len() > 0usize) {
            ((*ig).ext).clear();
        };
        popped_gen = (((*ig).general).len() > 0usize);
        ((*ig).general).truncate(0usize);
        (*ig).exact_files = 0usize;
        (*ig).ext_files = 0usize;
        (*ig).general_files = 0usize;
    } else {
        while (i > at_rule) {
            i = (i - 1usize);
            let mut m: RuleMeta = ((*ig).meta)[i];
            let mut prev: usize = ((*ig).prev_rule)[i];
            let mut is_file_rule: bool = ((m.flags & FLAG_DIR_ONLY) == 0u8);
            match m.bucket {
                Bucket::Exact => {
                    let mut klo: usize = (m.key_off as usize);
                    bucket_pop_fold(
                        &mut ((*ig).exact),
                        &((((*ig).rules)[i]).pattern),
                        klo,
                        (klo + (m.key_len as usize)),
                        (*ig).case_mode,
                        prev,
                    );
                    if is_file_rule {
                        (*ig).exact_files = ((*ig).exact_files - 1usize);
                    };
                }
                Bucket::Ext => {
                    let mut klo: usize = (m.key_off as usize);
                    bucket_pop_fold(
                        &mut ((*ig).ext),
                        &((((*ig).rules)[i]).pattern),
                        klo,
                        (klo + (m.key_len as usize)),
                        (*ig).case_mode,
                        prev,
                    );
                    if is_file_rule {
                        (*ig).ext_files = ((*ig).ext_files - 1usize);
                    };
                }
                Bucket::General => {
                    ((*ig).general).truncate((((*ig).general).len() - 1usize));
                    if is_file_rule {
                        (*ig).general_files = ((*ig).general_files - 1usize);
                    };
                    popped_gen = true;
                }
            };
        }
    };
    if popped_gen {
        ((*ig).gen_fb.hints).truncate(trunc_rule_idxs(&mut ((*ig).gen_fb.idxs), at_rule));
        ((*ig).gen_lb.hints).truncate(trunc_rule_idxs(&mut ((*ig).gen_lb.idxs), at_rule));
        ((*ig).gen_pf.hints).truncate(trunc_rule_idxs(&mut ((*ig).gen_pf.idxs), at_rule));
        ((*ig).gen_nc.masks).truncate(trunc_rule_idxs(&mut ((*ig).gen_nc.idxs), at_rule));
        ((*ig).gen_pc.masks).truncate(trunc_rule_idxs(&mut ((*ig).gen_pc.idxs), at_rule));
        let _ = trunc_rule_idxs(&mut ((*ig).gen_rest), at_rule);
    };
    let mut rlen: usize = ((*ig).raw_rules).len();
    while (rlen > 0usize) && ((((*ig).raw_rules)[(rlen - 1usize)]).base >= at_base) {
        rlen = (rlen - 1usize);
    }
    ((*ig).raw_rules).truncate(rlen);
    ((*ig).bases).truncate(at_base);
    ((*ig).is_ancestor).truncate(at_base);
    ((*ig).snaps).truncate(at_base);
    ((*ig).rules).truncate(at_rule);
    ((*ig).prev_rule).truncate(at_rule);
    ((*ig).meta).truncate(at_rule);
    if !(restored_filters) {
        Ignore_rebuild_filters(&mut (*ig));
    };
    let mut total: usize = Ignore_total_rules(&(*ig));
    if ((*ig).git_floor > total) {
        (*ig).git_floor = total;
    };
}

// pkg/walk/ignore.blood:325
pub fn Ignore_enter_repo(mut ig: &mut Ignore) -> usize {
    let mut prev: usize = (*ig).git_floor;
    (*ig).git_floor = Ignore_total_rules(&(*ig));
    prev
}

// pkg/walk/ignore.blood:332
#[inline]
pub fn Ignore_peek_repo(mut ig: &Ignore) -> usize {
    (*ig).git_floor
}

// pkg/walk/ignore.blood:335
#[inline]
pub fn Ignore_restore_repo(mut ig: &mut Ignore, mut prev: usize) -> () {
    let mut total: usize = Ignore_total_rules(&(*ig));
    (*ig).git_floor = if (prev <= total) { prev } else { total };
}
