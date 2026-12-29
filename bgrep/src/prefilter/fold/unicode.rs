// Ported from apps/bgrep/prefilter/fold/unicode.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter/fold/unicode.blood:7
#[inline]
pub fn is_uni_fold_ascii(mut b: u8) -> bool {
    ((((b == 115u8) || (b == 83u8)) || (b == 107u8)) || (b == 75u8))
}

// apps/bgrep/prefilter/fold/unicode.blood:12
pub fn needs_uni_fold(mut needle: &[u8]) -> bool {
    for i in 0..needle.len() {
        let mut b: u8 = (needle)[i];
        if ((b >= 128u8) || is_uni_fold_ascii(b)) {
            return true;
        };
    }
    false
}

// apps/bgrep/prefilter/fold/unicode.blood:21
pub fn needle_sk_flags(mut needle: &[u8]) -> (bool, bool) {
    let mut has_s: bool = false;
    let mut has_k: bool = false;
    for i in 0..needle.len() {
        let mut b: u8 = (needle)[i];
        if ((b == 115u8) || (b == 83u8)) {
            has_s = true;
        } else if ((b == 107u8) || (b == 75u8)) {
            has_k = true;
        };
    }
    (has_s, has_k)
}

// apps/bgrep/prefilter/fold/unicode.blood:33
pub fn next_ascii_fold_twin_for(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut want_s: bool,
    mut want_k: bool,
) -> usize {
    if ((!(want_s) && !(want_k)) || (to > data.len())) {
        return if (to <= data.len()) { to } else { data.len() };
    };
    let mut at: usize = if (from < 1) { 1 } else { from };
    while (at < to) {
        let mut p: usize = if want_s && want_k {
            std_bytes_find_byte2(&(data), at, to, 0xBFu8, 0xAAu8)
        } else if want_s {
            std_bytes_find_byte(&(data), at, to, 0xBFu8)
        } else {
            std_bytes_find_byte(&(data), at, to, 0xAAu8)
        };
        if (p >= to) {
            return to;
        };
        if (((want_s && ((data)[p] == 0xBFu8)) && ((data)[(p - 1)] == 0xC5u8))
            || ((((want_k && ((data)[p] == 0xAAu8)) && (p >= 2)) && ((data)[(p - 1)] == 0x84u8))
                && ((data)[(p - 2)] == 0xE2u8)))
        {
            return p;
        };
        at = (p + 1);
    }
    to
}

// apps/bgrep/prefilter/fold/unicode.blood:54
pub fn next_ascii_fold_twin(mut data: &[u8], mut from: usize, mut to: usize) -> usize {
    next_ascii_fold_twin_for(data, from, to, true, true)
}

// apps/bgrep/prefilter/fold/unicode.blood:60
pub fn data_has_ascii_fold_twin(mut data: &[u8]) -> bool {
    (next_ascii_fold_twin_for(data, 1, data.len(), true, true) < data.len())
}

// apps/bgrep/prefilter/fold/unicode.blood:65
pub fn any_needs_uni_fold(mut needles: &Vec<Vec<u8>>) -> bool {
    for i in 0..(*needles).len() {
        if needs_uni_fold(&(((*needles)[i]).as_slice())) {
            return true;
        };
    }
    false
}

// apps/bgrep/prefilter/fold/unicode.blood:73
pub fn all_needles_ascii(mut needles: &Vec<Vec<u8>>) -> bool {
    for i in 0..(*needles).len() {
        if !(std_bytes_is_ascii(&(((*needles)[i]).as_slice()))) {
            return false;
        };
    }
    true
}

// apps/bgrep/prefilter/fold/unicode.blood:82
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct DecodedScalar {
    pub scalar: u32,
    pub width: usize,
}

// apps/bgrep/prefilter/fold/unicode.blood:86
#[inline]
pub fn decode_utf8_at(mut d: &[u8], mut at: usize) -> DecodedScalar {
    let Some(dec) = std_bytes_decode_utf8_at(d, at) else {
        return DecodedScalar {
            scalar: 0,
            width: 0,
        };
    };
    DecodedScalar {
        scalar: dec.c,
        width: dec.len(),
    }
}

// apps/bgrep/prefilter/fold/unicode.blood:93
#[inline]
pub fn decode_utf8_before(mut d: &[u8], mut end: usize) -> DecodedScalar {
    if (end == 0) {
        return DecodedScalar {
            scalar: 0u32,
            width: 0,
        };
    };
    let mut last: u8 = (d)[(end - 1)];
    if (last < 128u8) {
        return DecodedScalar {
            scalar: (last as u32),
            width: 1,
        };
    };
    let mut start: usize = (end - 1);
    let mut back: usize = 0;
    while (start > 0) && (back < 3) && (((d)[start] & 192u8) == 128u8) {
        start = (start - 1);
        back = (back + 1);
    }
    let mut dec: DecodedScalar = decode_utf8_at(d, start);
    if (dec.width > 0) && ((start + dec.width) == end) {
        dec
    } else {
        DecodedScalar {
            scalar: 0u32,
            width: 0,
        }
    }
}

// apps/bgrep/prefilter/fold/unicode.blood:109
#[inline]
pub fn fold_u32(mut c: u32) -> u32 {
    if (c >= 65u32) && (c <= 90u32) {
        (c + 32u32)
    } else if (c < 128u32) {
        c
    } else if (c < 1114112u32) && ((c < 55296u32) || (c > 57343u32)) {
        std_text_fold_char(&(BChar { value: c }))
    } else {
        c
    }
}

// apps/bgrep/prefilter/fold/unicode.blood:125
#[derive(Clone, Debug, PartialEq)]
pub struct FoldNeedle {
    pub scalars: Vec<u32>,
    pub ascii: Vec<u8>,
    pub exact_val: Vec<u8>,
    pub exact_mask: Vec<u8>,
    pub anchor_b0: u8,
    pub anchor_b1: u8,
    pub anchor_min_off: usize,
    pub anchor_max_off: usize,
    pub sec_b0: u8,
    pub sec_b1: u8,
    pub sec_off: usize,
    pub min_len: usize,
    pub pair_first: usize,
    pub pair_second: usize,
    pub has_pair: bool,
    pub has_sec: bool,
    pub has_anchor: bool,
}

// apps/bgrep/prefilter/fold/unicode.blood:145
pub fn anchor_byte_score(mut b: u8) -> usize {
    if (b < 128u8) {
        return (((rx_BYTE_FREQ)[(b as usize)] as usize) * 8usize);
    };
    if (b < 192u8) {
        return 1usize;
    };
    if (((b == 194u8) || (b == 195u8)) || (b == 226u8)) {
        return 4usize;
    };
    2usize
}

// apps/bgrep/prefilter/fold/unicode.blood:152
pub fn fold_class_members(mut fc: u32, mut folds: &[rx_Fold]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::<u32>::with_capacity(4);
    (out).push(fc);
    if (fc < 128u32) {
        if (fc >= 97u32) && (fc <= 122u32) {
            (out).push((fc - 32u32));
        };
        if (fc == 115u32) {
            (out).push(0x017Fu32);
        };
        if (fc == 107u32) {
            (out).push(0x212Au32);
        };
        return out.clone();
    };
    let mut key: usize = (fc as usize);
    for i in 0..folds.len() {
        let mut f: rx_Fold = (folds)[i];
        if (f.folded == key) && (f.plain != key) {
            let mut p: u32 = (f.plain as u32);
            let mut dup: bool = 'done: {
                for k in 0..(out).len() {
                    if ((out)[k] == p) {
                        break 'done true;
                    };
                }
                { false }
            };
            if !(dup) {
                (out).push(p);
            };
        };
    }
    out.clone()
}

// apps/bgrep/prefilter/fold/unicode.blood:174
pub fn build_fold_needle(mut needle: &[u8]) -> Option<FoldNeedle> {
    if (needle.len() == 0) {
        return None;
    };
    let mut scalars: Vec<u32> = Vec::<u32>::with_capacity(needle.len());
    let mut has_non_ascii: bool = false;
    let mut i: usize = 0;
    while (i < needle.len()) {
        let mut dec: DecodedScalar = decode_utf8_at(needle, i);
        if (dec.width == 0) {
            return None;
        };
        let mut fc: u32 = fold_u32(dec.scalar);
        if (fc >= 128u32) {
            has_non_ascii = true;
        };
        (scalars).push(fc);
        i = (i + dec.width);
    }
    let mut folds_buf: Vec<rx_Fold> = if has_non_ascii {
        rx_simple_folds()
    } else {
        Vec::<rx_Fold>::new()
    };
    let mut folds: &[rx_Fold] = (&(folds_buf)[0..(folds_buf).len()]);
    let mut exact_val: Vec<u8> = Vec::<u8>::with_capacity(needle.len());
    let mut exact_mask: Vec<u8> = Vec::<u8>::with_capacity(needle.len());
    let mut all_exact: bool = true;
    let mut has_anchor: bool = false;
    let mut anchor_b0: u8 = 0u8;
    let mut anchor_b1: u8 = 0u8;
    let mut anchor_min_off: usize = 0;
    let mut anchor_max_off: usize = 0;
    let mut best_score: usize = usize::MAX;
    let mut prefix_min: usize = 0;
    let mut prefix_max: usize = 0;
    for s in 0..(scalars).len() {
        let mut members: Vec<u32> = fold_class_members((scalars)[s], &(folds));
        let mut min_w: usize = 4;
        let mut max_w: usize = 0;
        for m in 0..(members).len() {
            let mut tmp: [u8; 4] = [0u8; 4];
            let mut w: usize = (std_bytes_encode_utf8_at(&mut (tmp), 0, (members)[m])).ok()?;
            if (w < min_w) {
                min_w = w;
            };
            if (w > max_w) {
                max_w = w;
            };
        }
        let mut cols: usize = if (min_w == max_w) { min_w } else { 1 };
        if (min_w != max_w) {
            all_exact = false;
        };
        let mut varying: usize = 0;
        for j in 0..cols {
            let mut cnt: usize = 0;
            let mut b0: u8 = 0u8;
            let mut b1: u8 = 0u8;
            for m in 0..(members).len() {
                let mut tmp: [u8; 4] = [0u8; 4];
                let mut _w: usize = (std_bytes_encode_utf8_at(&mut (tmp), 0, (members)[m])).ok()?;
                let mut b: u8 = (tmp)[j];
                if (cnt == 0) {
                    b0 = b;
                    cnt = 1;
                } else if (b != b0) {
                    if (cnt == 1) {
                        b1 = b;
                        cnt = 2;
                    } else if (b != b1) {
                        cnt = 3;
                        break;
                    };
                };
            }
            if ((cnt == 1) || (cnt == 2)) {
                let mut sb1: u8 = if (cnt == 1) { b0 } else { b1 };
                let mut score: usize = (anchor_byte_score(b0)
                    + (if (cnt == 2) {
                        anchor_byte_score(b1)
                    } else {
                        0usize
                    }));
                let mut slack: usize = (prefix_max - prefix_min);
                let mut best_slack: usize = (anchor_max_off - anchor_min_off);
                if ((!(has_anchor) || (score < best_score))
                    || ((score == best_score) && (slack < best_slack)))
                {
                    has_anchor = true;
                    anchor_b0 = b0;
                    anchor_b1 = sb1;
                    anchor_min_off = (prefix_min + j);
                    anchor_max_off = (prefix_max + j);
                    best_score = score;
                };
            };
            if all_exact {
                if (cnt == 1) {
                    (exact_val).push(b0);
                    (exact_mask).push(0u8);
                } else if (cnt == 2) {
                    let mut diff: u8 = (b0 ^ b1);
                    if (varying == 0) && ((diff & (diff - 1u8)) == 0u8) {
                        (exact_val).push((b0 | diff));
                        (exact_mask).push(diff);
                        varying = 1;
                    } else {
                        all_exact = false;
                    };
                } else {
                    all_exact = false;
                };
            };
        }
        if (min_w != max_w) && (min_w >= 2) {
            let mut tcnt: usize = 0;
            let mut tb0: u8 = 0u8;
            let mut tb1: u8 = 0u8;
            for m in 0..(members).len() {
                let mut tmp: [u8; 4] = [0u8; 4];
                let mut w: usize = (std_bytes_encode_utf8_at(&mut (tmp), 0, (members)[m])).ok()?;
                let mut b: u8 = (tmp)[(w - 1)];
                if (tcnt == 0) {
                    tb0 = b;
                    tcnt = 1;
                } else if (b != tb0) {
                    if (tcnt == 1) {
                        tb1 = b;
                        tcnt = 2;
                    } else if (b != tb1) {
                        tcnt = 3;
                        break;
                    };
                };
            }
            if ((tcnt == 1) || (tcnt == 2)) {
                let mut sb1: u8 = if (tcnt == 1) { tb0 } else { tb1 };
                let mut score: usize = (anchor_byte_score(tb0)
                    + (if (tcnt == 2) {
                        anchor_byte_score(tb1)
                    } else {
                        0usize
                    }));
                let mut lo_off: usize = ((prefix_min + min_w) - 1);
                let mut hi_off: usize = ((prefix_max + max_w) - 1);
                let mut slack: usize = (hi_off - lo_off);
                let mut best_slack: usize = (anchor_max_off - anchor_min_off);
                if ((!(has_anchor) || (score < best_score))
                    || ((score == best_score) && (slack < best_slack)))
                {
                    has_anchor = true;
                    anchor_b0 = tb0;
                    anchor_b1 = sb1;
                    anchor_min_off = lo_off;
                    anchor_max_off = hi_off;
                    best_score = score;
                };
            };
        };
        prefix_min = (prefix_min + min_w);
        prefix_max = (prefix_max + max_w);
    }
    let mut min_len: usize = prefix_min;
    let mut has_pair: bool = false;
    let mut pair_first: usize = 0;
    let mut pair_second: usize = 0;
    let mut has_sec: bool = false;
    let mut sec_b0: u8 = 0u8;
    let mut sec_b1: u8 = 0u8;
    let mut sec_off: usize = 0;
    if !(all_exact) {
        (exact_val).clear();
        (exact_mask).clear();
    } else if has_anchor && ((exact_val).len() >= 2) {
        let mut p: usize = anchor_min_off;
        let mut pv: u8 = (exact_val)[p];
        let mut pm: u8 = (exact_mask)[p];
        let mut other: usize = (exact_val).len();
        let mut obest: usize = usize::MAX;
        for q in 0..(exact_val).len() {
            if ((q == p) || (((exact_val)[q] == pv) && ((exact_mask)[q] == pm))) {
                continue;
            };
            let mut qv: u8 = (exact_val)[q];
            let mut qm: u8 = (exact_mask)[q];
            let mut corr: bool = (((((q + 1) == p) && (pv >= 128u8)) && (pv < 192u8))
                && ((qv == 194u8) || (qv == 195u8)));
            let mut base_s: usize = (anchor_byte_score(qv)
                + (if (qm != 0u8) {
                    anchor_byte_score((qv ^ qm))
                } else {
                    0usize
                }));
            let mut sc: usize = if corr { (base_s + 100000usize) } else { base_s };
            if (sc < obest) {
                obest = sc;
                other = q;
            };
        }
        if (other < (exact_val).len()) {
            has_pair = true;
            if (p < other) {
                pair_first = p;
                pair_second = other;
            } else {
                pair_first = other;
                pair_second = p;
            };
            has_sec = true;
            sec_off = other;
            sec_b0 = (exact_val)[other];
            sec_b1 = ((exact_val)[other] ^ (exact_mask)[other]);
        };
    };
    if !(has_sec) && has_anchor && (anchor_min_off == anchor_max_off) {
        let mut s_min: usize = 0;
        let mut s_max: usize = 0;
        let mut sbest: usize = usize::MAX;
        for s in 0..(scalars).len() {
            let mut members: Vec<u32> = fold_class_members((scalars)[s], &(folds));
            let mut min_w: usize = 4;
            let mut max_w: usize = 0;
            for m in 0..(members).len() {
                let mut tmp: [u8; 4] = [0u8; 4];
                let mut w: usize = (std_bytes_encode_utf8_at(&mut (tmp), 0, (members)[m])).ok()?;
                if (w < min_w) {
                    min_w = w;
                };
                if (w > max_w) {
                    max_w = w;
                };
            }
            if (s_min == s_max) && (min_w == max_w) {
                for j in 0..min_w {
                    let mut q: usize = (s_min + j);
                    if (q == anchor_min_off) {
                        continue;
                    };
                    let mut cnt: usize = 0;
                    let mut b0: u8 = 0u8;
                    let mut b1: u8 = 0u8;
                    for m in 0..(members).len() {
                        let mut tmp: [u8; 4] = [0u8; 4];
                        let mut _w: usize =
                            (std_bytes_encode_utf8_at(&mut (tmp), 0, (members)[m])).ok()?;
                        let mut b: u8 = (tmp)[j];
                        if (cnt == 0) {
                            b0 = b;
                            cnt = 1;
                        } else if (b != b0) {
                            if (cnt == 1) {
                                b1 = b;
                                cnt = 2;
                            } else if (b != b1) {
                                cnt = 3;
                                break;
                            };
                        };
                    }
                    if ((cnt == 1) || (cnt == 2)) {
                        let mut sb1: u8 = if (cnt == 1) { b0 } else { b1 };
                        let mut same_pair: bool = (((b0 == anchor_b0) && (sb1 == anchor_b1))
                            || ((b0 == anchor_b1) && (sb1 == anchor_b0)));
                        if same_pair {
                            continue;
                        };
                        let mut corr: bool = (((((q + 1) == anchor_min_off)
                            && (anchor_b0 >= 128u8))
                            && (anchor_b0 < 192u8))
                            && ((((b0 == 194u8) || (b0 == 195u8)) || (b0 == 206u8))
                                || (b0 == 207u8)));
                        let mut base_s: usize = (anchor_byte_score(b0)
                            + (if (cnt == 2) {
                                anchor_byte_score(sb1)
                            } else {
                                0usize
                            }));
                        let mut sc: usize = if corr { (base_s + 100000usize) } else { base_s };
                        if (sc < sbest) {
                            sbest = sc;
                            has_sec = true;
                            sec_off = q;
                            sec_b0 = b0;
                            sec_b1 = sb1;
                        };
                    };
                }
            };
            s_min = (s_min + min_w);
            s_max = (s_max + max_w);
        }
    };
    let mut ascii: Vec<u8> = Vec::<u8>::new();
    if std_bytes_is_ascii(needle)
        && (std_bytes_find_byte(&(needle), 0, needle.len(), NL) == needle.len())
    {
        for k in 0..needle.len() {
            (ascii).push((needle)[k]);
        }
    };
    Some(FoldNeedle {
        scalars: scalars.clone(),
        ascii: ascii.clone(),
        exact_val: exact_val.clone(),
        exact_mask: exact_mask.clone(),
        anchor_b0: anchor_b0,
        anchor_b1: anchor_b1,
        anchor_min_off: anchor_min_off,
        anchor_max_off: anchor_max_off,
        sec_b0: sec_b0,
        sec_b1: sec_b1,
        sec_off: sec_off,
        min_len: min_len,
        pair_first: pair_first,
        pair_second: pair_second,
        has_pair: has_pair,
        has_sec: has_sec,
        has_anchor: has_anchor,
    })
}
