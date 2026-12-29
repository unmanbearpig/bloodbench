// Ported from pkg/regex/pcre/scan.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/scan.blood:10
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreBreaks {
    pub nl: Option<usize>,
    pub cr: Option<usize>,
}

// pkg/regex/pcre/scan.blood:16
pub fn pcre_literal_nl_at(mut pattern: &str) -> Option<usize> {
    let mut breaks: PcreBreaks = pcre_literal_breaks(&(pattern));
    breaks.nl
}

// pkg/regex/pcre/scan.blood:22
pub fn pcre_literal_cr_at(mut pattern: &str) -> Option<usize> {
    let mut breaks: PcreBreaks = pcre_literal_breaks(&(pattern));
    breaks.cr
}

// pkg/regex/pcre/scan.blood:28
pub fn pcre_octal(mut pat: &str, mut start: usize) -> (usize, usize) {
    let mut at = start;
    let mut v: usize = 0;
    while (at < (*pat).len()) && ((at - start) < 3) {
        let mut b = (pat).as_bytes()[at];
        if ((b < b'0') || (b > b'7')) {
            break;
        };
        v = ((v * 8) + ((b - b'0') as usize));
        at += 1;
    }
    (at, v)
}

// pkg/regex/pcre/scan.blood:42
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreScanFrame {
    pub x_mode: bool,
    pub is_branch_reset: bool,
    pub base_caps: usize,
    pub max_caps: usize,
}

// pkg/regex/pcre/scan.blood:51
pub fn pcre_escape_scalar(
    mut pat: &str,
    mut bs: usize,
    mut in_class: bool,
    mut captures: usize,
) -> (usize, Option<u32>) {
    if ((bs + 1) >= (*pat).len()) {
        return ((*pat).len(), None);
    };
    let mut e: u8 = (pat).as_bytes()[(bs + 1)];
    if ((e == b'0') || ((in_class && (e >= b'1')) && (e <= b'7'))) {
        let (next, v) = pcre_octal(&(pat), (bs + 1));
        return (next, Some((v as u32)));
    };
    if (e >= b'1') && (e <= b'9') {
        let mut k: usize = (bs + 1);
        let mut n: usize = 0;
        let mut over: bool = false;
        while (k < (*pat).len()) && ((pat).as_bytes()[k] >= b'0') && ((pat).as_bytes()[k] <= b'9') {
            let mut d: usize = (((pat).as_bytes()[k] - b'0') as usize);
            if ((n > 65535) || (((n * 10) + d) > 65535)) {
                over = true;
            } else {
                n = ((n * 10) + d);
            };
            k += 1;
        }
        if (((n < 10) || (e >= b'8')) || (!(over) && (n <= captures))) {
            return (k, None);
        };
        let (next, v) = pcre_octal(&(pat), (bs + 1));
        return (next, Some((v as u32)));
    };
    if (e == b'r') {
        return ((bs + 2), Some(13u32));
    };
    if (e == b'n') {
        return ((bs + 2), Some(10u32));
    };
    if (e == b't') {
        return ((bs + 2), Some(9u32));
    };
    if (e == b'f') {
        return ((bs + 2), Some(12u32));
    };
    if (e == b'v') {
        return ((bs + 2), Some(11u32));
    };
    if (e == b'a') {
        return ((bs + 2), Some(7u32));
    };
    if (((e == b'x') || (e == b'u')) || (e == b'U')) {
        if ((bs + 2) < (*pat).len()) && ((pat).as_bytes()[(bs + 2)] == b'{') {
            if let Some(pair) = (pcre_braced_hex(&(pat), (bs + 2))) {
                let (nxt, v) = pair;
                return (nxt, Some(v));
            };
            return ((bs + 2), None);
        };
        let mut n: usize = if (e == b'x') {
            2
        } else if (e == b'u') {
            4
        } else {
            8
        };
        if let Some(v) = (pcre_hex_run(&(pat), (bs + 2), n)) {
            return (((bs + 2) + n), Some(v));
        };
        return ((bs + 2), None);
    };
    if ((e == b'p') || (e == b'P')) {
        if ((bs + 2) < (*pat).len()) && ((pat).as_bytes()[(bs + 2)] == b'{') {
            let mut k: usize = (bs + 3);
            while (k < (*pat).len()) && ((pat).as_bytes()[k] != b'}') {
                k += 1;
            }
            return (
                if (k < (*pat).len()) {
                    (k + 1)
                } else {
                    (*pat).len()
                },
                None,
            );
        };
        return (
            if ((bs + 3) <= (*pat).len()) {
                (bs + 3)
            } else {
                (*pat).len()
            },
            None,
        );
    };
    if (e >= 128u8) {
        return (((bs + 1) + std_text_scalar_len(e)), None);
    };
    if !(std_text_is_ascii_alpha(e)) && !(std_text_is_ascii_digit(e)) && (e != 95u8) {
        return ((bs + 2), Some((e as u32)));
    };
    ((bs + 2), None)
}

// pkg/regex/pcre/scan.blood:109
pub fn pcre_braced_hex(mut pat: &str, mut brace_at: usize) -> Option<(usize, u32)> {
    let mut k: usize = (brace_at + 1);
    let mut v: u32 = 0u32;
    let mut saw: bool = false;
    while (k < (*pat).len()) && ((pat).as_bytes()[k] != b'}') {
        let Some(hv) = (std_enc_hex_nibble((pat).as_bytes()[k])) else {
            return None;
        };
        saw = true;
        if (v <= 0x10FFFFu32) {
            v = ((v << 4u32) | (hv as u32));
        };
        k += 1;
    }
    if (!(saw) || (k >= (*pat).len())) {
        return None;
    };
    Some(((k + 1), v))
}

// pkg/regex/pcre/scan.blood:124
pub fn pcre_hex_run(mut pat: &str, mut start: usize, mut count: usize) -> Option<u32> {
    if ((start + count) > (*pat).len()) {
        return None;
    };
    let mut v: u32 = 0u32;
    for i in 0..count {
        let mut c: u8 = (pat).as_bytes()[(start + i)];
        let Some(hv) = (std_enc_hex_nibble(c)) else {
            return None;
        };
        v = ((v << 4u32) | (hv as u32));
    }
    Some(v)
}

// pkg/regex/pcre/scan.blood:135
pub fn pcre_literal_breaks(mut pat: &str) -> PcreBreaks {
    let mut nl: Option<usize> = None;
    let mut cr: Option<usize> = None;
    let mut cls_neg: Vec<bool> = Vec::<bool>::new();
    let mut cls_first: Vec<bool> = Vec::<bool>::new();
    let mut cls_prev: Option<u32> = None;
    let mut x_mode: bool = false;
    let mut x_stack: Vec<PcreScanFrame> = Vec::<PcreScanFrame>::new();
    let mut captures: usize = 0;
    let mut i: usize = 0;
    while (i < (*pat).len()) {
        let mut c: u8 = (pat).as_bytes()[i];
        let mut depth: usize = (cls_neg).len();
        if (depth > 0) {
            let mut is_neg: bool = (cls_neg)[(depth - 1)];
            let mut is_first: bool = (cls_first)[(depth - 1)];
            if (c == b']') && !(is_first) {
                let _ = (cls_neg).pop().ok_or(NotFound {});
                let _ = (cls_first).pop().ok_or(NotFound {});
                cls_prev = None;
                i += 1;
                continue;
            };
            (cls_first)[(depth - 1)] = false;
            if (c == b'[') && ((i + 1) < (*pat).len()) {
                let mut nb: u8 = (pat).as_bytes()[(i + 1)];
                if (((nb == b':') || (nb == b'.')) || (nb == b'=')) {
                    let mut j: usize = (i + 2);
                    while ((j + 1) < (*pat).len())
                        && !(((pat).as_bytes()[j] == nb) && ((pat).as_bytes()[(j + 1)] == b']'))
                    {
                        j += 1;
                    }
                    if ((j + 1) < (*pat).len()) {
                        cls_prev = None;
                        i = (j + 2);
                        continue;
                    };
                };
                cls_prev = Some(91u32);
                i += 1;
                continue;
            };
            if (c == b'\\') && ((i + 1) < (*pat).len()) && ((pat).as_bytes()[(i + 1)] == b'Q') {
                let mut emitted: bool = false;
                i += 2;
                while (i < (*pat).len()) {
                    if ((pat).as_bytes()[i] == b'\\')
                        && ((i + 1) < (*pat).len())
                        && ((pat).as_bytes()[(i + 1)] == b'E')
                    {
                        i += 2;
                        break;
                    };
                    let mut qb: u8 = (pat).as_bytes()[i];
                    let mut qsc: u32 = if (qb >= 128u8) {
                        (pat).scalar_at(i)
                    } else {
                        (qb as u32)
                    };
                    if !(is_neg) {
                        if (qb == 10u8) && (matches!(nl, None)) {
                            nl = Some(i);
                        };
                        if (qb == 13u8) && (matches!(cr, None)) {
                            cr = Some(i);
                        };
                    };
                    cls_prev = Some(qsc);
                    emitted = true;
                    i += if (qb >= 128u8) {
                        std_text_scalar_len(qb)
                    } else {
                        1
                    };
                }
                if !(emitted) {
                    (cls_first)[(depth - 1)] = is_first;
                };
                continue;
            };
            if (c == b'\\') && ((i + 1) < (*pat).len()) && ((pat).as_bytes()[(i + 1)] == b'E') {
                (cls_first)[(depth - 1)] = is_first;
                i += 2;
                continue;
            };
            if (c == b'-')
                && (matches!(cls_prev, Some(_)))
                && ((i + 1) < (*pat).len())
                && ((pat).as_bytes()[(i + 1)] != b']')
            {
                let (nxt, hi_opt): (usize, Option<u32>) = if ((pat).as_bytes()[(i + 1)] == b'\\') {
                    pcre_escape_scalar(&(pat), (i + 1), true, captures)
                } else if ((pat).as_bytes()[(i + 1)] >= 128u8) {
                    (
                        ((i + 1) + std_text_scalar_len((pat).as_bytes()[(i + 1)])),
                        Some((pat).scalar_at((i + 1))),
                    )
                } else {
                    ((i + 2), Some(((pat).as_bytes()[(i + 1)] as u32)))
                };
                if !(is_neg) {
                    if let Some(lo) = (cls_prev) {
                        if let Some(hi) = (hi_opt) {
                            if (lo <= 13u32) && (13u32 <= hi) && (matches!(cr, None)) {
                                cr = Some(i);
                            };
                            if (lo <= 10u32) && (10u32 <= hi) && (matches!(nl, None)) {
                                nl = Some(i);
                            };
                        };
                    };
                };
                cls_prev = None;
                i = nxt;
                continue;
            };
            if (c == b'\\') {
                let (nxt, sc_opt): (usize, Option<u32>) =
                    pcre_escape_scalar(&(pat), i, true, captures);
                if !(is_neg) {
                    if (matches!(sc_opt, Some(10u32))) && (matches!(nl, None)) {
                        nl = Some(i);
                    };
                    if (matches!(sc_opt, Some(13u32))) && (matches!(cr, None)) {
                        cr = Some(i);
                    };
                };
                cls_prev = sc_opt;
                i = nxt;
                continue;
            };
            if (c == b'\n') {
                if !(is_neg) && (matches!(nl, None)) {
                    nl = Some(i);
                };
                cls_prev = Some(10u32);
                i += 1;
                continue;
            };
            if (c == b'\r') {
                if !(is_neg) && (matches!(cr, None)) {
                    cr = Some(i);
                };
                cls_prev = Some(13u32);
                i += 1;
                continue;
            };
            if (c >= 128u8) {
                cls_prev = Some((pat).scalar_at(i));
                i += std_text_scalar_len(c);
            } else {
                cls_prev = Some((c as u32));
                i += 1;
            };
            continue;
        };
        if x_mode {
            if (c == b'#') {
                let mut k: usize = (i + 1);
                while (k < (*pat).len()) && ((pat).as_bytes()[k] != b'\n') {
                    k += 1;
                }
                i = if (k < (*pat).len()) {
                    (k + 1)
                } else {
                    (*pat).len()
                };
                continue;
            };
            if ((((((c == b' ') || (c == b'\t')) || (c == b'\n')) || (c == 11u8)) || (c == 12u8))
                || (c == b'\r'))
            {
                i += 1;
                continue;
            };
        };
        if (c == b'\\') {
            if ((i + 1) < (*pat).len()) && ((pat).as_bytes()[(i + 1)] == b'Q') {
                i += 2;
                while (i < (*pat).len()) {
                    if ((pat).as_bytes()[i] == b'\\')
                        && ((i + 1) < (*pat).len())
                        && ((pat).as_bytes()[(i + 1)] == b'E')
                    {
                        i += 2;
                        break;
                    };
                    if ((pat).as_bytes()[i] == b'\n') && (matches!(nl, None)) {
                        nl = Some(i);
                    };
                    if ((pat).as_bytes()[i] == b'\r') && (matches!(cr, None)) {
                        cr = Some(i);
                    };
                    i += 1;
                }
                continue;
            };
            let (nxt, sc_opt): (usize, Option<u32>) =
                pcre_escape_scalar(&(pat), i, false, captures);
            if (matches!(sc_opt, Some(10u32))) && (matches!(nl, None)) {
                nl = Some(i);
            };
            if (matches!(sc_opt, Some(13u32))) && (matches!(cr, None)) {
                cr = Some(i);
            };
            i = nxt;
            continue;
        };
        if (c == b'\n') {
            if let None = (nl) {
                nl = Some(i);
            };
            i += 1;
            continue;
        };
        if (c == b'\r') {
            if let None = (cr) {
                cr = Some(i);
            };
            i += 1;
            continue;
        };
        if (c == b'[') {
            let mut nxt: usize = (i + 1);
            let mut nneg: bool = false;
            if (nxt < (*pat).len()) && ((pat).as_bytes()[nxt] == b'^') {
                nneg = true;
                nxt += 1;
            };
            (cls_neg).push(nneg);
            (cls_first).push(true);
            cls_prev = None;
            i = nxt;
            continue;
        };
        if (c == b'(') {
            if ((i + 2) < (*pat).len())
                && ((pat).as_bytes()[(i + 1)] == b'?')
                && ((pat).as_bytes()[(i + 2)] == b'#')
            {
                i += 3;
                while (i < (*pat).len()) {
                    let mut cb: u8 = (pat).as_bytes()[i];
                    if (cb == b'\\') && ((i + 1) < (*pat).len()) {
                        i += 2;
                    } else if (cb == b')') {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    };
                }
                continue;
            };
            if ((i + 1) < (*pat).len()) && ((pat).as_bytes()[(i + 1)] == b'?') {
                if ((i + 2) < (*pat).len()) && ((pat).as_bytes()[(i + 2)] == b'|') {
                    (x_stack).push(PcreScanFrame {
                        x_mode: x_mode,
                        is_branch_reset: true,
                        base_caps: captures,
                        max_caps: captures,
                    });
                    i += 3;
                    continue;
                };
                if ((i + 2) < (*pat).len()) && ((pat).as_bytes()[(i + 2)] == b'<') {
                    if ((i + 3) < (*pat).len()) {
                        let mut after: u8 = (pat).as_bytes()[(i + 3)];
                        if (after != b'=') && (after != b'!') {
                            captures += 1;
                        };
                    };
                    (x_stack).push(PcreScanFrame {
                        x_mode: x_mode,
                        is_branch_reset: false,
                        base_caps: 0,
                        max_caps: 0,
                    });
                    i += 3;
                    continue;
                };
                if ((i + 2) < (*pat).len())
                    && ((pat).as_bytes()[(i + 2)] == b'P')
                    && ((i + 3) < (*pat).len())
                {
                    let mut pk: u8 = (pat).as_bytes()[(i + 3)];
                    if (pk == b'<') {
                        captures += 1;
                        (x_stack).push(PcreScanFrame {
                            x_mode: x_mode,
                            is_branch_reset: false,
                            base_caps: 0,
                            max_caps: 0,
                        });
                        i += 4;
                        continue;
                    };
                    if (pk == b'=') {
                        let mut k: usize = (i + 4);
                        while (k < (*pat).len()) && ((pat).as_bytes()[k] != b')') {
                            k += 1;
                        }
                        i = if (k < (*pat).len()) {
                            (k + 1)
                        } else {
                            (*pat).len()
                        };
                        continue;
                    };
                };
                let mut k: usize = (i + 2);
                let mut next_x: bool = x_mode;
                let mut neg_f: bool = false;
                let mut valid_f: bool = true;
                let mut saw_f: bool = false;
                while (k < (*pat).len()) {
                    let mut fc: u8 = (pat).as_bytes()[k];
                    if ((fc == b':') || (fc == b')')) {
                        break;
                    };
                    if (fc == b'-') {
                        neg_f = true;
                        saw_f = true;
                    } else if (fc == b'x') {
                        next_x = !(neg_f);
                        saw_f = true;
                    } else if ((((((fc == b'i') || (fc == b'm')) || (fc == b's')) || (fc == b'U'))
                        || (fc == b'u'))
                        || (fc == b'R'))
                    {
                        saw_f = true;
                    } else {
                        valid_f = false;
                        break;
                    };
                    k += 1;
                }
                if valid_f && saw_f && (k < (*pat).len()) && ((pat).as_bytes()[k] == b')') {
                    x_mode = next_x;
                    i = (k + 1);
                    continue;
                };
                if valid_f && saw_f && (k < (*pat).len()) && ((pat).as_bytes()[k] == b':') {
                    (x_stack).push(PcreScanFrame {
                        x_mode: x_mode,
                        is_branch_reset: false,
                        base_caps: 0,
                        max_caps: 0,
                    });
                    x_mode = next_x;
                    i = (k + 1);
                    continue;
                };
                (x_stack).push(PcreScanFrame {
                    x_mode: x_mode,
                    is_branch_reset: false,
                    base_caps: 0,
                    max_caps: 0,
                });
                i += 1;
                continue;
            };
            captures += 1;
            (x_stack).push(PcreScanFrame {
                x_mode: x_mode,
                is_branch_reset: false,
                base_caps: 0,
                max_caps: 0,
            });
            i += 1;
            continue;
        };
        if (c == b'|') {
            let mut slen: usize = (x_stack).len();
            if (slen > 0) {
                let mut top: PcreScanFrame = (x_stack)[(slen - 1)];
                if top.is_branch_reset {
                    if (captures > top.max_caps) {
                        top.max_caps = captures;
                        (x_stack)[(slen - 1)] = top;
                    };
                    captures = top.base_caps;
                };
            };
            i += 1;
            continue;
        };
        if (c == b')') {
            if let Ok(prev) = ((x_stack).pop().ok_or(NotFound {})) {
                x_mode = prev.x_mode;
                if prev.is_branch_reset && (prev.max_caps > captures) {
                    captures = prev.max_caps;
                };
            };
            i += 1;
            continue;
        };
        i += 1;
    }
    PcreBreaks { nl: nl, cr: cr }
}

// pkg/regex/pcre/scan.blood:404
pub fn needs_pcre_skip_x(mut pattern: &str, mut at: usize, mut x_mode: bool) -> usize {
    if !(x_mode) {
        return at;
    };
    let mut n: usize = (*pattern).len();
    let mut k: usize = at;
    while (k < n) {
        let mut c: u8 = (pattern).as_bytes()[k];
        if (c == b'#') {
            while (k < n) && ((pattern).as_bytes()[k] != b'\n') {
                k += 1;
            }
            if (k < n) {
                k += 1;
            };
        } else if ((((((c == b' ') || (c == b'\t')) || (c == b'\n')) || (c == b'\r'))
            || (c == 11u8))
            || (c == 12u8))
        {
            k += 1;
        } else {
            break;
        };
    }
    k
}

// pkg/regex/pcre/scan.blood:423
pub fn needs_pcre_possessive_after(mut pattern: &str, mut at: usize, mut x_mode: bool) -> bool {
    let mut n: usize = (*pattern).len();
    let mut k0: usize = needs_pcre_skip_x(&(pattern), at, x_mode);
    if (k0 >= n) {
        return false;
    };
    let mut q: u8 = (pattern).as_bytes()[k0];
    if (((q == b'*') || (q == b'+')) || (q == b'?')) {
        let mut k1: usize = needs_pcre_skip_x(&(pattern), (k0 + 1), x_mode);
        return ((k1 < n) && ((pattern).as_bytes()[k1] == b'+'));
    };
    if (q == b'{') {
        let mut k: usize = (k0 + 1);
        let mut d0: usize = k;
        while (k < n) && ((pattern).as_bytes()[k] >= b'0') && ((pattern).as_bytes()[k] <= b'9') {
            k += 1;
        }
        if (k == d0) {
            return false;
        };
        if (k < n) && ((pattern).as_bytes()[k] == b',') {
            k += 1;
            while (k < n) && ((pattern).as_bytes()[k] >= b'0') && ((pattern).as_bytes()[k] <= b'9')
            {
                k += 1;
            }
        };
        if (k < n) && ((pattern).as_bytes()[k] == b'}') {
            let mut k1: usize = needs_pcre_skip_x(&(pattern), (k + 1), x_mode);
            return ((k1 < n) && ((pattern).as_bytes()[k1] == b'+'));
        };
    };
    false
}

// pkg/regex/pcre/scan.blood:454
pub fn needs_pcre(mut pattern: &str) -> bool {
    needs_pcre_scan(&(pattern), false)
}

// pkg/regex/pcre/scan.blood:461
pub fn pcre_only_semantics(mut pattern: &str) -> bool {
    needs_pcre_scan(&(pattern), true)
}

// pkg/regex/pcre/scan.blood:465
pub fn pcre_is_rust_brace_quant(mut text: &str, mut at: usize, mut x_mode: bool) -> bool {
    let mut k: usize = needs_pcre_skip_x(&(text), (at + 1), x_mode);
    let mut d0: usize = k;
    while (k < (*text).len()) && ((text).as_bytes()[k] >= b'0') && ((text).as_bytes()[k] <= b'9') {
        k += 1;
    }
    if (k == d0) {
        return false;
    };
    k = needs_pcre_skip_x(&(text), k, x_mode);
    if (k < (*text).len()) && ((text).as_bytes()[k] == b',') {
        k = needs_pcre_skip_x(&(text), (k + 1), x_mode);
        while (k < (*text).len())
            && ((text).as_bytes()[k] >= b'0')
            && ((text).as_bytes()[k] <= b'9')
        {
            k += 1;
        }
        k = needs_pcre_skip_x(&(text), k, x_mode);
    };
    ((k < (*text).len()) && ((text).as_bytes()[k] == b'}'))
}

// pkg/regex/pcre/scan.blood:479
pub fn needs_pcre_scan(mut pattern: &str, mut explicit_pcre: bool) -> bool {
    let (found, nested) = needs_pcre_scan_mode(&(pattern), explicit_pcre, false);
    if found {
        return true;
    };
    if !(explicit_pcre) && nested {
        let (flat_found, _) = needs_pcre_scan_mode(&(pattern), explicit_pcre, true);
        return flat_found;
    };
    false
}

// pkg/regex/pcre/scan.blood:495
pub fn needs_pcre_scan_mode(
    mut pattern: &str,
    mut explicit_pcre: bool,
    mut flat: bool,
) -> (bool, bool) {
    let mut n: usize = (*pattern).len();
    let mut i: usize = 0;
    let mut cls_first: Vec<bool> = Vec::<bool>::new();
    let mut x_mode: bool = false;
    let mut x_stack: Vec<bool> = Vec::<bool>::new();
    let mut saw_nested: bool = false;
    while (i < n) {
        let mut b: u8 = (pattern).as_bytes()[i];
        let mut depth: usize = (cls_first).len();
        if (depth > 0) {
            let mut first: bool = (cls_first)[(depth - 1)];
            if (b == b'\\') && ((i + 1) < n) {
                let mut esc: u8 = (pattern).as_bytes()[(i + 1)];
                if ((((esc == b'Q') || (esc == b'E')) || (esc == b'h')) || (esc == b'H')) {
                    return (true, saw_nested);
                };
                if explicit_pcre
                    && (((((((((esc == b'v') || (esc == b'V')) || (esc == b'<'))
                        || (esc == b'>'))
                        || (esc == b'p'))
                        || (esc == b'P'))
                        || (esc == b'w'))
                        || (esc == b'W'))
                        || ((esc >= b'0') && (esc <= b'9')))
                {
                    return (true, saw_nested);
                };
                i += 2;
                (cls_first)[(depth - 1)] = false;
                continue;
            };
            if (b == b'[') && ((i + 1) < n) {
                if explicit_pcre {
                    return (true, saw_nested);
                };
                let mut nb: u8 = (pattern).as_bytes()[(i + 1)];
                if (((nb == b':') || (nb == b'.')) || (nb == b'=')) {
                    let mut j: usize = (i + 2);
                    while ((j + 1) < n)
                        && !(((pattern).as_bytes()[j] == nb)
                            && ((pattern).as_bytes()[(j + 1)] == b']'))
                    {
                        j += 1;
                    }
                    if ((j + 1) < n) {
                        i = (j + 2);
                        (cls_first)[(depth - 1)] = false;
                        continue;
                    };
                };
                (cls_first)[(depth - 1)] = false;
                i += 1;
                if flat {
                    continue;
                };
                saw_nested = true;
                if (i < n) && ((pattern).as_bytes()[i] == b'^') {
                    i += 1;
                };
                (cls_first).push(true);
                continue;
            };
            if explicit_pcre
                && (((b == b'&') || (b == b'-')) || (b == b'~'))
                && ((i + 1) < n)
                && ((pattern).as_bytes()[(i + 1)] == b)
            {
                return (true, saw_nested);
            };
            if (b == b']') && !(first) {
                let _ = (cls_first).pop().ok_or(NotFound {});
                i += 1;
                continue;
            };
            (cls_first)[(depth - 1)] = false;
            i += 1;
            continue;
        };
        if x_mode && (b == b'#') {
            i += 1;
            while (i < n) && ((pattern).as_bytes()[i] != b'\n') {
                i += 1;
            }
            if (i < n) {
                i += 1;
            };
            continue;
        };
        if explicit_pcre && (b == b'$') {
            return (true, saw_nested);
        };
        if (b == b'\\') {
            if ((i + 1) < n) {
                let mut nb: u8 = (pattern).as_bytes()[(i + 1)];
                if (((((((((((nb >= b'1') && (nb <= b'9')) || (nb == b'K')) || (nb == b'Z'))
                    || (nb == b'Q'))
                    || (nb == b'E'))
                    || (nb == b'h'))
                    || (nb == b'H'))
                    || (nb == b'R'))
                    || (nb == b'X'))
                    || (nb == b'G'))
                {
                    return (true, saw_nested);
                };
                if explicit_pcre
                    && ((((((((((nb == b'v') || (nb == b'V')) || (nb == b'<'))
                        || (nb == b'>'))
                        || (nb == b'p'))
                        || (nb == b'P'))
                        || (nb == b'w'))
                        || (nb == b'W'))
                        || (nb == b'b'))
                        || (nb == b'B'))
                {
                    return (true, saw_nested);
                };
                if (nb == b'k') && ((i + 2) < n) {
                    let mut d: u8 = (pattern).as_bytes()[(i + 2)];
                    if (((d == b'<') || (d == b'\'')) || (d == b'{')) {
                        return (true, saw_nested);
                    };
                };
                if (nb == b'g') && ((i + 2) < n) {
                    let mut d: u8 = (pattern).as_bytes()[(i + 2)];
                    if (((((((d >= b'0') && (d <= b'9')) || (d == b'+')) || (d == b'-'))
                        || (d == b'{'))
                        || (d == b'<'))
                        || (d == b'\''))
                    {
                        return (true, saw_nested);
                    };
                };
                if explicit_pcre && (nb == b'0') && ((i + 2) < n) {
                    let mut d: u8 = (pattern).as_bytes()[(i + 2)];
                    if (d >= b'0') && (d <= b'7') {
                        return (true, saw_nested);
                    };
                };
                i += 2;
            } else {
                i += 1;
            };
            continue;
        };
        if (b == b'{') {
            if (explicit_pcre || !(pcre_is_rust_brace_quant(&(pattern), i, x_mode))) {
                return (true, saw_nested);
            };
        };
        if explicit_pcre && (((b == b'*') || (b == b'+')) || (b == b'?')) {
            let mut k1: usize = needs_pcre_skip_x(&(pattern), (i + 1), x_mode);
            if (k1 < n) && ((pattern).as_bytes()[k1] == b'+') {
                return (true, saw_nested);
            };
        };
        if (b == b'[') {
            i += 1;
            if (i < n) && ((pattern).as_bytes()[i] == b'^') {
                i += 1;
            };
            (cls_first).push(true);
            continue;
        };
        if (b == b'(') {
            if ((i + 2) < n) && ((pattern).as_bytes()[(i + 1)] == b'?') {
                let mut c2: u8 = (pattern).as_bytes()[(i + 2)];
                if ((((c2 == b'=') || (c2 == b'!')) || (c2 == b'>')) || (c2 == b'|')) {
                    return (true, saw_nested);
                };
                if (c2 == b'<') && ((i + 3) < n) {
                    let mut c3: u8 = (pattern).as_bytes()[(i + 3)];
                    if ((c3 == b'=') || (c3 == b'!')) {
                        return (true, saw_nested);
                    };
                };
                if (c2 == b'P') && ((i + 3) < n) && ((pattern).as_bytes()[(i + 3)] == b'=') {
                    return (true, saw_nested);
                };
                if (c2 == b'#') {
                    i += 3;
                    while (i < n) {
                        let mut cb: u8 = (pattern).as_bytes()[i];
                        if (cb == b'\\') && ((i + 1) < n) {
                            i += 2;
                        } else if (cb == b')') {
                            i += 1;
                            break;
                        } else {
                            i += 1;
                        };
                    }
                    continue;
                };
                let mut k: usize = (i + 2);
                let mut next_x: bool = x_mode;
                let mut neg_f: bool = false;
                let mut valid_f: bool = true;
                let mut saw_f: bool = false;
                while (k < n) {
                    let mut fc: u8 = (pattern).as_bytes()[k];
                    if ((fc == b':') || (fc == b')')) {
                        break;
                    };
                    if (fc == b'-') {
                        neg_f = true;
                        saw_f = true;
                    } else if (fc == b'x') {
                        next_x = !(neg_f);
                        saw_f = true;
                    } else if (fc == b'R') {
                        if explicit_pcre {
                            return (true, saw_nested);
                        };
                        saw_f = true;
                    } else if (((((fc == b'i') || (fc == b'm')) || (fc == b's')) || (fc == b'U'))
                        || (fc == b'u'))
                    {
                        saw_f = true;
                    } else {
                        valid_f = false;
                        break;
                    };
                    k += 1;
                }
                if valid_f && saw_f && (k < n) && ((pattern).as_bytes()[k] == b')') {
                    x_mode = next_x;
                    i = (k + 1);
                    continue;
                };
                if valid_f && saw_f && (k < n) && ((pattern).as_bytes()[k] == b':') {
                    if explicit_pcre && (((x_stack).len() + 1) >= PAT_DEPTH) {
                        return (true, saw_nested);
                    };
                    if !(explicit_pcre) && (((x_stack).len() + 1) >= PCRE_MAX_DEPTH) {
                        return (true, saw_nested);
                    };
                    (x_stack).push(x_mode);
                    x_mode = next_x;
                    i = (k + 1);
                    continue;
                };
            };
            if explicit_pcre && (((x_stack).len() + 1) >= PAT_DEPTH) {
                return (true, saw_nested);
            };
            if !(explicit_pcre) && (((x_stack).len() + 1) >= PCRE_MAX_DEPTH) {
                return (true, saw_nested);
            };
            (x_stack).push(x_mode);
            i += 1;
            continue;
        };
        if (b == b')') {
            if let Ok(prev_x) = ((x_stack).pop().ok_or(NotFound {})) {
                x_mode = prev_x;
            };
            if needs_pcre_possessive_after(&(pattern), (i + 1), x_mode) {
                return (true, saw_nested);
            };
            i += 1;
            continue;
        };
        i += 1;
    }
    (false, (saw_nested && ((cls_first).len() > 0)))
}
