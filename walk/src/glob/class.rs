// Ported from pkg/walk/glob/class.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/glob/class.blood:6
pub const POSIX_LUT: [u16; 128] = [
    0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16,
    0x0014u16, 0x041cu16, 0x0414u16, 0x0414u16, 0x0414u16, 0x0414u16, 0x0014u16, 0x0014u16,
    0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16,
    0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16, 0x0014u16,
    0x050cu16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16,
    0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16,
    0x3165u16, 0x3165u16, 0x3165u16, 0x3165u16, 0x3165u16, 0x3165u16, 0x3165u16, 0x3165u16,
    0x3165u16, 0x3165u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16,
    0x0344u16, 0x3947u16, 0x3947u16, 0x3947u16, 0x3947u16, 0x3947u16, 0x3947u16, 0x1947u16,
    0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16,
    0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16, 0x1947u16,
    0x1947u16, 0x1947u16, 0x1947u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x1344u16,
    0x0344u16, 0x31c7u16, 0x31c7u16, 0x31c7u16, 0x31c7u16, 0x31c7u16, 0x31c7u16, 0x11c7u16,
    0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16,
    0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16, 0x11c7u16,
    0x11c7u16, 0x11c7u16, 0x11c7u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0344u16, 0x0014u16,
];

// pkg/walk/glob/class.blood:20
#[inline]
pub fn posix_class_mask(mut name: &[u8], mut case_mode: CaseMode) -> u16 {
    let mut n: usize = name.len();
    if ((n < 4usize) || (n > 6usize)) {
        return 0u16;
    };
    let mut w: u32 = std_bytes_load_u32_le(name, 0usize);
    let mut m: u16 = if (n == 5usize) {
        let mut c4: u8 = (name)[4usize];
        if (w == 0x756e6c61u32) && (c4 == b'm') {
            0x0001u16
        } else if (w == 0x68706c61u32) && (c4 == b'a') {
            0x0002u16
        } else if (w == 0x69637361u32) && (c4 == b'i') {
            0x0004u16
        } else if (w == 0x6e616c62u32) && (c4 == b'k') {
            0x0008u16
        } else if (w == 0x72746e63u32) && (c4 == b'l') {
            0x0010u16
        } else if (w == 0x69676964u32) && (c4 == b't') {
            0x0020u16
        } else if (w == 0x70617267u32) && (c4 == b'h') {
            0x0040u16
        } else if (w == 0x65776f6cu32) && (c4 == b'r') {
            0x0080u16
        } else if (w == 0x6e697270u32) && (c4 == b't') {
            0x0100u16
        } else if (w == 0x636e7570u32) && (c4 == b't') {
            0x0200u16
        } else if (w == 0x63617073u32) && (c4 == b'e') {
            0x0400u16
        } else if (w == 0x65707075u32) && (c4 == b'r') {
            0x0800u16
        } else {
            0u16
        }
    } else if (n == 4usize) {
        if (w == 0x64726f77u32) {
            0x1000u16
        } else {
            0u16
        }
    } else if (w == 0x67696478u32) && ((name)[4usize] == b'i') && ((name)[5usize] == b't') {
        0x2000u16
    } else {
        0u16
    };
    if (matches!(case_mode, CaseMode::Insensitive)) && ((m == 0x0080u16) || (m == 0x0800u16)) {
        0x0880u16
    } else {
        m
    }
}

// pkg/walk/glob/class.blood:52
pub fn posix_class_span(
    mut pat: &[u8],
    mut from: usize,
    mut pe: usize,
) -> Option<(usize, usize, usize)> {
    let mut j: usize = from;
    while ((j + 1usize) < pe) {
        if ((pat)[j] == 58u8) && ((pat)[(j + 1usize)] == 93u8) {
            return Some((from, j, (j + 2usize)));
        };
        if ((pat)[j] == 93u8) {
            return None;
        };
        j = (j + 1usize);
    }
    None
}

// pkg/walk/glob/class.blood:66
pub fn skip_class(mut s: &[u8], mut open: usize, mut end: usize) -> usize {
    let mut i: usize = (open + 1usize);
    if (i >= end) {
        return (open + 1usize);
    };
    if (((s)[i] == b'!') || ((s)[i] == 94u8)) {
        i = (i + 1usize);
    };
    let mut first: bool = true;
    while (i < end) {
        if ((s)[i] == b'[') && ((i + 1usize) < end) && ((s)[(i + 1usize)] == b':') {
            if let Some(sp) = (posix_class_span(s, (i + 2usize), end)) {
                i = sp.2;
                first = false;
                continue;
            };
        };
        let mut b: u8 = (s)[i];
        if !(first) && (b == b']') {
            return (i + 1usize);
        };
        first = false;
        i = if (b == b'\\') && ((i + 1usize) < end) {
            (i + 2usize)
        } else {
            (i + 1usize)
        };
        if ((i + 1usize) < end) && ((s)[i] == b'-') && ((s)[(i + 1usize)] != b']') {
            i = (i + 1usize);
            i = if ((s)[i] == b'\\') && ((i + 1usize) < end) {
                (i + 2usize)
            } else {
                (i + 1usize)
            };
        };
    }
    (open + 1usize)
}

// pkg/walk/glob/class.blood:96
#[inline]
pub fn trailing_bs_odd(mut pat: &[u8], mut ps: usize, mut pe: usize) -> bool {
    let mut bs: usize = 0usize;
    let mut k: usize = pe;
    while (k > ps) && ((pat)[(k - 1usize)] == 92u8) {
        bs = (bs + 1usize);
        k = (k - 1usize);
    }
    ((bs & 1usize) == 1usize)
}

// pkg/walk/glob/class.blood:109
pub fn pat_seg_end(mut pat: &[u8], mut from: usize) -> usize {
    let mut i: usize = from;
    let mut n: usize = pat.len();
    while (i < n) {
        let mut b: u8 = (pat)[i];
        if (b == b'/') {
            return i;
        };
        if (b == b'[') {
            i = skip_class(pat, i, n);
            continue;
        };
        if (b == b'\\') && ((i + 1usize) < n) && ((pat)[(i + 1usize)] != 47u8) {
            i = (i + 2usize);
            continue;
        };
        i = (i + 1usize);
    }
    n
}

// pkg/walk/glob/class.blood:130
pub fn pat_leaf_start(mut pat: &str, mut from: usize) -> usize {
    let mut seg: usize = from;
    let mut n: usize = (*pat).len();
    while (seg < n) {
        let mut end: usize = pat_seg_end((pat).as_bytes(), seg);
        if (end >= n) {
            return seg;
        };
        seg = (end + 1usize);
    }
    seg
}

// pkg/walk/glob/class.blood:143
#[inline]
pub fn seg_end_bytes(mut s: &[u8], mut from: usize) -> usize {
    let mut n: usize = s.len();
    if (from <= n) && ((n - from) >= 32usize) {
        return std_bytes_find_byte(&(s), from, n, b'/');
    };
    let mut i: usize = from;
    while (i < n) && ((s)[i] != b'/') {
        i += 1usize;
    }
    i
}

// pkg/walk/glob/class.blood:152
#[inline]
pub fn byte_eq(mut tb: u8, mut pb: u8, mut case_mode: CaseMode) -> bool {
    if let CaseMode::Insensitive = (case_mode) {
        (std_text_ascii_lower(tb) == std_text_ascii_lower(pb))
    } else {
        (tb == pb)
    }
}

// pkg/walk/glob/class.blood:161
#[inline]
pub fn in_range(mut tb: u8, mut lo: u8, mut hi: u8, mut case_mode: CaseMode) -> bool {
    if (tb >= lo) && (tb <= hi) {
        return true;
    };
    if !(matches!(case_mode, CaseMode::Insensitive)) {
        return false;
    };
    if std_text_is_ascii_alpha(tb) {
        let mut alt: u8 = (tb ^ 32u8);
        return ((alt >= lo) && (alt <= hi));
    };
    false
}

// pkg/walk/glob/class.blood:176
#[inline]
pub fn match_class(
    mut pat: &[u8],
    mut open: usize,
    mut pe: usize,
    mut tb: u8,
    mut case_mode: CaseMode,
) -> ClassStep {
    match_class_impl(pat, open, pe, tb, case_mode, false)
}

// pkg/walk/glob/class.blood:181
pub fn match_class_impl(
    mut pat: &[u8],
    mut open: usize,
    mut pe: usize,
    mut tb: u8,
    mut case_mode: CaseMode,
    mut allow_slash: bool,
) -> ClassStep {
    let mut i: usize = (open + 1usize);
    if (i >= pe) {
        return ClassStep::Literal;
    };
    let mut negate: bool = (((pat)[i] == 33u8) || ((pat)[i] == 94u8));
    if negate {
        i = (i + 1usize);
    };
    if (i >= pe) {
        return ClassStep::Literal;
    };
    let mut first: bool = true;
    let mut found: bool = false;
    let mut bad_range: bool = false;
    while (i < pe) {
        if !(first) && ((pat)[i] == 93u8) {
            if bad_range {
                return ClassStep::NoMatch;
            };
            let mut ok: bool =
                ((allow_slash || (tb != 47u8)) && (if negate { !(found) } else { found }));
            return if ok {
                ClassStep::Matched { next: (i + 1usize) }
            } else {
                ClassStep::NoMatch
            };
        };
        first = false;
        if ((pat)[i] == 91u8) && ((i + 1usize) < pe) && ((pat)[(i + 1usize)] == 58u8) {
            if let Some(sp) = (posix_class_span(pat, (i + 2usize), pe)) {
                if !(found) && (tb < 128u8) {
                    let mut pm: u16 = posix_class_mask(&(&(pat)[sp.0..sp.1]), case_mode);
                    if (((POSIX_LUT)[(tb as usize)] & pm) != 0u16) {
                        found = true;
                    };
                };
                i = sp.2;
                continue;
            };
        };
        let mut lo: u8 = if ((pat)[i] == 92u8) && ((i + 1usize) < pe) {
            let mut v: u8 = (pat)[(i + 1usize)];
            i = (i + 2usize);
            v
        } else {
            let mut v: u8 = (pat)[i];
            i = (i + 1usize);
            v
        };
        if ((i + 1usize) < pe) && ((pat)[i] == 45u8) && ((pat)[(i + 1usize)] != 93u8) {
            i = (i + 1usize);
            let mut hi: u8 = if ((pat)[i] == 92u8) && ((i + 1usize) < pe) {
                let mut v: u8 = (pat)[(i + 1usize)];
                i = (i + 2usize);
                v
            } else {
                let mut v: u8 = (pat)[i];
                i = (i + 1usize);
                v
            };
            if (lo > hi) {
                bad_range = true;
            } else if in_range(tb, lo, hi, case_mode) {
                found = true;
            };
        } else if byte_eq(tb, lo, case_mode) {
            found = true;
        };
    }
    ClassStep::Literal
}

// pkg/walk/glob/class.blood:246
#[inline]
pub fn seg_match(
    mut pat: &[u8],
    mut ps: usize,
    mut pe: usize,
    mut text: &[u8],
    mut ts: usize,
    mut te: usize,
    mut case_mode: CaseMode,
) -> bool {
    seg_match_impl(pat, ps, pe, text, ts, te, case_mode, false)
}

// pkg/walk/glob/class.blood:251
pub fn seg_match_impl(
    mut pat: &[u8],
    mut ps: usize,
    mut pe: usize,
    mut text: &[u8],
    mut ts: usize,
    mut te: usize,
    mut case_mode: CaseMode,
    mut allow_slash: bool,
) -> bool {
    let mut fold: bool = matches!(case_mode, CaseMode::Insensitive);
    let mut p: usize = ps;
    let mut t: usize = ts;
    let mut star_next: usize = (pe + 1usize);
    let mut at: usize = ts;
    {
        loop {
            if (p < pe) && ((pat)[p] == 42u8) {
                p = (p + 1usize);
                while (p < pe) && ((pat)[p] == 42u8) {
                    p = (p + 1usize);
                }
                if (p >= pe) {
                    return true;
                };
                star_next = p;
                at = t;
                let mut next_c: u8 = (pat)[p];
                if (next_c != 63u8) && (next_c != 91u8) && (next_c != 92u8) {
                    t = find_byte_ci(text, t, te, next_c, fold);
                    if (t >= te) {
                        return false;
                    };
                    at = t;
                    p = (p + 1usize);
                    t = (t + 1usize);
                };
                continue;
            };
            if (p < pe) && (t < te) {
                let mut c: u8 = (pat)[p];
                let mut tb: u8 = (text)[t];
                if (c == 63u8) {
                    p = (p + 1usize);
                    t = (t + 1usize);
                    continue;
                };
                if (c == b'\\') {
                    if ((p + 1usize) >= pe) {
                        return false;
                    };
                    if byte_eq(tb, (pat)[(p + 1usize)], case_mode) {
                        p = (p + 2usize);
                        t = (t + 1usize);
                        continue;
                    };
                } else if (c == b'[') {
                    match match_class_impl(pat, p, pe, tb, case_mode, allow_slash) {
                        ClassStep::Matched { next: next } => {
                            p = next;
                            t = (t + 1usize);
                            continue;
                        }
                        ClassStep::Literal => {
                            if (tb == 91u8) {
                                p = (p + 1usize);
                                t = (t + 1usize);
                                continue;
                            };
                        }
                        ClassStep::NoMatch => (),
                    };
                } else if byte_eq(tb, c, case_mode) {
                    p = (p + 1usize);
                    t = (t + 1usize);
                    continue;
                };
            };
            if (p >= pe) && (t >= te) {
                return true;
            };
            if ((star_next > pe) || (at >= te)) {
                return false;
            };
            at = (at + 1usize);
            p = star_next;
            let mut sc: u8 = (pat)[p];
            if (sc != 63u8) && (sc != 91u8) && (sc != 92u8) {
                at = find_byte_ci(text, at, te, sc, fold);
                if (at >= te) {
                    return false;
                };
                t = (at + 1usize);
                p = (p + 1usize);
            } else {
                t = at;
            };
        }
    }
}

// pkg/walk/glob/class.blood:329
#[inline]
pub fn find_byte_ci(
    mut s: &[u8],
    mut from: usize,
    mut to: usize,
    mut c: u8,
    mut fold: bool,
) -> usize {
    if ((from >= to) || (to > s.len())) {
        return to;
    };
    if !(fold) {
        if ((to - from) >= 32usize) {
            return std_bytes_find_byte(&(s), from, to, c);
        };
        let mut i: usize = from;
        while (i < to) && ((s)[i] != c) {
            i += 1usize;
        }
        return i;
    };
    let mut lo: u8 = (c | 32u8);
    let mut alpha: bool = ((lo >= 97u8) && (lo <= 122u8));
    if ((to - from) > 16usize) {
        return if alpha {
            std_bytes_find_byte2(&(s), from, to, lo, (lo ^ 32u8))
        } else {
            std_bytes_find_byte(&(s), from, to, c)
        };
    };
    let mut i: usize = from;
    if alpha {
        while (i < to) && (((s)[i] | 32u8) != lo) {
            i += 1usize;
        }
    } else {
        while (i < to) && ((s)[i] != c) {
            i += 1usize;
        }
    };
    i
}

// pkg/walk/glob/class.blood:350
#[inline]
pub fn leaf_start(mut rel: &str, mut sub: usize) -> usize {
    let mut k: usize = (*rel).len();
    while (k > sub) {
        if ((rel).as_bytes()[(k - 1usize)] == b'/') {
            break;
        };
        k -= 1usize;
    }
    k
}

// pkg/walk/glob/class.blood:358
#[inline]
pub fn leaf_start_bytes(mut rel: &[u8], mut sub: usize) -> usize {
    let mut k: usize = rel.len();
    while (k > sub) {
        if ((rel)[(k - 1usize)] == 47u8) {
            break;
        };
        k -= 1usize;
    }
    k
}
