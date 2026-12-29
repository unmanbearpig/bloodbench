// Ported from pkg/regex/pcre/atoms.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/atoms.blood:8
#[inline]
pub fn pcre_decode_utf8(mut hay: &[u8], mut pos: usize) -> (usize, usize) {
    if (pos >= hay.len()) {
        return (0, 0);
    };
    let mut b: u8 = (hay)[pos];
    if (b < 128u8) {
        return ((b as usize), 1);
    };
    let mut w: usize = match_utf8(hay, pos);
    if (w < 2) {
        return (0, 0);
    };
    let mut c1: usize = (((hay)[(pos + 1)] & 63u8) as usize);
    let mut sc: usize = if (w == 2) {
        ((((b & 31u8) as usize) << 6) | c1)
    } else if (w == 3) {
        (((((b & 15u8) as usize) << 12) | (c1 << 6)) | (((hay)[(pos + 2)] & 63u8) as usize))
    } else {
        ((((((b & 7u8) as usize) << 18) | (c1 << 12))
            | ((((hay)[(pos + 2)] & 63u8) as usize) << 6))
            | (((hay)[(pos + 3)] & 63u8) as usize))
    };
    (sc, w)
}

// pkg/regex/pcre/atoms.blood:30
#[inline]
pub fn pcre_prev_scalar(mut hay: &[u8], mut pos: usize) -> Option<usize> {
    if (pos == 0) {
        return None;
    };
    let mut p: usize = (pos - 1);
    let mut back: usize = 0;
    while (p > 0) && (back < 3) && (((hay)[p] & 192u8) == 128u8) {
        p -= 1;
        back += 1;
    }
    let mut w: usize = match_utf8(hay, p);
    if (w > 0) && ((p + w) == pos) {
        Some(p)
    } else {
        None
    }
}

// pkg/regex/pcre/atoms.blood:48
#[inline]
pub fn pcre_set_holds(mut s: &PcreSet, mut c: usize) -> bool {
    if (c < 64) {
        ((((*s).ascii_lo >> c) & 1usize) != 0)
    } else if (c < 128) {
        ((((*s).ascii_hi >> (c - 64)) & 1usize) != 0)
    } else {
        let mut lo: usize = 0;
        let mut hi: usize = ((*s).wide).len();
        while (lo < hi) {
            let mut mid: usize = ((lo + hi) >> 1);
            let mut r: Chars = ((*s).wide)[mid];
            if (c < r.lo) {
                hi = mid;
            } else if (c >= r.hi) {
                lo = (mid + 1);
            } else {
                return true;
            };
        }
        false
    }
}

// pkg/regex/pcre/atoms.blood:75
#[inline]
pub fn pcre_set_byte_units(mut s: &PcreSet) -> bool {
    let mut n: usize = ((*s).wide).len();
    if (n == 0) {
        return false;
    };
    (((((*s).wide)[0]).lo >= PAT_RAW_BASE) && ((((*s).wide)[(n - 1)]).hi <= PAT_RAW_END))
}

// pkg/regex/pcre/atoms.blood:85
#[inline(always)]
pub fn pcre_set_unit(mut s: &PcreSet, mut hay: &[u8], mut pos: usize) -> usize {
    if (pos >= hay.len()) {
        return 0;
    };
    let mut b: u8 = (hay)[pos];
    if (b < 128u8) {
        if pcre_set_holds_ascii(&(*s), b) { 1 } else { 0 }
    } else if (((*s).wide).len() == 0) {
        0
    } else if pcre_set_holds(&(*s), ((PAT_RAW_BASE + (b as usize)) - 128)) {
        1
    } else {
        let (sc_val, w): (usize, usize) = pcre_decode_utf8(hay, pos);
        if (w > 0) && pcre_set_holds(&(*s), sc_val) {
            w
        } else {
            0
        }
    }
}

// pkg/regex/pcre/atoms.blood:104
#[inline]
pub fn pcre_set_prev_unit(mut s: &PcreSet, mut hay: &[u8], mut pos: usize) -> usize {
    if (pos == 0) {
        return 0;
    };
    let mut b: u8 = (hay)[(pos - 1)];
    if (b < 128u8) {
        if pcre_set_holds_ascii(&(*s), b) { 1 } else { 0 }
    } else if (((*s).wide).len() == 0) {
        0
    } else if pcre_set_holds(&(*s), ((PAT_RAW_BASE + (b as usize)) - 128)) {
        1
    } else {
        match pcre_prev_scalar(hay, pos) {
            Some(prev) => {
                let (sc_val, w): (usize, usize) = pcre_decode_utf8(hay, prev);
                if (w > 0) && pcre_set_holds(&(*s), sc_val) {
                    w
                } else {
                    0
                }
            }
            None => 0,
        }
    }
}

// pkg/regex/pcre/atoms.blood:127
pub fn pcre_raw_byte(mut s: &Set) -> Option<u8> {
    if (((*s).ranges).len() != 1) {
        return None;
    };
    let mut r: Chars = ((*s).ranges)[0];
    if (r.hi != (r.lo + 1)) {
        return None;
    };
    pat_raw_code_to_byte(r.lo)
}

// pkg/regex/pcre/atoms.blood:135
pub fn pcre_fold_scalar(mut folds: &Vec<Fold>, mut c: usize) -> usize {
    if (c < 128) {
        return (std_text_ascii_lower((c as u8)) as usize);
    };
    let mut lo: usize = 0;
    let mut hi: usize = (*folds).len();
    while (lo < hi) {
        let mut mid: usize = ((lo + hi) >> 1);
        let mut f: Fold = (*folds)[mid];
        if (c < f.plain) {
            hi = mid;
        } else if (c > f.plain) {
            lo = (mid + 1);
        } else {
            return f.folded;
        };
    }
    c
}

// pkg/regex/pcre/atoms.blood:162
#[inline]
pub fn pcre_grapheme_end(
    mut hay: &[u8],
    mut pos: usize,
    mut unicode: bool,
    mut in_bt: bool,
    mut sc: &mut PcreScratch,
) -> ScanStep {
    if (pos >= hay.len()) {
        return ScanStep::Miss;
    };
    let mut b0: u8 = (hay)[pos];
    if !(unicode) {
        if (b0 == 13u8) && ((pos + 1) < hay.len()) && ((hay)[(pos + 1)] == 10u8) {
            return ScanStep::Hit { end: (pos + 2) };
        };
        return ScanStep::Hit { end: (pos + 1) };
    };
    if (b0 < 128u8) {
        if (b0 == 13u8) {
            if ((pos + 1) < hay.len()) && ((hay)[(pos + 1)] == 10u8) {
                return ScanStep::Hit { end: (pos + 2) };
            };
            return ScanStep::Hit { end: (pos + 1) };
        };
        if (((b0 == 10u8) || (b0 < 32u8)) || (b0 == 127u8)) {
            return ScanStep::Hit { end: (pos + 1) };
        };
        if (((pos + 1) >= hay.len()) || ((hay)[(pos + 1)] < 128u8)) {
            return ScanStep::Hit { end: (pos + 1) };
        };
    };
    let (c0, w0): (usize, usize) = pcre_decode_utf8(hay, pos);
    if (w0 == 0) {
        return ScanStep::Miss;
    };
    let mut g0: u8 = gcb_kind((c0 as u32));
    if (g0 == 1u8) {
        if ((pos + 1) < hay.len()) && ((hay)[(pos + 1)] == 10u8) {
            return ScanStep::Hit { end: (pos + 2) };
        };
        return ScanStep::Hit { end: (pos + 1) };
    };
    if ((g0 == 2u8) || (g0 == 3u8)) {
        return ScanStep::Hit { end: (pos + w0) };
    };
    let mut cur: usize = (pos + w0);
    let mut prev: u8 = g0;
    let mut ri_odd: bool = (g0 == 5u8);
    let mut ep_chain: bool = (g0 == 14u8);
    let mut ep_zwj: bool = false;
    let mut scanned: usize = 0;
    let mut conj_cons: bool = (incb_kind((c0 as u32)) == 1u8);
    let mut conj_linker: bool = false;
    while (cur < hay.len()) {
        if !(pcre_charge_scan(&mut (*sc), scanned, in_bt)) {
            return ScanStep::OverBudget;
        };
        scanned += 1;
        let (c, w): (usize, usize) = pcre_decode_utf8(hay, cur);
        if (w == 0) {
            break;
        };
        let mut g: u8 = gcb_kind((c as u32));
        if (((g == 1u8) || (g == 2u8)) || (g == 3u8)) {
            break;
        };
        let mut incb: u8 = incb_kind((c as u32));
        let mut keep: bool = if (incb == 1u8) && conj_cons && conj_linker {
            true
        } else if (prev == 9u8) && ((((g == 9u8) || (g == 10u8)) || (g == 12u8)) || (g == 13u8)) {
            true
        } else if ((prev == 12u8) || (prev == 10u8)) && ((g == 10u8) || (g == 11u8)) {
            true
        } else if ((prev == 13u8) || (prev == 11u8)) && (g == 11u8) {
            true
        } else if (((g == 6u8) || (g == 4u8)) || (g == 7u8)) {
            true
        } else if (prev == 8u8) {
            true
        } else if ep_zwj && (g == 14u8) {
            true
        } else if (prev == 5u8) && ri_odd && (g == 5u8) {
            true
        } else {
            false
        };
        if !(keep) {
            break;
        };
        if (incb == 1u8) {
            conj_cons = true;
            conj_linker = false;
        } else if (incb == 2u8) {
            if conj_cons {
                conj_linker = true;
            };
        } else if (incb != 3u8) {
            conj_cons = false;
            conj_linker = false;
        };
        ep_zwj = (ep_chain && (g == 4u8));
        ep_chain = ((g == 14u8) || (ep_chain && (g == 6u8)));
        ri_odd = if (g == 5u8) { !(ri_odd) } else { false };
        prev = g;
        cur += w;
    }
    ScanStep::Hit { end: cur }
}

// pkg/regex/pcre/atoms.blood:247
pub fn pcre_check_anchor(
    mut kind: PcreAnchor,
    mut hay: &[u8],
    mut pos: usize,
    mut search_start: usize,
) -> bool {
    match kind {
        PcreAnchor::StartText => (pos == 0),
        PcreAnchor::StartSearch => (pos == search_start),
        PcreAnchor::EndText => (pos == hay.len()),
        PcreAnchor::EndTextOptNl { crlf: crlf } => {
            (((pos == hay.len())
                || (((pos + 1) == hay.len())
                    && ((((hay)[pos] == b'\n')
                        && !((crlf && (pos > 0)) && ((hay)[(pos - 1)] == b'\r')))
                        || (crlf && ((hay)[pos] == b'\r')))))
                || (((crlf && ((pos + 2) == hay.len())) && ((hay)[pos] == b'\r'))
                    && ((hay)[(pos + 1)] == b'\n')))
        }
        PcreAnchor::StartLine => ((pos == 0) || ((hay)[(pos - 1)] == b'\n')),
        PcreAnchor::EndLine => ((pos == hay.len()) || ((hay)[pos] == b'\n')),
        PcreAnchor::StartLineCrlf => {
            (((pos == 0) || ((hay)[(pos - 1)] == b'\n'))
                || (((hay)[(pos - 1)] == b'\r') && ((pos == hay.len()) || ((hay)[pos] != b'\n'))))
        }
        PcreAnchor::EndLineCrlf => {
            (((pos == hay.len()) || ((hay)[pos] == b'\r'))
                || (((hay)[pos] == b'\n') && ((pos == 0) || ((hay)[(pos - 1)] != b'\r'))))
        }
    }
}

// pkg/regex/pcre/atoms.blood:266
#[inline]
pub fn pcre_set_holds_ascii(mut s: &PcreSet, mut b: u8) -> bool {
    let mut c: usize = (b as usize);
    if (c < 64) {
        ((((*s).ascii_lo >> c) & 1usize) != 0)
    } else {
        ((((*s).ascii_hi >> (c - 64)) & 1usize) != 0)
    }
}

// pkg/regex/pcre/atoms.blood:280
#[inline(always)]
pub fn pcre_check_word_bound(
    mut s: &PcreSet,
    mut negate: bool,
    mut hay: &[u8],
    mut pos: usize,
) -> bool {
    let mut unicode: bool = (((*s).wide).len() > 0);
    let mut left_valid: bool = true;
    let mut left_word: bool = if (pos == 0) {
        false
    } else {
        let mut lb: u8 = (hay)[(pos - 1)];
        if (lb < 128u8) {
            pcre_set_holds_ascii(&(*s), lb)
        } else if !(unicode) {
            false
        } else {
            match pcre_prev_scalar(hay, pos) {
                Some(prev) => {
                    let (sc, w): (usize, usize) = pcre_decode_utf8(hay, prev);
                    if (w > 0) {
                        pcre_set_holds(&(*s), sc)
                    } else {
                        left_valid = false;
                        false
                    }
                }
                None => {
                    left_valid = false;
                    false
                }
            }
        }
    };
    let mut right_valid: bool = true;
    let mut right_word: bool = if (pos >= hay.len()) {
        false
    } else {
        let mut rb: u8 = (hay)[pos];
        if (rb < 128u8) {
            pcre_set_holds_ascii(&(*s), rb)
        } else if !(unicode) {
            false
        } else {
            let (sc, w): (usize, usize) = pcre_decode_utf8(hay, pos);
            if (w > 0) {
                pcre_set_holds(&(*s), sc)
            } else {
                right_valid = false;
                false
            }
        }
    };
    let mut bound: bool = (left_word != right_word);
    if negate {
        (((!(unicode) || left_valid) || right_valid) && !(bound))
    } else {
        bound
    }
}

// pkg/regex/pcre/atoms.blood:328
#[inline]
pub fn pcre_match_backref(
    mut m: &PcreMatcher,
    mut hay: &[u8],
    mut pos: usize,
    mut lo_opt: Option<usize>,
    mut hi_opt: Option<usize>,
    mut icase: bool,
    mut unicode: bool,
    mut in_bt: bool,
    mut sc: &mut PcreScratch,
) -> ScanStep {
    let Some(lo) = (lo_opt) else {
        return ScanStep::Miss;
    };
    let Some(hi) = (hi_opt) else {
        return ScanStep::Miss;
    };
    if (hi < lo) {
        return ScanStep::Miss;
    };
    let mut len: usize = (hi - lo);
    if !(icase) {
        if ((pos + len) > hay.len()) {
            return ScanStep::Miss;
        };
        for k in 0..len {
            if !(pcre_charge_scan(&mut (*sc), k, in_bt)) {
                return ScanStep::OverBudget;
            };
            if ((hay)[(lo + k)] != (hay)[(pos + k)]) {
                return ScanStep::Miss;
            };
        }
        return ScanStep::Hit { end: (pos + len) };
    };
    if !(unicode) {
        if ((pos + len) > hay.len()) {
            return ScanStep::Miss;
        };
        for k in 0..len {
            if !(pcre_charge_scan(&mut (*sc), k, in_bt)) {
                return ScanStep::OverBudget;
            };
            if (std_text_ascii_lower((hay)[(lo + k)]) != std_text_ascii_lower((hay)[(pos + k)])) {
                return ScanStep::Miss;
            };
        }
        return ScanStep::Hit { end: (pos + len) };
    };
    let mut p1: usize = lo;
    let mut p2: usize = pos;
    let mut work: usize = 0;
    while (p1 < hi) {
        if !(pcre_charge_scan(&mut (*sc), work, in_bt)) {
            return ScanStep::OverBudget;
        };
        work += 1;
        if (p2 >= hay.len()) {
            return ScanStep::Miss;
        };
        let mut b1: u8 = (hay)[p1];
        let mut b2: u8 = (hay)[p2];
        if (b1 < 128u8) && (b2 < 128u8) {
            if (std_text_ascii_lower(b1) != std_text_ascii_lower(b2)) {
                return ScanStep::Miss;
            };
            p1 += 1;
            p2 += 1;
        } else {
            let (c1, w1): (usize, usize) = pcre_decode_utf8(hay, p1);
            let (c2, w2): (usize, usize) = pcre_decode_utf8(hay, p2);
            if (((w1 == 0) || (w2 == 0)) || ((p1 + w1) > hi)) {
                return ScanStep::Miss;
            };
            if (pcre_fold_scalar(&((*m).folds), c1) != pcre_fold_scalar(&((*m).folds), c2)) {
                return ScanStep::Miss;
            };
            p1 += w1;
            p2 += w2;
        };
    }
    ScanStep::Hit { end: p2 }
}

// pkg/regex/pcre/atoms.blood:392
#[inline]
pub fn pcre_charge_scan(mut sc: &mut PcreScratch, mut work: usize, mut in_bt: bool) -> bool {
    (*sc).insns += 1;
    if ((*sc).insns >= PCRE_INSN_BUDGET) {
        return false;
    };
    if in_bt && ((work & PCRE_UNIT_MASK) == PCRE_UNIT_MASK) {
        (*sc).steps += 1;
        if ((*sc).steps >= PCRE_STEP_BUDGET) {
            return false;
        };
    };
    true
}
