// Ported from pkg/regex/parse/sets.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse/sets.blood:9
pub const PAT_SCALARS: usize = 1114112;

// pkg/regex/parse/sets.blood:13
pub const PAT_RAW_BASE: usize = 1114112;

// pkg/regex/parse/sets.blood:14
pub const PAT_RAW_END: usize = 1114240;

// pkg/regex/parse/sets.blood:17
pub const PAT_PAGE: usize = 256;

// pkg/regex/parse/sets.blood:20
pub const PAT_PAGES: usize = (PAT_SCALARS / PAT_PAGE);

// pkg/regex/parse/sets.blood:23
pub const PAT_CLASSES: usize = 64;

// pkg/regex/parse/sets.blood:26
pub const PAT_BYTES: usize = 4096;

// pkg/regex/parse/sets.blood:27
pub const PAT_RUNTIME_BYTES: usize = 1_048_576;

// pkg/regex/parse/sets.blood:30
pub const PAT_ATOMS: usize = 512;

// pkg/regex/parse/sets.blood:33
pub const PAT_RUNTIME_ATOMS: usize = 16384;

// pkg/regex/parse/sets.blood:36
pub const PAT_DEPTH: usize = 32;

// pkg/regex/parse/sets.blood:41
pub const PAT_UNROLL: usize = 4096;

// pkg/regex/parse/sets.blood:44
pub const PAT_CAPTURES: usize = 64;

// pkg/regex/parse/sets.blood:47
pub const PAT_RUNTIME_CAPTURES: usize = 16384;

// pkg/regex/parse/sets.blood:52
#[derive(Clone, Debug, PartialEq)]
pub struct Unicode {
    pub general: Vec<u8>,
    pub properties: Vec<u8>,
    pub folding: Vec<u8>,
}

// pkg/regex/parse/sets.blood:61
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub from: usize,
    pub to: usize,
    pub why: String,
}

// pkg/regex/parse/sets.blood:69
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Chars {
    pub lo: usize,
    pub hi: usize,
}

// pkg/regex/parse/sets.blood:75
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub ranges: Vec<Chars>,
}

// pkg/regex/parse/sets.blood:80
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Nothing,
    Sym {
        set: usize,
    },
    AtEnd,
    AtStart,
    LineStart {
        crlf: bool,
    },
    LineEnd {
        crlf: bool,
    },
    Series {
        kids: Vec<usize>,
    },
    Choice {
        kids: Vec<usize>,
    },
    Repeat {
        body: usize,
        min: usize,
        max: usize,
        possessive: bool,
        lazy: bool,
    },
    Capture {
        idx: usize,
        name: String,
        body: usize,
    },
    Not {
        set: usize,
        unicode: bool,
    },
    WordBound {
        set: usize,
        kind: WordBoundKind,
    },
    StartSearch,
    EndTextOptNl {
        crlf: bool,
    },
    Atomic {
        body: usize,
    },
    Look {
        kind: PcreLookKind,
        body: usize,
    },
    Backref {
        idx: u32,
        icase: bool,
        unicode: bool,
    },
    ResetStart,
    Grapheme,
}

// pkg/regex/parse/sets.blood:121
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PcreLookKind {
    PosAhead,
    NegAhead,
    PosBehind,
    NegBehind,
}

// pkg/regex/parse/sets.blood:133
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum WordBoundKind {
    Boundary,
    NotBoundary,
    Start,
    End,
    StartHalf,
    EndHalf,
}

// pkg/regex/parse/sets.blood:144
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Flags {
    pub icase: bool,
    pub unicode: bool,
    pub dotall: bool,
    pub multiline: bool,
    pub crlf: bool,
    pub extended: bool,
    pub swap_greed: bool,
}

// pkg/regex/parse/sets.blood:156
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum FrameKind {
    Plain,
    Not,
    BranchReset { base_caps: usize, max_caps: usize },
    Capture { idx: usize },
    Atomic,
    Look { kind: PcreLookKind },
}

// pkg/regex/parse/sets.blood:167
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub repeat_depth: usize,
    pub alts: Vec<Vec<usize>>,
    pub outer: Flags,
    pub open: usize,
    pub kind: FrameKind,
    pub sym_unicode: bool,
    pub name: String,
}

// pkg/regex/parse/sets.blood:181
#[derive(Clone, Debug, PartialEq)]
pub struct Parser {
    pub text: String,
    pub at: usize,
    pub flags: Flags,
    pub builtin: bool,
    pub general: Option<Vec<Range>>,
    pub properties: Option<Vec<Range>>,
    pub folds: Option<Vec<Fold>>,
    pub gc_table: Option<Vec<usize>>,
    pub gc_masks: Vec<usize>,
    pub gc_sets: Vec<Set>,
    pub space: Option<Set>,
    pub word: Option<Set>,
    pub digit: Option<Set>,
    pub sets: Vec<Set>,
    pub set_hashes: Vec<usize>,
    pub set_index: Vec<usize>,
    pub parts: Vec<Part>,
    pub has_upper: bool,
    pub ascii_fast: bool,
    pub has_lazy: bool,
    pub has_choice: bool,
    pub has_multiline: bool,
    pub captures: usize,
    pub capture_names: Vec<String>,
    pub capture_name_set: HashSet<String>,
    pub in_neg_class: bool,
    pub literal_newline_at: Option<usize>,
    pub literal_cr_at: Option<usize>,
    pub literal_nul_at: Option<usize>,
    pub budget: BudgetMode,
    pub pcre_mode: bool,
    pub posix_ucp: bool,
    pub raw_ill: bool,
    pub in_quote: bool,
    pub pcre_word: Option<Set>,
}

// pkg/regex/parse/sets.blood:227
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BudgetMode {
    ConstBounded,
    Runtime,
}

// pkg/regex/parse/sets.blood:233
pub fn pat_max_bytes(mut budget: BudgetMode) -> usize {
    if let BudgetMode::Runtime = (budget) {
        PAT_RUNTIME_BYTES
    } else {
        PAT_BYTES
    }
}

// pkg/regex/parse/sets.blood:238
pub fn pat_max_atoms(mut budget: BudgetMode) -> usize {
    if let BudgetMode::Runtime = (budget) {
        PAT_RUNTIME_ATOMS
    } else {
        PAT_ATOMS
    }
}

// pkg/regex/parse/sets.blood:243
pub fn pat_max_captures(mut budget: BudgetMode) -> usize {
    if let BudgetMode::Runtime = (budget) {
        PAT_RUNTIME_CAPTURES
    } else {
        PAT_CAPTURES
    }
}

// pkg/regex/parse/sets.blood:248
pub const PAT_END: u8 = 255;

// pkg/regex/parse/sets.blood:250
pub fn pat_frame(mut open: usize, mut outer: Flags, mut kind: FrameKind) -> Frame {
    Frame {
        alts: vec![Vec::<usize>::new()],
        outer: outer,
        open: open,
        kind: kind,
        repeat_depth: 0,
        sym_unicode: false,
        name: "".to_owned(),
    }
}

// pkg/regex/parse/sets.blood:255
pub fn pat_parser(mut text: &str, mut builtin: bool) -> Parser {
    Parser {
        text: (text).to_owned(),
        at: 0,
        flags: Flags {
            icase: false,
            unicode: true,
            dotall: false,
            multiline: false,
            crlf: false,
            extended: false,
            swap_greed: false,
        },
        builtin: builtin,
        general: None,
        properties: None,
        folds: None,
        gc_table: None,
        gc_masks: Vec::<usize>::new(),
        gc_sets: Vec::<Set>::new(),
        space: None,
        word: None,
        digit: None,
        sets: Vec::<Set>::new(),
        set_hashes: Vec::<usize>::new(),
        set_index: Vec::<usize>::new(),
        parts: Vec::<Part>::new(),
        has_upper: false,
        ascii_fast: true,
        has_lazy: false,
        has_choice: false,
        has_multiline: false,
        captures: 0,
        capture_names: Vec::<String>::new(),
        capture_name_set: HashSet::new(),
        in_neg_class: false,
        literal_newline_at: None,
        literal_cr_at: None,
        literal_nul_at: None,
        budget: BudgetMode::ConstBounded,
        pcre_mode: false,
        posix_ucp: false,
        raw_ill: false,
        in_quote: false,
        pcre_word: None,
    }
}

// pkg/regex/parse/sets.blood:290
pub fn empty_unicode() -> Unicode {
    Unicode {
        general: Vec::<u8>::new(),
        properties: Vec::<u8>::new(),
        folding: Vec::<u8>::new(),
    }
}

// pkg/regex/parse/sets.blood:295
pub fn pat_peek(mut p: &mut Parser) -> u8 {
    if ((*p).at < (*p).text.len()) {
        ((*p).text).as_bytes()[(*p).at]
    } else {
        PAT_END
    }
}

// pkg/regex/parse/sets.blood:300
pub fn pat_rows(mut data: &Vec<u8>) -> Result<Vec<Range>, Refused> {
    Ok({
        match (|| -> Result<_, Malformed> { Ok({ (ranges(&(&(*data)[0..(*data).len()])))? }) })() {
            Ok(value) => value,
            Err(Malformed { at: at }) => {
                return Err(Refused {
                    from: 0,
                    to: 0,
                    why: format!("malformed pinned Unicode range at table byte {}", at),
                });
            }
        }
    })
}

// pkg/regex/parse/sets.blood:308
pub fn pat_pairs(mut data: &Vec<u8>) -> Result<Vec<Fold>, Refused> {
    Ok({
        let mut rows = match (|| -> Result<_, Malformed> {
            Ok({ (folds(&(&(*data)[0..(*data).len()])))? })
        })() {
            Ok(value) => value,
            Err(Malformed { at: at }) => {
                return Err(Refused {
                    from: 0,
                    to: 0,
                    why: format!("malformed pinned Unicode fold at table byte {}", at),
                });
            }
        };
        let mut pairs = Vec::<Fold>::new();
        for row in (rows).iter().cloned() {
            (pairs).push(row);
        }
        pairs.clone()
    })
}

// pkg/regex/parse/sets.blood:318
pub fn pat_gc_row_matches(mut property: &str, mut want: usize) -> bool {
    ((gc_mask(&(property)) & want) != 0)
}

// pkg/regex/parse/sets.blood:325
pub fn pat_gc_mask(mut p: &Parser, mut name: &str) -> usize {
    if (*p).pcre_mode {
        return gc_mask_fold(&(name));
    };
    let mut mask: usize = gc_mask(&(name));
    if (mask != 0) {
        mask
    } else {
        gc_mask_long(&(name))
    }
}

// pkg/regex/parse/sets.blood:334
pub fn pat_general(mut p: &mut Parser, mut name: &str, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if (*p).builtin {
            let mut mask: usize = pat_gc_mask(&(*p), &(name));
            if (mask == 0) {
                return Ok(pat_none());
            };
            for i in 0..((*p).gc_masks).len() {
                if (((*p).gc_masks)[i] == mask) {
                    return Ok(Set {
                        ranges: ((((*p).gc_sets)[i]).ranges).clone(),
                    });
                };
            }
            if let None = ((*p).gc_table.clone()) {
                (*p).gc_table = Some(decode_gc());
            };
            let mut ranges: Vec<Chars> = match (*p).gc_table.clone() {
                Some(tbl) => general_ranges_from(&(&(tbl)[0..(tbl).len()]), mask),
                None => Vec::<Chars>::new(),
            };
            ((*p).gc_masks).push(mask);
            ((*p).gc_sets).push(Set {
                ranges: (ranges).clone(),
            });
            return Ok(Set {
                ranges: ranges.clone(),
            });
        };
        if let None = ((*p).general.clone()) {
            (*p).general = Some((pat_rows(&((*u).general)))?);
        };
        let mut want: usize = pat_gc_mask(&(*p), &(name));
        if (want == 0) {
            return Ok(pat_none());
        };
        match (*p).general.clone() {
            Some(rows) => pat_general_table(&(rows), want),
            None => pat_none(),
        }
    })
}

// pkg/regex/parse/sets.blood:364
pub fn pat_general_table(mut rows: &Vec<Range>, mut want: usize) -> Set {
    let mut all: Set = pat_none();
    let mut category: Set = pat_none();
    let mut held: String = "".to_owned();
    let mut held_match: bool = false;
    for row in (*rows).iter().cloned() {
        if (row.property != held) {
            if held_match {
                all = pat_union(&(all), &(category));
            };
            category = pat_none();
            held = (row.property).to_owned();
            held_match = pat_gc_row_matches(&(held), want);
        };
        if held_match {
            pat_append(
                &mut (category.ranges),
                Chars {
                    lo: row.lo,
                    hi: (row.hi + 1),
                },
            );
        };
    }
    if held_match {
        pat_union(&(all), &(category))
    } else {
        all.clone()
    }
}

// pkg/regex/parse/sets.blood:383
pub fn pat_property(mut p: &mut Parser, mut name: &str, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if let None = ((*p).properties.clone()) {
            (*p).properties = Some((pat_rows(&((*u).properties)))?);
        };
        match (*p).properties.clone() {
            Some(rows) => pat_property_table(&(rows), &(name)),
            None => pat_none(),
        }
    })
}

// pkg/regex/parse/sets.blood:392
pub fn pat_property_table(mut rows: &Vec<Range>, mut name: &str) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    for row in (*rows).iter().cloned() {
        if (row.property == name) {
            pat_append(
                &mut (out),
                Chars {
                    lo: row.lo,
                    hi: (row.hi + 1),
                },
            );
        };
    }
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:405
pub fn pat_builtin_prop(mut prop: &str, mut pcre: bool) -> (Set, bool) {
    if !(pcre) {
        if let Some(ranges) = (lookup_age_chars(&(prop))) {
            return (
                Set {
                    ranges: ranges.clone(),
                },
                false,
            );
        } else if let Some(ranges) = (lookup_prefixed_script_ext_chars(&(prop))) {
            return (
                Set {
                    ranges: ranges.clone(),
                },
                true,
            );
        };
    } else if let Some(ranges) = (lookup_script_ext_chars(&(prop))) {
        return (
            Set {
                ranges: ranges.clone(),
            },
            true,
        );
    };
    match lookup_script_chars(&(prop)) {
        Some(ranges) => (
            Set {
                ranges: ranges.clone(),
            },
            true,
        ),
        None => (pat_none(), false),
    }
}

// pkg/regex/parse/sets.blood:424
pub fn pat_ascii_space() -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    (out).push(Chars { lo: 9, hi: 14 });
    (out).push(Chars { lo: 32, hi: 33 });
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:432
pub fn pat_pcre_hspace(mut unicode: bool) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    (out).push(Chars { lo: 9, hi: 10 });
    (out).push(Chars { lo: 32, hi: 33 });
    if unicode {
        (out).push(Chars { lo: 160, hi: 161 });
        (out).push(Chars { lo: 5760, hi: 5761 });
        (out).push(Chars { lo: 6158, hi: 6159 });
        (out).push(Chars { lo: 8192, hi: 8203 });
        (out).push(Chars { lo: 8239, hi: 8240 });
        (out).push(Chars { lo: 8287, hi: 8288 });
        (out).push(Chars {
            lo: 12288,
            hi: 12289,
        });
    };
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:449
pub fn pat_pcre_vspace(mut unicode: bool) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    (out).push(Chars { lo: 10, hi: 14 });
    if unicode {
        (out).push(Chars { lo: 133, hi: 134 });
        (out).push(Chars { lo: 8232, hi: 8234 });
    };
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:460
pub fn pat_ascii_digit() -> Set {
    pat_single(48, 58)
}

// pkg/regex/parse/sets.blood:463
pub fn pat_ascii_word() -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    (out).push(Chars { lo: 48, hi: 58 });
    (out).push(Chars { lo: 65, hi: 91 });
    (out).push(Chars { lo: 95, hi: 96 });
    (out).push(Chars { lo: 97, hi: 123 });
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:473
pub fn pat_space(mut p: &mut Parser, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if !((*p).flags.unicode) {
            return Ok(pat_ascii_space());
        };
        if (*p).builtin {
            if let None = ((*p).space.clone()) {
                (*p).space = Some(Set {
                    ranges: space_ranges(),
                });
            };
            return Ok(match (*p).space.clone() {
                Some(sp) => Set {
                    ranges: (sp.ranges).clone(),
                },
                None => pat_none(),
            });
        };
        (pat_property(&mut (*p), "White_Space", &(*u)))?
    })
}

// pkg/regex/parse/sets.blood:488
pub fn pat_digit(mut p: &mut Parser, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if !((*p).flags.unicode) {
            return Ok(pat_ascii_digit());
        };
        if (*p).builtin {
            if let None = ((*p).digit.clone()) {
                (*p).digit = Some(Set {
                    ranges: digit_ranges(),
                });
            };
            return Ok(match (*p).digit.clone() {
                Some(d) => Set {
                    ranges: (d.ranges).clone(),
                },
                None => pat_none(),
            });
        };
        (pat_general(&mut (*p), "Nd", &(*u)))?
    })
}

// pkg/regex/parse/sets.blood:507
pub fn pat_runtime_bytes(mut p: &Parser) -> bool {
    (!((*p).flags.unicode) && ((*p).pcre_mode || (matches!((*p).budget, BudgetMode::Runtime))))
}

// pkg/regex/parse/sets.blood:513
pub fn pat_byte_to_raw_code(mut v: usize) -> usize {
    if (v >= 128) {
        (PAT_RAW_BASE + (v - 128))
    } else {
        v
    }
}

// pkg/regex/parse/sets.blood:518
pub fn pat_raw_code_to_byte(mut c: usize) -> Option<u8> {
    if (c < 128) {
        Some((c as u8))
    } else if (c >= PAT_RAW_BASE) && (c < PAT_RAW_END) {
        Some((((c - PAT_RAW_BASE) + 128) as u8))
    } else {
        None
    }
}

// pkg/regex/parse/sets.blood:529
pub fn pat_byte_range(mut lo: u8, mut hi_incl: u8) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    let mut lo_u: usize = (lo as usize);
    let mut hi_u: usize = ((hi_incl as usize) + 1);
    if (lo_u < 128) {
        let mut a_hi: usize = if (hi_u < 128) { hi_u } else { 128 };
        (out).push(Chars { lo: lo_u, hi: a_hi });
    };
    if (hi_u > 128) {
        let mut r_lo: usize = if (lo_u > 128) { (lo_u - 128) } else { 0 };
        let mut r_hi: usize = (hi_u - 128);
        (out).push(Chars {
            lo: (PAT_RAW_BASE + r_lo),
            hi: (PAT_RAW_BASE + r_hi),
        });
    };
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:546
pub fn pat_byte_all() -> Set {
    pat_byte_range(0u8, 255u8)
}

// pkg/regex/parse/sets.blood:551
pub fn pat_byte_complement(mut a: &Set) -> Set {
    pat_union(
        &(pat_complement_to(&(*a), 128)),
        &(pat_difference(&(pat_single(PAT_RAW_BASE, PAT_RAW_END)), &(*a))),
    )
}

// pkg/regex/parse/sets.blood:558
pub fn pat_word(mut p: &mut Parser, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if !((*p).flags.unicode) {
            return Ok(pat_ascii_word());
        };
        if (*p).builtin && (*p).pcre_mode {
            if let None = (p.pcre_word.as_ref()) {
                if let None = (p.gc_table.as_ref()) {
                    (*p).gc_table = Some(decode_gc());
                };
                let mut mask: usize =
                    (((gc_mask("L") | gc_mask("Mn")) | gc_mask("N")) | gc_mask("Pc"));
                let mut ranges: Vec<Chars> = match p.gc_table.as_ref() {
                    Some(tbl) => general_ranges_from(&(&(tbl)[0..(tbl).len()]), mask),
                    None => Vec::<Chars>::new(),
                };
                (*p).pcre_word = Some(Set {
                    ranges: ranges.clone(),
                });
            };
            return Ok(match p.pcre_word.as_ref() {
                Some(w) => Set {
                    ranges: (w.ranges).clone(),
                },
                None => pat_none(),
            });
        };
        if (*p).builtin {
            if let None = (p.word.as_ref()) {
                (*p).word = Some(Set {
                    ranges: word_ranges(),
                });
            };
            return Ok(match p.word.as_ref() {
                Some(w) => Set {
                    ranges: (w.ranges).clone(),
                },
                None => pat_none(),
            });
        };
        let mut letters: Set = (pat_general(&mut (*p), "L", &(*u)))?;
        let mut numbers: Set = (pat_general(&mut (*p), "N", &(*u)))?;
        if (*p).pcre_mode {
            let mut marks: Set = (pat_general(&mut (*p), "Mn", &(*u)))?;
            let mut conn: Set = (pat_general(&mut (*p), "Pc", &(*u)))?;
            return Ok(pat_union(
                &(pat_union(&(letters), &(marks))),
                &(pat_union(&(numbers), &(conn))),
            ));
        };
        pat_union(&(pat_union(&(letters), &(numbers))), &(pat_one(95)))
    })
}

// pkg/regex/parse/sets.blood:600
pub fn pat_single(mut lo: usize, mut hi: usize) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    (out).push(Chars { lo: lo, hi: hi });
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:607
pub fn pat_none() -> Set {
    Set {
        ranges: Vec::<Chars>::new(),
    }
}

// pkg/regex/parse/sets.blood:610
pub fn pat_one(mut c: usize) -> Set {
    pat_single(c, (c + 1))
}

// pkg/regex/parse/sets.blood:613
pub fn pat_append(mut out: &mut Vec<Chars>, mut x: Chars) -> () {
    let mut n: usize = (*out).len();
    if (n > 0) && (x.lo <= ((*out)[(n - 1)]).hi) {
        let mut last: Chars = (*out)[(n - 1)];
        (*out)[(n - 1)] = Chars {
            lo: last.lo,
            hi: if (x.hi > last.hi) { x.hi } else { last.hi },
        };
    } else {
        (*out).push(x);
    };
}

// pkg/regex/parse/sets.blood:624
pub fn pat_ranges_subset(mut hay: &[Chars], mut needle: &[Chars]) -> bool {
    let mut hn: usize = hay.len();
    let mut nn: usize = needle.len();
    if (nn == 0usize) {
        return true;
    };
    if (hn == 0usize) {
        return false;
    };
    let mut first_lo: usize = ((needle)[0usize]).lo;
    let mut last_hi: usize = ((needle)[(nn - 1usize)]).hi;
    if (first_lo >= ((hay)[0usize]).lo) && (last_hi <= ((hay)[0usize]).hi) {
        return true;
    };
    if ((first_lo < ((hay)[0usize]).lo) || (last_hi > ((hay)[(hn - 1usize)]).hi)) {
        return false;
    };
    let mut i: usize = 0usize;
    for j in 0..nn {
        let mut r: Chars = (needle)[j];
        while (i < hn) && (((hay)[i]).hi <= r.lo) {
            i = (i + 1usize);
        }
        if (((i >= hn) || (((hay)[i]).lo > r.lo)) || (((hay)[i]).hi < r.hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/parse/sets.blood:643
pub fn pat_union_into(mut a: &[Chars], mut b: &[Chars], mut out: &mut Vec<Chars>) -> () {
    (*out).clear();
    let mut an: usize = a.len();
    let mut bn: usize = b.len();
    let mut need: usize = if (an > bn) { an } else { bn };
    if (need > 0usize) {
        (*out).reserve(need);
    };
    let mut i: usize = 0usize;
    let mut j: usize = 0usize;
    while ((i < an) || (j < bn)) {
        let mut from_a: bool = if (j >= bn) {
            true
        } else if (i >= an) {
            false
        } else {
            (((a)[i]).lo <= ((b)[j]).lo)
        };
        let mut x: Chars = if from_a { (a)[i] } else { (b)[j] };
        if from_a {
            i = (i + 1usize);
        } else {
            j = (j + 1usize);
        };
        pat_append(&mut (*out), x);
    }
}

// pkg/regex/parse/sets.blood:666
pub fn pat_union(mut a: &Set, mut b: &Set) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    pat_union_into(
        &(((*a).ranges).as_slice()),
        &(((*b).ranges).as_slice()),
        &mut (out),
    );
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:673
pub fn pat_intersect(mut a: &Set, mut b: &Set) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    let mut i: usize = 0;
    let mut j: usize = 0;
    while (i < ((*a).ranges).len()) && (j < ((*b).ranges).len()) {
        let mut ra: Chars = ((*a).ranges)[i];
        let mut rb: Chars = ((*b).ranges)[j];
        let mut lo: usize = if (ra.lo > rb.lo) { ra.lo } else { rb.lo };
        let mut hi: usize = if (ra.hi < rb.hi) { ra.hi } else { rb.hi };
        if (lo < hi) {
            pat_append(&mut (out), Chars { lo: lo, hi: hi });
        };
        if (ra.hi < rb.hi) {
            i = (i + 1);
        } else {
            j = (j + 1);
        };
    }
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:689
pub fn pat_difference(mut a: &Set, mut b: &Set) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    let mut j: usize = 0;
    for i in 0..((*a).ranges).len() {
        let mut ra: Chars = ((*a).ranges)[i];
        let mut cur: usize = ra.lo;
        while (j < ((*b).ranges).len()) && ((((*b).ranges)[j]).hi <= cur) {
            j = (j + 1);
        }
        let mut k: usize = j;
        while (k < ((*b).ranges).len()) && (cur < ra.hi) {
            let mut rb: Chars = ((*b).ranges)[k];
            if (rb.lo >= ra.hi) {
                break;
            };
            if (rb.lo > cur) {
                pat_append(&mut (out), Chars { lo: cur, hi: rb.lo });
            };
            if (rb.hi > cur) {
                cur = rb.hi;
            };
            if (rb.hi <= ra.hi) {
                k = (k + 1);
                j = k;
            } else {
                break;
            };
        }
        if (cur < ra.hi) {
            pat_append(&mut (out), Chars { lo: cur, hi: ra.hi });
        };
    }
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:710
pub fn pat_sym_difference(mut a: &Set, mut b: &Set) -> Set {
    pat_union(
        &(pat_difference(&(*a), &(*b))),
        &(pat_difference(&(*b), &(*a))),
    )
}

// pkg/regex/parse/sets.blood:715
pub fn pat_complement_to(mut a: &Set, mut limit: usize) -> Set {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    let mut at: usize = 0;
    for i in 0..((*a).ranges).len() {
        let mut x: Chars = ((*a).ranges)[i];
        if (x.lo >= limit) {
            break;
        };
        if (x.lo > at) {
            (out).push(Chars { lo: at, hi: x.lo });
        };
        let mut hi: usize = if (x.hi < limit) { x.hi } else { limit };
        if (hi > at) {
            at = hi;
        };
    }
    if (at < limit) {
        (out).push(Chars { lo: at, hi: limit });
    };
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/parse/sets.blood:730
pub fn pat_complement(mut a: &Set) -> Set {
    pat_complement_to(&(*a), PAT_SCALARS)
}

// pkg/regex/parse/sets.blood:735
pub fn pat_normalize_owned(mut ranges: Vec<Chars>) -> Set {
    let mut n: usize = (ranges).len();
    if (n <= 1usize) {
        return Set {
            ranges: ranges.clone(),
        };
    };
    let mut list: Vec<Chars> = ranges.clone();
    if (n <= 16usize) {
        for i in 1..n {
            let mut x: Chars = (list)[i];
            let mut j: usize = {
                let mut k: usize = i;
                loop {
                    if (k == 0) {
                        break k;
                    } else if (((list)[(k - 1)]).lo <= x.lo) {
                        break k;
                    } else {
                        (list)[k] = (list)[(k - 1)];
                        {
                            (k) = (k - 1);
                            continue;
                        };
                    };
                }
            };
            (list)[j] = x;
        }
        let mut out: Vec<Chars> = Vec::<Chars>::new();
        for i in 0..n {
            pat_append(&mut (out), (list)[i]);
        }
        return Set { ranges: out };
    };
    let mut sorted: Vec<Chars> = Vec::<Chars>::with_capacity(n);
    for i in 0..n {
        (sorted).push((list)[i]);
    }
    (sorted).sort_by(|a, b| {
        if (a.lo < b.lo) {
            Ordering::Less
        } else if (a.lo > b.lo) {
            Ordering::Greater
        } else if (a.hi < b.hi) {
            Ordering::Less
        } else if (a.hi > b.hi) {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    for i in 0..n {
        pat_append(&mut (out), (sorted)[i]);
    }
    Set { ranges: out }
}

// pkg/regex/parse/sets.blood:779
pub fn pat_normalize(mut ranges: &Vec<Chars>) -> Set {
    pat_normalize_owned((*ranges).clone())
}

// pkg/regex/parse/sets.blood:784
pub fn pat_holds(mut s: &Set, mut c: usize) -> bool {
    let mut lo: usize = 0;
    let mut hi: usize = ((*s).ranges).len();
    {
        loop {
            if (lo >= hi) {
                break false;
            };
            let mut mid: usize = ((lo + hi) / 2);
            let mut x: Chars = ((*s).ranges)[mid];
            if (c < x.lo) {
                hi = mid;
                continue;
            } else if (c >= x.hi) {
                lo = (mid + 1);
                continue;
            };
            break true;
        }
    }
}

// pkg/regex/parse/sets.blood:805
#[inline]
pub fn slice_holds(mut rs: &[Chars], mut c: usize) -> bool {
    let mut lo: usize = 0;
    let mut hi: usize = rs.len();
    while (lo < hi) {
        let mut mid: usize = ((lo + hi) >> 1);
        let mut x: Chars = (rs)[mid];
        if (c < x.lo) {
            hi = mid;
        } else if (c >= x.hi) {
            lo = (mid + 1);
        } else {
            return true;
        };
    }
    false
}

// pkg/regex/parse/sets.blood:824
pub fn pat_fold_step(mut s: &Set, mut folds: &Vec<Fold>) -> Vec<Chars> {
    let mut extra: Vec<Chars> = Vec::<Chars>::new();
    let mut n: usize = ((*s).ranges).len();
    if (n == 0) {
        return extra.clone();
    };
    {
        let mut fs: &[Fold] = (&(*folds)[0..(*folds).len()]);
        let mut rs: &[Chars] = (&((*s).ranges)[0..n]);
        if (n == 1) {
            let mut rlo: usize = ((rs)[0]).lo;
            let mut rhi: usize = ((rs)[0]).hi;
            for i in 0..fs.len() {
                let mut f: Fold = (fs)[i];
                let mut hp: bool = ((f.plain >= rlo) && (f.plain < rhi));
                let mut hf: bool = ((f.folded >= rlo) && (f.folded < rhi));
                if (hp != hf) {
                    (extra).push(Chars {
                        lo: f.folded,
                        hi: (f.folded + 1),
                    });
                    (extra).push(Chars {
                        lo: f.plain,
                        hi: (f.plain + 1),
                    });
                };
            }
        } else {
            let mut min_c: usize = ((rs)[0]).lo;
            let mut max_c: usize = ((rs)[(n - 1)]).hi;
            for i in 0..fs.len() {
                let mut f: Fold = (fs)[i];
                let mut hp: bool =
                    (((f.plain >= min_c) && (f.plain < max_c)) && slice_holds(&(rs), f.plain));
                let mut hf: bool =
                    (((f.folded >= min_c) && (f.folded < max_c)) && slice_holds(&(rs), f.folded));
                if (hp != hf) {
                    (extra).push(Chars {
                        lo: f.folded,
                        hi: (f.folded + 1),
                    });
                    (extra).push(Chars {
                        lo: f.plain,
                        hi: (f.plain + 1),
                    });
                };
            }
        };
    };
    extra.clone()
}

// pkg/regex/parse/sets.blood:861
pub fn pat_fold_ascii(mut s: &Set) -> Set {
    if (((*s).ranges).len() == 1usize) {
        let mut r: Chars = ((*s).ranges)[0usize];
        if ((r.hi <= 65usize) || (r.lo >= 123usize)) {
            return Set { ranges: vec![r] };
        };
        if (r.lo < 128usize) && (r.hi == (r.lo + 1usize)) {
            let mut c: usize = r.lo;
            let mut up: usize = if (c >= 97usize) && (c <= 122usize) {
                (c - 32usize)
            } else {
                c
            };
            if (up >= 65usize) && (up <= 90usize) {
                let mut lo: usize = (up + 32usize);
                let mut out: Vec<Chars> = Vec::<Chars>::new();
                (out).push(Chars {
                    lo: up,
                    hi: (up + 1usize),
                });
                (out).push(Chars {
                    lo: lo,
                    hi: (lo + 1usize),
                });
                return Set {
                    ranges: out.clone(),
                };
            };
            return Set { ranges: vec![r] };
        };
    };
    let mut extra: Vec<Chars> = Vec::<Chars>::new();
    for c in 65..91 {
        let mut up: bool = pat_holds(&(*s), c);
        let mut lo: bool = pat_holds(&(*s), (c + 32));
        if (up != lo) {
            let mut add: usize = if up { (c + 32) } else { c };
            (extra).push(Chars {
                lo: add,
                hi: (add + 1),
            });
        };
    }
    if ((extra).len() == 0) {
        (*s).clone()
    } else {
        pat_union(&(*s), &(pat_normalize(&(extra))))
    }
}

// pkg/regex/parse/sets.blood:894
pub fn pat_fold_close(mut p: &mut Parser, mut s: &Set, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if (*p).builtin && (((*s).ranges).len() == 1usize) {
            let mut r: Chars = ((*s).ranges)[0usize];
            if (r.hi <= 128usize) && ((r.hi - r.lo) == 1usize) {
                let mut c: usize = r.lo;
                let mut up: usize = if (c >= 97usize) && (c <= 122usize) {
                    (c - 32usize)
                } else {
                    c
                };
                if (up >= 65usize) && (up <= 90usize) {
                    let mut lo: usize = (up + 32usize);
                    let mut out: Vec<Chars> = Vec::<Chars>::new();
                    (out).push(Chars {
                        lo: up,
                        hi: (up + 1usize),
                    });
                    (out).push(Chars {
                        lo: lo,
                        hi: (lo + 1usize),
                    });
                    if (up == 83usize) {
                        (out).push(Chars {
                            lo: 383usize,
                            hi: 384usize,
                        });
                    } else if (up == 75usize) {
                        (out).push(Chars {
                            lo: 8490usize,
                            hi: 8491usize,
                        });
                    };
                    return Ok(Set {
                        ranges: out.clone(),
                    });
                };
                return Ok(Set { ranges: vec![r] });
            };
        };
        if let None = ((*p).folds.clone()) {
            let mut pairs: Vec<Fold> = if (*p).builtin {
                simple_folds()
            } else {
                (pat_pairs(&((*u).folding)))?
            };
            (*p).folds = Some(pairs.clone());
        };
        match (*p).folds.clone() {
            Some(folds) => {
                let mut first: Vec<Chars> = pat_fold_step(&(*s), &(folds));
                if ((first).len() == 0) {
                    (*s).clone()
                } else {
                    let mut cur: Set = pat_union(&(*s), &(pat_normalize(&(first))));
                    {
                        loop {
                            let mut extra: Vec<Chars> = pat_fold_step(&(cur), &(folds));
                            if ((extra).len() == 0) {
                                break cur.clone();
                            };
                            cur = pat_union(&(cur), &(pat_normalize(&(extra))));
                        }
                    }
                }
            }
            None => (*s).clone(),
        }
    })
}

// pkg/regex/parse/sets.blood:938
pub fn pat_folded(mut p: &mut Parser, mut s: &Set, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if (*p).flags.icase {
            if !((*p).flags.unicode) {
                pat_fold_ascii(&(*s))
            } else {
                (pat_fold_close(&mut (*p), &(*s), &(*u)))?
            }
        } else {
            (*s).clone()
        }
    })
}
