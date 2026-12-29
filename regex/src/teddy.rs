// Ported from pkg/regex/teddy.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/teddy.blood:10
pub const TEDDY_MIN_LITERALS: usize = 2;

// pkg/regex/teddy.blood:11
pub const TEDDY_MAX_LITERALS: usize = 64;

// pkg/regex/teddy.blood:12
pub const TEDDY_MAX_AST_LIT_LEN: usize = 64;

// pkg/regex/teddy.blood:13
pub const TEDDY_MAX_REPEAT_UNROLL: usize = 8;

// pkg/regex/teddy.blood:17
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum MatchKind {
    LeftmostFirst,
    LeftmostLongest,
}

// pkg/regex/teddy.blood:26
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MultiMatch {
    pub pattern: usize,
    pub lo: usize,
    pub hi: usize,
}

// pkg/regex/teddy.blood:38
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct TeddyTables {
    pub c0: usize,
    pub c1: usize,
    pub c2: usize,
    pub c3: usize,
    pub two_byte: bool,
    pub has_c2: bool,
    pub inline_c2: bool,
    pub has_c3: bool,
    pub lo0a: [u8; 32],
    pub hi0a: [u8; 32],
    pub lo1a: [u8; 32],
    pub hi1a: [u8; 32],
    pub lo2a: [u8; 32],
    pub hi2a: [u8; 32],
    pub lo0b: [u8; 32],
    pub hi0b: [u8; 32],
    pub lo1b: [u8; 32],
    pub hi1b: [u8; 32],
    pub lo2b: [u8; 32],
    pub hi2b: [u8; 32],
    pub lo3a: [u8; 32],
    pub hi3a: [u8; 32],
    pub lo3b: [u8; 32],
    pub hi3b: [u8; 32],
}

// pkg/regex/teddy.blood:60
#[derive(Clone, Debug, PartialEq)]
pub struct Teddy {
    pub tbl: TeddyTables,
    pub fat: bool,
    pub fold: bool,
    pub count: usize,
    pub min_len: usize,
    pub blob: Vec<u8>,
    pub off: Vec<u32>,
    pub len: Vec<u32>,
    pub first_off: [u32; 257],
    pub first_idx: Vec<u32>,
    pub first_mask: [u8; 256],
}

// pkg/regex/teddy.blood:75
pub fn teddy_fits_u32(mut cur: usize, mut needle_len: usize) -> bool {
    let mut max_u32: usize = (u32::MAX as usize);
    (((needle_len > 0) && (needle_len <= max_u32)) && (cur <= (max_u32 - needle_len)))
}

// pkg/regex/teddy.blood:81
pub fn teddy_push_needle(
    mut s: &[u8],
    mut ascii_case_insensitive: bool,
    mut blob: &mut Vec<u8>,
    mut off: &mut Vec<u32>,
    mut len: &mut Vec<u32>,
    mut min_len: &mut usize,
) -> bool {
    let mut cur: usize = (*blob).len();
    if !(teddy_fits_u32(cur, s.len())) {
        return false;
    };
    if (s.len() < (*min_len)) {
        (*min_len) = s.len();
    };
    (*off).push((cur as u32));
    (*len).push((s.len() as u32));
    for k in 0..s.len() {
        (*blob).push(if ascii_case_insensitive {
            std_text_ascii_lower((s)[k])
        } else {
            (s)[k]
        });
    }
    true
}

// pkg/regex/teddy.blood:102
pub fn Teddy_from_strs(mut needles: &[String], mut ascii_case_insensitive: bool) -> Option<Teddy> {
    let mut n: usize = needles.len();
    if ((n < TEDDY_MIN_LITERALS) || (n > TEDDY_MAX_LITERALS)) {
        return None;
    };
    let mut blob: Vec<u8> = Vec::<u8>::new();
    let mut off: Vec<u32> = Vec::<u32>::new();
    let mut len: Vec<u32> = Vec::<u32>::new();
    let mut min_len: usize = usize::MAX;
    for i in 0..n {
        if !(teddy_push_needle(
            ((needles)[i]).as_bytes(),
            ascii_case_insensitive,
            &mut (blob),
            &mut (off),
            &mut (len),
            &mut (min_len),
        )) {
            return None;
        };
    }
    teddy_build_flat(
        n,
        min_len,
        ascii_case_insensitive,
        blob.clone(),
        off.clone(),
        len.clone(),
    )
}

// pkg/regex/teddy.blood:118
pub fn Teddy_from_bytes(mut needles: &[Bytes], mut ascii_case_insensitive: bool) -> Option<Teddy> {
    let mut n: usize = needles.len();
    if ((n < TEDDY_MIN_LITERALS) || (n > TEDDY_MAX_LITERALS)) {
        return None;
    };
    let mut blob: Vec<u8> = Vec::<u8>::new();
    let mut off: Vec<u32> = Vec::<u32>::new();
    let mut len: Vec<u32> = Vec::<u32>::new();
    let mut min_len: usize = usize::MAX;
    for i in 0..n {
        if !(teddy_push_needle(
            &(((needles)[i]).as_slice()),
            ascii_case_insensitive,
            &mut (blob),
            &mut (off),
            &mut (len),
            &mut (min_len),
        )) {
            return None;
        };
    }
    teddy_build_flat(
        n,
        min_len,
        ascii_case_insensitive,
        blob.clone(),
        off.clone(),
        len.clone(),
    )
}

// pkg/regex/teddy.blood:134
pub fn Teddy_from_vecs(
    mut needles: &Vec<Vec<u8>>,
    mut ascii_case_insensitive: bool,
) -> Option<Teddy> {
    let mut n: usize = (*needles).len();
    if ((n < TEDDY_MIN_LITERALS) || (n > TEDDY_MAX_LITERALS)) {
        return None;
    };
    let mut blob: Vec<u8> = Vec::<u8>::new();
    let mut off: Vec<u32> = Vec::<u32>::new();
    let mut len: Vec<u32> = Vec::<u32>::new();
    let mut min_len: usize = usize::MAX;
    for i in 0..n {
        if !(teddy_push_needle(
            &(((*needles)[i]).as_slice()),
            ascii_case_insensitive,
            &mut (blob),
            &mut (off),
            &mut (len),
            &mut (min_len),
        )) {
            return None;
        };
    }
    teddy_build_flat(
        n,
        min_len,
        ascii_case_insensitive,
        blob.clone(),
        off.clone(),
        len.clone(),
    )
}

// pkg/regex/teddy.blood:150
pub fn Teddy_len(mut t: &Teddy) -> usize {
    (*t).count
}

// pkg/regex/teddy.blood:153
pub fn Teddy_min_len(mut t: &Teddy) -> usize {
    (*t).min_len
}

// pkg/regex/teddy.blood:156
pub fn Teddy_is_fat(mut t: &Teddy) -> bool {
    (*t).fat
}

// pkg/regex/teddy.blood:159
pub fn Teddy_is_folded(mut t: &Teddy) -> bool {
    (*t).fold
}

// pkg/regex/teddy.blood:163
pub fn Teddy_matches_whole(mut t: &Teddy, mut haystack: &[u8]) -> bool {
    if (haystack.len() < (*t).min_len) {
        return false;
    };
    let mut b0: usize = ((haystack)[0] as usize);
    let mut lo_i: usize = (((*t).first_off)[b0] as usize);
    let mut hi_i: usize = (((*t).first_off)[(b0 + 1)] as usize);
    if (lo_i >= hi_i) {
        return false;
    };
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    let mut j: usize = lo_i;
    while (j < hi_i) {
        let mut pat: usize = ((idxs)[j] as usize);
        let mut nlen: usize = ((lens)[pat] as usize);
        if (nlen == haystack.len())
            && teddy_eq_at(haystack, 0, blob, ((offs)[pat] as usize), nlen, (*t).fold)
        {
            return true;
        };
        j = (j + 1);
    }
    false
}

// pkg/regex/teddy.blood:186
pub fn Teddy_is_match(mut t: &Teddy, mut haystack: &[u8]) -> bool {
    matches!(teddy_scan(&(*t), haystack, 0, false), Some(_))
}

// pkg/regex/teddy.blood:191
pub fn Teddy_find(mut t: &Teddy, mut haystack: &[u8]) -> Option<MultiMatch> {
    teddy_scan(&(*t), haystack, 0, false)
}

// pkg/regex/teddy.blood:196
pub fn Teddy_find_at(mut t: &Teddy, mut haystack: &[u8], mut from: usize) -> Option<MultiMatch> {
    teddy_scan(&(*t), haystack, from, false)
}

// pkg/regex/teddy.blood:201
pub fn Teddy_find_longest_at(
    mut t: &Teddy,
    mut haystack: &[u8],
    mut from: usize,
) -> Option<MultiMatch> {
    teddy_scan(&(*t), haystack, from, true)
}

// pkg/regex/teddy.blood:206
pub fn Teddy_find_with_kind(
    mut t: &Teddy,
    mut haystack: &[u8],
    mut from: usize,
    mut kind: MatchKind,
) -> Option<MultiMatch> {
    let mut longest: bool = matches!(kind, MatchKind::LeftmostLongest);
    teddy_scan(&(*t), haystack, from, longest)
}

// pkg/regex/teddy.blood:212
pub fn Teddy_find_candidate_at(mut t: &Teddy, mut haystack: &[u8], mut from: usize) -> usize {
    match teddy_scan(&(*t), haystack, from, false) {
        Some(mm) => mm.lo,
        None => haystack.len(),
    }
}

// pkg/regex/teddy.blood:220
pub fn Teddy_find_all(mut t: &Teddy, mut haystack: &[u8]) -> Vec<MultiMatch> {
    let mut out: Vec<MultiMatch> = Vec::<MultiMatch>::new();
    let mut at: usize = 0;
    while (at < haystack.len()) {
        match teddy_scan(&(*t), haystack, at, false) {
            Some(mm) => {
                (out).push(mm);
                at = mm.hi;
            }
            None => break,
        };
    }
    out.clone()
}

// pkg/regex/teddy.blood:236
pub fn Teddy_find_all_longest(mut t: &Teddy, mut haystack: &[u8]) -> Vec<MultiMatch> {
    let mut out: Vec<MultiMatch> = Vec::<MultiMatch>::new();
    let mut at: usize = 0;
    while (at < haystack.len()) {
        match teddy_scan(&(*t), haystack, at, true) {
            Some(mm) => {
                (out).push(mm);
                at = mm.hi;
            }
            None => break,
        };
    }
    out.clone()
}
