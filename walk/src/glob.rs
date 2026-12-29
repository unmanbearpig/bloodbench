// Ported from pkg/walk/glob.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/glob.blood:13
pub const MAX_BRACE_VARIANTS: usize = 256;

// pkg/walk/glob.blood:18
pub const MAX_BRACE_BYTES: usize = 65_536;

// pkg/walk/glob.blood:21
pub const MAX_BRACE_PASSES: usize = 32;

// pkg/walk/glob.blood:25
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ClassStep {
    Literal,
    Matched { next: usize },
    NoMatch,
}

// pkg/walk/glob.blood:41
#[derive(Clone, Debug)]
pub struct Glob {
    pub pattern: String,
    pub negated: bool,
    pub dir_only: bool,
    pub anchored: bool,
    pub case_insensitive: bool,
    pub brace_pattern: String,
    pub brace_variants: Vec<String>,
}

// pkg/walk/glob.blood:55
#[inline]
pub fn Glob_eq(mut a: &Glob, mut b: &Glob) -> bool {
    ((((((*a).pattern == (*b).pattern) && ((*a).negated == (*b).negated))
        && ((*a).dir_only == (*b).dir_only))
        && ((*a).anchored == (*b).anchored))
        && ((*a).case_insensitive == (*b).case_insensitive))
}

// pkg/walk/glob.blood:62
pub fn Glob_show(mut x: &Glob, mut s: &mut String) -> () {
    (s).push_str("Glob { pattern: ");
    (s).push_str(&((*x).pattern));
    (s).push_str(", negated: ");
    (s).push_str(
        &(if (*x).negated {
            "true".to_owned()
        } else {
            "false".to_owned()
        }),
    );
    (s).push_str(", dir_only: ");
    (s).push_str(
        &(if (*x).dir_only {
            "true".to_owned()
        } else {
            "false".to_owned()
        }),
    );
    (s).push_str(", anchored: ");
    (s).push_str(
        &(if (*x).anchored {
            "true".to_owned()
        } else {
            "false".to_owned()
        }),
    );
    (s).push_str(", case_insensitive: ");
    (s).push_str(
        &(if (*x).case_insensitive {
            "true".to_owned()
        } else {
            "false".to_owned()
        }),
    );
    (s).push_str(" }");
}

// pkg/walk/glob.blood:78
pub fn parse_glob_with_case(mut text: &str, mut case_insensitive: bool) -> Glob {
    let mut lo: usize = 0usize;
    let mut hi: usize = (*text).len();
    let mut negated: bool = ((hi > lo) && ((text).as_bytes()[lo] == b'!'));
    if negated {
        lo = (lo + 1usize);
    };
    let mut dir_only: bool = false;
    if (hi > lo) && ((text).as_bytes()[(hi - 1usize)] == b'/') {
        dir_only = true;
        hi = (hi - 1usize);
    };
    let mut lead: bool = ((hi > lo) && ((text).as_bytes()[lo] == b'/'));
    let mut has_brace: bool = has_byte_range((text).as_bytes(), lo, hi, 123u8);
    if lead && !(has_brace) {
        lo = (lo + 1usize);
    };
    let mut anchored: bool = (lead || has_byte_range((text).as_bytes(), lo, hi, 47u8));
    let mut pattern: String = (&(text)[lo..hi]).to_owned();
    let mut has_brace_cache: bool = has_brace;
    let mut brace_pattern: String = if has_brace_cache {
        (pattern).to_owned()
    } else {
        "".to_owned()
    };
    let mut brace_variants: Vec<String> = if has_brace_cache {
        expand_braces(&(pattern))
    } else {
        Vec::<String>::new()
    };
    Glob {
        pattern: pattern.to_owned(),
        negated: negated,
        dir_only: dir_only,
        anchored: anchored,
        case_insensitive: case_insensitive,
        brace_pattern: brace_pattern.to_owned(),
        brace_variants: brace_variants.clone(),
    }
}

// pkg/walk/glob.blood:99
pub fn Glob_parse(mut text: &str) -> Glob {
    parse_glob_with_case(text, false)
}

// pkg/walk/glob.blood:102
pub fn Glob_parse_case_insensitive(mut text: &str) -> Glob {
    parse_glob_with_case(text, true)
}

// pkg/walk/glob.blood:105
pub fn Glob_matches(mut g: &Glob, mut rel: &str, mut kind: EntryKind) -> bool {
    match_glob_with_leaf(&(*g), rel, leaf_start(rel, 0usize), kind)
}

// pkg/walk/glob.blood:111
pub fn match_glob_with_leaf(
    mut g: &Glob,
    mut rel: &str,
    mut leaf: usize,
    mut kind: EntryKind,
) -> bool {
    let pat = &g.pattern;
    if ((pat.len() == 0usize) || ((*g).dir_only && !(matches!(kind, EntryKind::Dir)))) {
        return false;
    };
    let mut case_mode: CaseMode = if (*g).case_insensitive {
        CaseMode::Insensitive
    } else {
        CaseMode::Sensitive
    };
    if (*g).anchored {
        if has_byte_from((pat).as_bytes(), 0usize, 123u8) {
            return glob_match_braces(
                &(*g),
                &(pat),
                (*g).dir_only,
                (rel).as_bytes(),
                leaf,
                kind,
                case_mode,
            );
        };
        glob_at_impl(&(pat), 0usize, (rel).as_bytes(), 0usize, case_mode, false)
    } else {
        glob_at_impl_cached(
            &(pat),
            0usize,
            (rel).as_bytes(),
            leaf,
            case_mode,
            true,
            &((*g).brace_pattern),
            &(((*g).brace_variants).as_slice()),
        )
    }
}

// pkg/walk/glob.blood:128
pub fn excluded(mut globs: &Vec<Glob>, mut rel: &str, mut kind: EntryKind) -> bool {
    let mut n: usize = (*globs).len();
    if (n == 0usize) {
        return false;
    };
    let mut leaf: usize = leaf_start(rel, 0usize);
    let mut i: usize = n;
    while (i > 0usize) {
        i = (i - 1usize);
        if match_glob_with_leaf(&((*globs)[i]), rel, leaf, kind) {
            return !(((*globs)[i]).negated);
        };
    }
    false
}

// pkg/walk/glob.blood:145
#[derive(Clone, Debug, PartialEq)]
pub struct EntryScratch {
    pub buf: Bytes,
    pub ready: bool,
    pub anc_buf: Bytes,
}

// pkg/walk/glob.blood:152
pub fn EntryScratch_new() -> EntryScratch {
    EntryScratch {
        buf: Vec::<u8>::new(),
        ready: false,
        anc_buf: Vec::<u8>::new(),
    }
}

// pkg/walk/glob.blood:157
#[inline]
pub fn EntryScratch_reset(mut s: &mut EntryScratch) -> () {
    (*s).ready = false;
}

// pkg/walk/glob.blood:166
#[inline]
pub fn match_glob_entry_in(
    mut flavor: std_path_PathFlavor,
    mut g: &Glob,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> bool {
    if (*g).dir_only && !(matches!(kind, EntryKind::Dir)) {
        return false;
    };
    let pat = &g.pattern;
    if (pat.len() == 0usize) {
        return false;
    };
    let mut case_mode: CaseMode = if (*g).case_insensitive {
        CaseMode::Insensitive
    } else {
        CaseMode::Sensitive
    };
    if (*g).anchored && has_byte_from((pat).as_bytes(), 0usize, 123u8) {
        if (parent_rel.len() == 0usize) {
            return glob_match_braces(&(*g), &(pat), (*g).dir_only, name, 0usize, kind, case_mode);
        };
        if !((*scratch).ready) {
            fill_joined_rel_in(flavor, &mut ((*scratch).buf), parent_rel, name);
            (*scratch).ready = true;
        };
        return glob_match_braces(
            &(*g),
            &(pat),
            (*g).dir_only,
            &(((*scratch).buf).as_slice()),
            (parent_rel.len() + 1usize),
            kind,
            case_mode,
        );
    };
    let mut pn: usize = pat.len();
    if (!((*g).anchored) || (parent_rel.len() == 0usize)) {
        return glob_at_impl_cached(
            &(pat),
            0usize,
            name,
            0usize,
            case_mode,
            true,
            &((*g).brace_pattern),
            &(((*g).brace_variants).as_slice()),
        );
    };
    let mut gs: usize = strip_globstar_prefix(&(pat));
    let mut trail_gs: bool = ((((pn >= 4usize) && ((pat).as_bytes()[(pn - 3usize)] == b'/'))
        && ((pat).as_bytes()[(pn - 2usize)] == 42u8))
        && ((pat).as_bytes()[(pn - 1usize)] == 42u8));
    if (gs > 0usize) && !(has_byte_range((pat).as_bytes(), gs, pn, 47u8)) {
        return leaf_seg_fast(
            (pat).as_bytes(),
            gs,
            pn,
            name,
            0usize,
            name.len(),
            case_mode,
        );
    };
    if trail_gs
        && (gs > 0usize)
        && (pn >= (gs + 4usize))
        && ((pat).as_bytes()[gs] != b'/')
        && ((pat).as_bytes()[(pn - 4usize)] != b'/')
        && is_path_lit_range((pat).as_bytes(), gs, (pn - 3usize))
    {
        return has_seg_seq_in(
            flavor,
            parent_rel,
            0usize,
            parent_rel.len(),
            (pat).as_bytes(),
            gs,
            ((pn - 3usize) - gs),
            (pat).as_bytes()[(pn - 4usize)],
            case_mode,
        );
    };
    if trail_gs && (gs == 0usize) && is_path_lit_range((pat).as_bytes(), 0usize, (pn - 3usize)) {
        let mut plen: usize = (pn - 3usize);
        return (((plen == parent_rel.len())
            || ((plen < parent_rel.len()) && std_path_is_sep_in(flavor, (parent_rel)[plen])))
            && path_bytes_eq_in(
                flavor,
                (pat).as_bytes(),
                0usize,
                parent_rel,
                0usize,
                plen,
                case_mode,
            ));
    };
    if !((*scratch).ready) {
        fill_joined_rel_in(flavor, &mut ((*scratch).buf), parent_rel, name);
        (*scratch).ready = true;
    };
    glob_at_plain(
        (pat).as_bytes(),
        0usize,
        &(((*scratch).buf).as_slice()),
        0usize,
        case_mode,
    )
}

// pkg/walk/glob.blood:210
pub fn excluded_bytes_in(
    mut flavor: std_path_PathFlavor,
    mut globs: &Vec<Glob>,
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut Bytes,
) -> bool {
    let mut es: EntryScratch = EntryScratch {
        buf: std::mem::take(scratch),
        ready: false,
        anc_buf: Vec::<u8>::new(),
    };
    let mut hit: bool = match exclude_verdict_entry_in(
        flavor,
        &((*globs).as_slice()),
        parent_rel,
        leaf,
        kind,
        &mut (es),
    ) {
        Some(value) => value,
        None => false,
    };
    *scratch = es.buf;
    hit
}

// pkg/walk/glob.blood:224
pub fn excluded_bytes(
    mut globs: &Vec<Glob>,
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut Bytes,
) -> bool {
    excluded_bytes_in(
        std_path_host_flavor(),
        &(*globs),
        parent_rel,
        leaf,
        kind,
        &mut (*scratch),
    )
}

// pkg/walk/glob.blood:232
#[inline]
pub fn glob_entry_quick_reject(
    mut g: &Glob,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut is_dir: bool,
) -> bool {
    if (*g).dir_only && !(is_dir) {
        return true;
    };
    let pat = &g.pattern;
    let mut pn: usize = pat.len();
    if (pn == 0usize) {
        return true;
    };
    if (*g).case_insensitive {
        return false;
    };
    let mut lb: u8 = (pat).as_bytes()[(pn - 1usize)];
    if (lb != 42u8) && (lb != 63u8) && (lb != 93u8) && (lb != 92u8) && (lb != 47u8) && (lb != 125u8)
    {
        if ((name.len() == 0usize) || ((name)[(name.len() - 1usize)] != lb)) {
            return true;
        };
    };
    let mut fb: u8 = (pat).as_bytes()[0usize];
    if (fb != 42u8) && (fb != 63u8) && (fb != 91u8) && (fb != 92u8) && (fb != 47u8) && (fb != 123u8)
    {
        if (*g).anchored && (parent_rel.len() > 0usize) {
            return (((parent_rel)[0usize] != fb)
                && !(((name.len() > 0usize) && ((name)[0usize] == fb))
                    && has_byte_from((pat).as_bytes(), 1usize, 123u8)));
        };
        return ((name.len() == 0usize) || ((name)[0usize] != fb));
    };
    false
}

// pkg/walk/glob.blood:253
pub fn exclude_verdict_entry_in(
    mut flavor: std_path_PathFlavor,
    mut globs: &[Glob],
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> Option<bool> {
    let mut is_dir: bool = matches!(kind, EntryKind::Dir);
    let mut i: usize = globs.len();
    while (i > 0usize) {
        i = (i - 1usize);
        let g = &globs[i];
        if !(glob_entry_quick_reject(&(g), parent_rel, name, is_dir))
            && match_glob_entry_in(flavor, &(g), parent_rel, name, kind, &mut (*scratch))
        {
            return Some(!(g.negated));
        };
    }
    None
}

// pkg/walk/glob.blood:270
pub fn exclude_verdict_entry(
    mut globs: &[Glob],
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> Option<bool> {
    exclude_verdict_entry_in(
        std_path_host_flavor(),
        &(globs),
        parent_rel,
        name,
        kind,
        &mut (*scratch),
    )
}

// pkg/walk/glob.blood:277
pub fn has_positive_glob(mut globs: &[Glob]) -> bool {
    for i in 0..globs.len() {
        if ((((globs)[i]).pattern).len() > 0usize) && !(((globs)[i]).negated) {
            return true;
        };
    }
    false
}

// pkg/walk/glob.blood:286
pub fn allowed_entry_in(
    mut flavor: std_path_PathFlavor,
    mut globs: &[Glob],
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> bool {
    let mut is_dir: bool = matches!(kind, EntryKind::Dir);
    let mut has_pos: bool = false;
    let mut i: usize = globs.len();
    while (i > 0usize) {
        i = (i - 1usize);
        let g = &globs[i];
        if (g.pattern.len() == 0usize) {
            continue;
        };
        let mut neg: bool = g.negated;
        if !(neg) {
            has_pos = true;
        };
        if !(glob_entry_quick_reject(&(g), parent_rel, name, is_dir))
            && match_glob_entry_in(flavor, &(g), parent_rel, name, kind, &mut (*scratch))
        {
            return !(neg);
        };
    }
    !(has_pos)
}

// pkg/walk/glob.blood:307
pub fn allowed_entry(
    mut globs: &[Glob],
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> bool {
    allowed_entry_in(
        std_path_host_flavor(),
        &(globs),
        parent_rel,
        name,
        kind,
        &mut (*scratch),
    )
}

// pkg/walk/glob.blood:316
pub fn fill_joined_rel_in(
    mut flavor: std_path_PathFlavor,
    mut scratch: &mut Bytes,
    mut parent_rel: &[u8],
    mut name: &[u8],
) -> () {
    let mut need: usize = ((parent_rel.len() + 1usize) + name.len());
    (*scratch).clear();
    if ((*scratch).capacity() < need) {
        let mut cap: usize = if (need > 256usize) { need } else { 256usize };
        (*scratch).reserve(cap);
    };
    if (matches!(flavor, std_path_PathFlavor::Windows)) && has_byte_from(parent_rel, 0usize, 92u8) {
        for i in 0..parent_rel.len() {
            let mut b: u8 = (parent_rel)[i];
            (*scratch).push(if (b == b'\\') { 47u8 } else { b });
        }
    } else {
        (*scratch).extend_from_slice(parent_rel);
    };
    (*scratch).push(47u8);
    (*scratch).extend_from_slice(name);
}

// pkg/walk/glob.blood:340
pub fn allowed(mut globs: &Vec<Glob>, mut rel: &str, mut kind: EntryKind) -> bool {
    let mut n: usize = (*globs).len();
    if (n == 0usize) {
        return true;
    };
    let mut leaf: usize = leaf_start(rel, 0usize);
    let mut has_pos: bool = false;
    let mut i: usize = n;
    while (i > 0usize) {
        i = (i - 1usize);
        let mut pat: String = ((*globs)[i]).pattern.clone();
        if (pat.len() == 0usize) {
            continue;
        };
        let mut neg: bool = ((*globs)[i]).negated;
        if !(neg) {
            has_pos = true;
        };
        if match_glob_with_leaf(&((*globs)[i]), rel, leaf, kind) {
            return !(neg);
        };
    }
    !(has_pos)
}

// pkg/walk/glob.blood:361
pub fn glob_at(
    mut pat: &str,
    mut pi: usize,
    mut text: &str,
    mut ti: usize,
    mut case_mode: CaseMode,
) -> bool {
    if ((pi > (*pat).len()) || (ti > (*text).len())) {
        return false;
    };
    glob_at_impl(pat, pi, (text).as_bytes(), ti, case_mode, false)
}

// pkg/walk/glob.blood:370
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct GlobOptions {
    pub case_insensitive: bool,
    pub cross_separator: bool,
}

// pkg/walk/glob.blood:382
pub fn GlobOptions_default() -> GlobOptions {
    GlobOptions {
        case_insensitive: false,
        cross_separator: false,
    }
}

// pkg/walk/glob.blood:391
pub fn glob_at_bytes(mut pat: &str, mut text: &[u8], mut case_mode: CaseMode) -> bool {
    glob_at_impl(pat, 0usize, text, 0usize, case_mode, false)
}

// pkg/walk/glob.blood:405
pub fn glob_at_bytes_with(mut pat: &str, mut text: &[u8], mut options: GlobOptions) -> bool {
    let mut case_mode: CaseMode = if options.case_insensitive {
        CaseMode::Insensitive
    } else {
        CaseMode::Sensitive
    };
    if options.cross_separator {
        return glob_at_flat(pat, 0usize, text, 0usize, case_mode);
    };
    glob_at_impl(pat, 0usize, text, 0usize, case_mode, false)
}
