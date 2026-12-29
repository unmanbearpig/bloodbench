// Ported from apps/bgrep/prefilter/classes.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter/classes.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ByteSet256 {
    pub w0: usize,
    pub w1: usize,
    pub wide: bool,
}

// apps/bgrep/prefilter/classes.blood:13
pub fn ByteSet256_empty() -> ByteSet256 {
    ByteSet256 {
        w0: 0,
        w1: 0,
        wide: false,
    }
}

// apps/bgrep/prefilter/classes.blood:16
#[inline]
pub fn ByteSet256_allows(mut s: ByteSet256, mut b: u8) -> bool {
    if (b < 64u8) {
        (((s.w0 >> (b as usize)) & 1usize) != 0)
    } else if (b < 128u8) {
        (((s.w1 >> ((b - 64u8) as usize)) & 1usize) != 0)
    } else {
        s.wide
    }
}

// apps/bgrep/prefilter/classes.blood:26
pub fn bs_add_raw(mut s: &mut ByteSet256, mut b: u8) -> () {
    if (b < 64u8) {
        (*s).w0 = ((*s).w0 | (1usize << (b as usize)));
    } else if (b < 128u8) {
        (*s).w1 = ((*s).w1 | (1usize << ((b - 64u8) as usize)));
    } else {
        (*s).wide = true;
    };
}

// apps/bgrep/prefilter/classes.blood:36
pub fn bs_add(mut s: &mut ByteSet256, mut b: u8, mut fold: bool) -> () {
    bs_add_raw(&mut (*s), b);
    if fold {
        if (b >= b'a') && (b <= b'z') {
            bs_add_raw(&mut (*s), (b - 32u8));
            if ((b == 115u8) || (b == 107u8)) {
                (*s).wide = true;
            };
        } else if (b >= b'A') && (b <= b'Z') {
            bs_add_raw(&mut (*s), (b + 32u8));
            if ((b == 83u8) || (b == 75u8)) {
                (*s).wide = true;
            };
        };
    };
}

// apps/bgrep/prefilter/classes.blood:49
pub fn bs_add_wide_scalar(mut s: &mut ByteSet256, mut sc: u32, mut fold: bool) -> () {
    (*s).wide = true;
    if fold {
        if (sc == 0x017Fu32) {
            bs_add(&mut (*s), 115u8, true);
        } else if (sc == 0x212Au32) {
            bs_add(&mut (*s), 107u8, true);
        };
    };
}

// apps/bgrep/prefilter/classes.blood:57
pub fn bs_add_range(mut s: &mut ByteSet256, mut lo: u8, mut hi: u8, mut fold: bool) -> () {
    if (lo > hi) {
        return ();
    };
    let mut c: usize = (lo as usize);
    let mut end: usize = (hi as usize);
    while (c <= end) {
        bs_add(&mut (*s), (c as u8), fold);
        c += 1;
    }
}

// apps/bgrep/prefilter/classes.blood:67
pub fn bs_union(mut a: ByteSet256, mut b: ByteSet256) -> ByteSet256 {
    ByteSet256 {
        w0: (a.w0 | b.w0),
        w1: (a.w1 | b.w1),
        wide: (a.wide || b.wide),
    }
}

// apps/bgrep/prefilter/classes.blood:71
pub fn bs_add_word(mut s: &mut ByteSet256) -> () {
    bs_add_range(&mut (*s), 48u8, 57u8, false);
    bs_add_range(&mut (*s), 65u8, 90u8, false);
    bs_add_range(&mut (*s), 97u8, 122u8, false);
    bs_add_raw(&mut (*s), 95u8);
    (*s).wide = true;
}

// apps/bgrep/prefilter/classes.blood:79
pub fn bs_add_digit(mut s: &mut ByteSet256) -> () {
    bs_add_range(&mut (*s), 48u8, 57u8, false);
    (*s).wide = true;
}

// apps/bgrep/prefilter/classes.blood:84
pub fn bs_add_space(mut s: &mut ByteSet256) -> () {
    bs_add_raw(&mut (*s), 9u8);
    bs_add_raw(&mut (*s), 10u8);
    bs_add_raw(&mut (*s), 11u8);
    bs_add_raw(&mut (*s), 12u8);
    bs_add_raw(&mut (*s), 13u8);
    bs_add_raw(&mut (*s), 32u8);
    (*s).wide = true;
}

// apps/bgrep/prefilter/classes.blood:94
pub fn bs_invert(mut s: ByteSet256) -> ByteSet256 {
    ByteSet256 {
        w0: (s.w0 ^ usize::MAX),
        w1: (s.w1 ^ usize::MAX),
        wide: true,
    }
}

// apps/bgrep/prefilter/classes.blood:98
pub fn parse_class_escape(
    mut q: &str,
    mut pos: usize,
    mut fold: bool,
    mut out: &mut ByteSet256,
) -> Option<(usize, u8, bool)> {
    if (pos >= (*q).len()) {
        return None;
    };
    let mut e: u8 = (q).as_bytes()[pos];
    if (e == b'w') {
        bs_add_word(&mut (*out));
        return Some(((pos + 1), 0u8, false));
    };
    if (e == b'd') {
        bs_add_digit(&mut (*out));
        return Some(((pos + 1), 0u8, false));
    };
    if (e == b's') {
        bs_add_space(&mut (*out));
        return Some(((pos + 1), 0u8, false));
    };
    if (e == b'W') {
        let mut t: ByteSet256 = ByteSet256_empty();
        bs_add_word(&mut (t));
        (*out) = bs_union((*out), bs_invert(t));
        return Some(((pos + 1), 0u8, false));
    };
    if (e == b'D') {
        let mut t: ByteSet256 = ByteSet256_empty();
        bs_add_digit(&mut (t));
        (*out) = bs_union((*out), bs_invert(t));
        return Some(((pos + 1), 0u8, false));
    };
    if (e == b'S') {
        let mut t: ByteSet256 = ByteSet256_empty();
        bs_add_space(&mut (t));
        (*out) = bs_union((*out), bs_invert(t));
        return Some(((pos + 1), 0u8, false));
    };
    if (e == b't') {
        bs_add_raw(&mut (*out), 9u8);
        return Some(((pos + 1), 9u8, true));
    };
    if (e == b'r') {
        bs_add_raw(&mut (*out), 13u8);
        return Some(((pos + 1), 13u8, true));
    };
    if (e == b'n') {
        bs_add_raw(&mut (*out), 10u8);
        return Some(((pos + 1), 10u8, true));
    };
    if (e == b'f') {
        bs_add_raw(&mut (*out), 12u8);
        return Some(((pos + 1), 12u8, true));
    };
    if (e == b'v') {
        bs_add_raw(&mut (*out), 11u8);
        return Some(((pos + 1), 11u8, true));
    };
    if (e == b'0') {
        bs_add_raw(&mut (*out), 0u8);
        return Some(((pos + 1), 0u8, true));
    };
    if (e == b'x') && ((pos + 2) < (*q).len()) && ((q).as_bytes()[(pos + 1)] != b'{') {
        let mut hi: u8 = match std_enc_hex_nibble((q).as_bytes()[(pos + 1)]) {
            Some(v) => v,
            None => return None,
        };
        let mut lo: u8 = match std_enc_hex_nibble((q).as_bytes()[(pos + 2)]) {
            Some(v) => v,
            None => return None,
        };
        let mut v: u8 = ((hi << 4u8) | lo);
        if (v < 128u8) {
            bs_add(&mut (*out), v, fold);
            return Some(((pos + 3), v, true));
        };
        (*out).wide = true;
        return Some(((pos + 3), 0u8, false));
    };
    if (e < 128u8) && !(is_word(e)) {
        bs_add_raw(&mut (*out), e);
        return Some(((pos + 1), e, true));
    };
    None
}

// apps/bgrep/prefilter/classes.blood:144
pub fn is_class_set_op(mut q: &str, mut at: usize) -> bool {
    if ((at + 1usize) >= (*q).len()) {
        return false;
    };
    let mut c: u8 = (q).as_bytes()[at];
    ((((c == b'&') || (c == b'-')) || (c == b'~')) && ((q).as_bytes()[(at + 1usize)] == c))
}

// apps/bgrep/prefilter/classes.blood:151
pub fn parse_bracket_set(
    mut q: &str,
    mut start: usize,
    mut fold: bool,
) -> Option<(usize, ByteSet256)> {
    let mut i: usize = start;
    if (i >= (*q).len()) {
        return None;
    };
    let mut neg: bool = ((q).as_bytes()[i] == b'^');
    if neg {
        i += 1;
    };
    let mut body_start: usize = i;
    let mut set: ByteSet256 = ByteSet256_empty();
    let mut has_prev: bool = false;
    let mut prev_b: u8 = 0u8;
    while (i < (*q).len()) {
        let mut c: u8 = (q).as_bytes()[i];
        if (c == b']') && (i > body_start) {
            if neg {
                set = bs_invert(set);
            };
            return Some(((i + 1), set));
        };
        if (c == b'[') {
            return None;
        };
        if is_class_set_op(q, i) {
            return None;
        };
        if (c == b'-') && has_prev && ((i + 1) < (*q).len()) && ((q).as_bytes()[(i + 1)] != b']') {
            let mut hi_b: u8 = 0u8;
            let mut hi_ok: bool = false;
            if ((q).as_bytes()[(i + 1)] == b'\\') {
                let mut tmp: ByteSet256 = ByteSet256_empty();
                match parse_class_escape(q, (i + 2), fold, &mut (tmp)) {
                    Some((np, b, is_single)) => {
                        if !(is_single) {
                            return None;
                        };
                        hi_b = b;
                        hi_ok = true;
                        i = np;
                    }
                    None => return None,
                };
            } else {
                let mut nb: u8 = (q).as_bytes()[(i + 1)];
                if (((nb >= 128u8) || (nb == b'[')) || is_class_set_op(q, (i + 1usize))) {
                    return None;
                };
                hi_b = nb;
                hi_ok = true;
                i += 2;
            };
            if (!(hi_ok) || (prev_b > hi_b)) {
                return None;
            };
            bs_add_range(&mut (set), prev_b, hi_b, fold);
            has_prev = false;
            continue;
        };
        if (c == b'\\') {
            match parse_class_escape(q, (i + 1), fold, &mut (set)) {
                Some((np, b, is_single)) => {
                    if !(is_single)
                        && (np < (*q).len())
                        && ((q).as_bytes()[np] == b'-')
                        && ((np + 1) < (*q).len())
                        && ((q).as_bytes()[(np + 1)] != b']')
                    {
                        return None;
                    };
                    i = np;
                    has_prev = is_single;
                    prev_b = b;
                }
                None => return None,
            };
            continue;
        };
        if (c >= 128u8) {
            let mut w: usize = std_text_scalar_len(c);
            if ((i + w) < (*q).len())
                && ((q).as_bytes()[(i + w)] == b'-')
                && (((i + w) + 1) < (*q).len())
                && ((q).as_bytes()[((i + w) + 1)] != b']')
            {
                return None;
            };
            bs_add_wide_scalar(&mut (set), (q).scalar_at(i), fold);
            has_prev = false;
            i += w;
            continue;
        };
        bs_add(&mut (set), c, fold);
        has_prev = true;
        prev_b = c;
        i += 1;
    }
    None
}

// apps/bgrep/prefilter/classes.blood:230
pub fn scan_quant(mut q: &str, mut pos: usize) -> (usize, bool, bool) {
    if (pos >= (*q).len()) {
        return (pos, false, false);
    };
    let mut c: u8 = (q).as_bytes()[pos];
    if (c == b'?') {
        let mut n: usize = if ((pos + 1) < (*q).len()) && ((q).as_bytes()[(pos + 1)] == b'?') {
            (pos + 2)
        } else {
            (pos + 1)
        };
        return (n, true, false);
    };
    if (c == b'*') {
        let mut n: usize = if ((pos + 1) < (*q).len()) && ((q).as_bytes()[(pos + 1)] == b'?') {
            (pos + 2)
        } else {
            (pos + 1)
        };
        return (n, true, true);
    };
    if (c == b'+') {
        let mut n: usize = if ((pos + 1) < (*q).len()) && ((q).as_bytes()[(pos + 1)] == b'?') {
            (pos + 2)
        } else {
            (pos + 1)
        };
        return (n, false, true);
    };
    if (c == b'{') {
        let mut k: usize = (pos + 1);
        let mut min_v: usize = 0;
        let mut saw_d: bool = false;
        while (k < (*q).len()) && ((q).as_bytes()[k] >= b'0') && ((q).as_bytes()[k] <= b'9') {
            saw_d = true;
            if (min_v < 1000000) {
                min_v = ((min_v * 10) + (((q).as_bytes()[k] - 48u8) as usize));
            };
            k += 1;
        }
        let mut has_comma: bool = false;
        if (k < (*q).len()) && ((q).as_bytes()[k] == b',') {
            has_comma = true;
            k += 1;
            while (k < (*q).len()) && ((q).as_bytes()[k] >= b'0') && ((q).as_bytes()[k] <= b'9') {
                k += 1;
            }
        };
        if (k < (*q).len()) && ((q).as_bytes()[k] == b'}') && (saw_d || has_comma) {
            let mut n: usize = if ((k + 1) < (*q).len()) && ((q).as_bytes()[(k + 1)] == b'?') {
                (k + 2)
            } else {
                (k + 1)
            };
            return (n, (min_v == 0), (has_comma || (min_v > 1)));
        };
    };
    (pos, false, false)
}

// apps/bgrep/prefilter/classes.blood:271
#[derive(Clone, Debug, PartialEq)]
pub struct AnchorWindow {
    pub lit: Vec<u8>,
    pub probe: LitScanProbe,
    pub before: ByteSet256,
    pub all: ByteSet256,
    pub fold: bool,
    pub lit_has_sk: bool,
}

// apps/bgrep/prefilter/classes.blood:280
pub fn score_lit_run(mut run: &[u8], mut fold: bool) -> usize {
    if (run.len() == 0) {
        return 0;
    };
    let mut best_rarity: usize = 0;
    for i in 0..run.len() {
        let mut b: u8 = (run)[i];
        let mut f: usize = if fold {
            freq_fold(b)
        } else {
            ((rx_BYTE_FREQ)[(b as usize)] as usize)
        };
        let mut r: usize = if (f < 2000) { (2000 - f) } else { 1 };
        if (r > best_rarity) {
            best_rarity = r;
        };
    }
    ((run.len() * 1000) + best_rarity)
}

// apps/bgrep/prefilter/classes.blood:295
pub fn try_build_anchor_window(mut q: &str, mut fold: bool) -> Option<AnchorWindow> {
    if ((*q).len() < 2) {
        return None;
    };
    let mut all_mask: ByteSet256 = ByteSet256_empty();
    let mut depth: usize = 0;
    let mut cur_run: Vec<u8> = Vec::<u8>::new();
    let mut cur_before: ByteSet256 = ByteSet256_empty();
    let mut best_lit: Vec<u8> = Vec::<u8>::new();
    let mut best_before: ByteSet256 = ByteSet256_empty();
    let mut best_score: usize = 0;
    let mut i: usize = 0;
    while (i < (*q).len()) {
        let mut c: u8 = (q).as_bytes()[i];
        if (((c == b'^') || (c == b'$')) || (c == b'.')) {
            return None;
        };
        if (c == b'|') {
            if (depth == 0) {
                return None;
            };
            if ((cur_run).len() > 0) {
                let mut sc: usize = score_lit_run(&((cur_run).as_slice()), fold);
                if (sc > best_score) {
                    best_score = sc;
                    std_mem_swap(&mut (best_lit), &mut (cur_run));
                    best_before = cur_before;
                };
                (cur_run).clear();
            };
            i += 1;
            continue;
        };
        if (c == b'(') {
            if ((cur_run).len() > 0) {
                let mut sc: usize = score_lit_run(&((cur_run).as_slice()), fold);
                if (sc > best_score) {
                    best_score = sc;
                    std_mem_swap(&mut (best_lit), &mut (cur_run));
                    best_before = cur_before;
                };
                (cur_run).clear();
            };
            if ((i + 1) < (*q).len()) && ((q).as_bytes()[(i + 1)] == b'?') {
                if ((i + 2) < (*q).len()) && ((q).as_bytes()[(i + 2)] == b':') {
                    i += 3;
                } else if ((i + 3) < (*q).len())
                    && ((q).as_bytes()[(i + 2)] == b'P')
                    && ((q).as_bytes()[(i + 3)] == b'<')
                {
                    let mut k: usize = (i + 4);
                    while (k < (*q).len()) && ((q).as_bytes()[k] != b'>') {
                        if !(is_word((q).as_bytes()[k])) {
                            return None;
                        };
                        k += 1;
                    }
                    if ((k == (i + 4)) || (k >= (*q).len())) {
                        return None;
                    };
                    i = (k + 1);
                } else {
                    return None;
                };
            } else {
                i += 1;
            };
            depth += 1;
            continue;
        };
        if (c == b')') {
            if (depth == 0) {
                return None;
            };
            depth -= 1;
            let (nq, _opt, _rep) = scan_quant(q, (i + 1));
            i = nq;
            continue;
        };
        if (c == b'[') {
            if ((cur_run).len() > 0) {
                let mut sc: usize = score_lit_run(&((cur_run).as_slice()), fold);
                if (sc > best_score) {
                    best_score = sc;
                    std_mem_swap(&mut (best_lit), &mut (cur_run));
                    best_before = cur_before;
                };
                (cur_run).clear();
            };
            let Some((np, bset)) = (parse_bracket_set(q, (i + 1), fold)) else {
                return None;
            };
            let (nq, _opt, _rep) = scan_quant(q, np);
            all_mask = bs_union(all_mask, bset);
            i = nq;
            continue;
        };
        let mut atom_set: ByteSet256 = ByteSet256_empty();
        let mut lit_byte: u8 = 0u8;
        let mut is_ascii_lit: bool = false;
        let mut atom_end: usize = (i + 1);
        if (c == b'\\') {
            if ((i + 1) >= (*q).len()) {
                return None;
            };
            let mut e: u8 = (q).as_bytes()[(i + 1)];
            if ((((((((e == b'b') || (e == b'B')) || (e == b'<')) || (e == b'>')) || (e == b'A'))
                || (e == b'z'))
                || (e == b'p'))
                || (e == b'P'))
            {
                return None;
            };
            let Some((np, b, is_single)) = (parse_class_escape(q, (i + 1), fold, &mut (atom_set)))
            else {
                return None;
            };
            atom_end = np;
            lit_byte = b;
            is_ascii_lit = (is_single && (b < 128u8));
        } else if (c >= 128u8) {
            bs_add_wide_scalar(&mut (atom_set), (q).scalar_at(i), fold);
            atom_end = (i + std_text_scalar_len(c));
        } else if ((((((c == b'?') || (c == b'*')) || (c == b'+')) || (c == b'{')) || (c == b'}'))
            || (c == b']'))
        {
            return None;
        } else {
            bs_add(&mut (atom_set), c, fold);
            lit_byte = c;
            is_ascii_lit = true;
            atom_end = (i + 1);
        };
        let (nq, is_opt, is_rep) = scan_quant(q, atom_end);
        let mut pre_mask: ByteSet256 = all_mask;
        all_mask = bs_union(all_mask, atom_set);
        if (depth == 0) && is_ascii_lit && !(is_opt) {
            if ((cur_run).len() == 0) {
                cur_before = pre_mask;
            };
            (cur_run).push(lit_byte);
            if is_rep {
                let mut sc: usize = score_lit_run(&((cur_run).as_slice()), fold);
                if (sc > best_score) {
                    best_score = sc;
                    std_mem_swap(&mut (best_lit), &mut (cur_run));
                    best_before = cur_before;
                };
                (cur_run).clear();
            };
        } else if ((cur_run).len() > 0) {
            let mut sc: usize = score_lit_run(&((cur_run).as_slice()), fold);
            if (sc > best_score) {
                best_score = sc;
                std_mem_swap(&mut (best_lit), &mut (cur_run));
                best_before = cur_before;
            };
            (cur_run).clear();
        };
        i = nq;
    }
    if (depth != 0) {
        return None;
    };
    if ((cur_run).len() > 0) {
        let mut sc: usize = score_lit_run(&((cur_run).as_slice()), fold);
        if (sc > best_score) {
            best_score = sc;
            best_lit = std::mem::take(&mut (cur_run));
            best_before = cur_before;
        };
    };
    if ((best_lit).len() == 0) {
        return None;
    };
    if ((best_lit).len() == 1) {
        let mut b: u8 = (best_lit)[0];
        let mut f: usize = if fold {
            freq_fold(b)
        } else {
            ((rx_BYTE_FREQ)[(b as usize)] as usize)
        };
        if (f >= 50) {
            return None;
        };
    };
    if (all_mask.w0 == usize::MAX) && (all_mask.w1 == usize::MAX) {
        return None;
    };
    let (ws, wk) = needle_sk_flags(&((best_lit).as_slice()));
    let mut pat_sk: bool = ((((((ws || wk) || data_has_ascii_fold_twin((q).as_bytes()))
        || ByteSet256_allows(all_mask, 115u8))
        || ByteSet256_allows(all_mask, 83u8))
        || ByteSet256_allows(all_mask, 107u8))
        || ByteSet256_allows(all_mask, 75u8));
    let mut probe: LitScanProbe = make_lit_probe(&((best_lit).as_slice()), fold);
    Some(AnchorWindow {
        lit: best_lit.clone(),
        probe: probe,
        before: best_before,
        all: all_mask,
        fold: fold,
        lit_has_sk: pat_sk,
    })
}

// apps/bgrep/prefilter/classes.blood:431
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct DotPair {
    pub b1: u8,
    pub m1: u8,
    pub b2: u8,
    pub m2: u8,
    pub dots: usize,
    pub anchor_second: bool,
    pub b1_sk: bool,
    pub b2_sk: bool,
    pub whole: bool,
}

// apps/bgrep/prefilter/classes.blood:446
pub fn try_build_dot_pair(mut q: &str, mut fold: bool) -> Option<DotPair> {
    let mut n: usize = (q).len();
    if (n < 3usize) {
        return None;
    };
    let mut depth: usize = 0usize;
    let mut in_class: bool = false;
    let mut state: u8 = 0u8;
    let mut cur_b1: u8 = 0u8;
    let mut cur_dots: usize = 0usize;
    let mut has_cand: bool = false;
    let mut best_b1: u8 = 0u8;
    let mut best_b2: u8 = 0u8;
    let mut best_dots: usize = 0usize;
    let mut best_score: usize = usize::MAX;
    let mut i: usize = 0usize;
    while (i < n) {
        let mut c: u8 = (q).as_bytes()[i];
        if in_class {
            if ((c == 92u8) || (c == b'[')) {
                return None;
            };
            if (c == b']') {
                in_class = false;
            };
            i += 1usize;
            continue;
        };
        if (c == 92u8) {
            return None;
        };
        if (c == b'(') {
            if ((i + 1usize) < n) && ((q).as_bytes()[(i + 1usize)] == b'?') {
                return None;
            };
            depth += 1usize;
            state = 0u8;
            i += 1usize;
            continue;
        };
        if (c == b')') {
            if (depth == 0usize) {
                return None;
            };
            depth -= 1usize;
            state = 0u8;
            i += 1usize;
            continue;
        };
        if (c == b'[') {
            in_class = true;
            state = 0u8;
            i += 1usize;
            if (i < n) && ((q).as_bytes()[i] == b'^') {
                i += 1usize;
            };
            if (i < n) && ((q).as_bytes()[i] == b']') {
                i += 1usize;
            };
            continue;
        };
        if (c == b'|') {
            if (depth == 0usize) {
                return None;
            };
            state = 0u8;
            i += 1usize;
            continue;
        };
        if (depth > 0usize) {
            i += 1usize;
            continue;
        };
        if (((((((c == b'^') || (c == b'$')) || (c == b'?')) || (c == b'*')) || (c == b'+'))
            || (c == b'{'))
            || (c == b'}'))
        {
            state = 0u8;
            i += 1usize;
            continue;
        };
        let mut nxt: u8 = if ((i + 1usize) < n) {
            (q).as_bytes()[(i + 1usize)]
        } else {
            0u8
        };
        let mut qi: usize = (i + 1usize);
        while (qi < n) && ((q).as_bytes()[qi] == b'+') {
            qi += 1usize;
            if (qi < n) && ((q).as_bytes()[qi] == b'?') {
                qi += 1usize;
            };
        }
        let mut tail_q: u8 = if (qi < n) { (q).as_bytes()[qi] } else { 0u8 };
        let mut is_opt_or_brace: bool =
            (((tail_q == b'?') || (tail_q == b'*')) || (tail_q == b'{'));
        if (c == b'.') {
            if ((state == 1u8) || (state == 2u8)) && !(is_opt_or_brace) && (nxt != b'+') {
                let mut nd: usize = if (state == 1u8) {
                    1usize
                } else {
                    (cur_dots + 1usize)
                };
                if (nd <= 8usize) {
                    cur_dots = nd;
                    state = 2u8;
                } else {
                    state = 0u8;
                };
            } else {
                state = 0u8;
            };
            i += 1usize;
            continue;
        };
        let mut ok_ascii: bool = ((c < 128u8) && (c != NL));
        if ok_ascii && !(is_opt_or_brace) {
            let mut c_sk: bool = (fold && is_uni_fold_ascii(c));
            let mut b1_sk_cur: bool = (fold && is_uni_fold_ascii(cur_b1));
            if (state == 2u8) && !(b1_sk_cur && c_sk) {
                let mut f1: usize = if fold {
                    freq_fold(cur_b1)
                } else {
                    ((rx_BYTE_FREQ)[(cur_b1 as usize)] as usize)
                };
                let mut f2: usize = if fold {
                    freq_fold(c)
                } else {
                    ((rx_BYTE_FREQ)[(c as usize)] as usize)
                };
                let mut sc: usize = (f1 * f2);
                if (!(has_cand) || (sc < best_score)) {
                    has_cand = true;
                    best_b1 = cur_b1;
                    best_b2 = c;
                    best_dots = cur_dots;
                    best_score = sc;
                };
            };
            cur_b1 = c;
            cur_dots = 0usize;
            state = 1u8;
        } else {
            state = 0u8;
        };
        i += 1usize;
    }
    if (((depth != 0usize) || in_class) || !(has_cand)) {
        return None;
    };
    let mut lo1: u8 = if fold {
        std_text_ascii_lower(best_b1)
    } else {
        best_b1
    };
    let mut lo2: u8 = if fold {
        std_text_ascii_lower(best_b2)
    } else {
        best_b2
    };
    let mut m1: u8 = if fold { fold_mask(lo1) } else { 0u8 };
    let mut m2: u8 = if fold { fold_mask(lo2) } else { 0u8 };
    let mut b1_sk: bool = (fold && is_uni_fold_ascii(best_b1));
    let mut b2_sk: bool = (fold && is_uni_fold_ascii(best_b2));
    let mut f1: usize = if fold {
        freq_fold(best_b1)
    } else {
        ((rx_BYTE_FREQ)[(best_b1 as usize)] as usize)
    };
    let mut f2: usize = if fold {
        freq_fold(best_b2)
    } else {
        ((rx_BYTE_FREQ)[(best_b2 as usize)] as usize)
    };
    let mut anchor_second: bool = if b1_sk {
        true
    } else if b2_sk {
        false
    } else {
        (f2 <= f1)
    };
    let mut whole: bool = (((((n == (best_dots + 2usize)) && (best_b1 != 0u8))
        && (best_b2 != 0u8))
        && (best_b1 != 13u8))
        && (best_b2 != 13u8));
    Some(DotPair {
        b1: lo1,
        m1: m1,
        b2: lo2,
        m2: m2,
        dots: best_dots,
        anchor_second: anchor_second,
        b1_sk: b1_sk,
        b2_sk: b2_sk,
        whole: whole,
    })
}

// apps/bgrep/prefilter/classes.blood:572
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ClassPair {
    pub b1: u8,
    pub m1: u8,
    pub b2: u8,
    pub m2: u8,
    pub min_rep: u8,
    pub cls_lo: u8,
    pub cls_span: u8,
    pub has_range: bool,
    pub anchor_second: bool,
    pub b1_sk: bool,
    pub b2_sk: bool,
    pub whole: bool,
    pub cls: ByteSet256,
}

// apps/bgrep/prefilter/classes.blood:589
#[inline(always)]
pub fn is_plain_ascii_regex_byte(mut c: u8) -> bool {
    if ((((c >= 128u8) || (c == 0u8)) || (c == NL)) || (c == 13u8)) {
        return false;
    };
    ((((((((((((((c != 92u8) && (c != b'.')) && (c != b'+')) && (c != b'*'))
        && (c != b'?'))
        && (c != b'('))
        && (c != b')'))
        && (c != b'|'))
        && (c != b'['))
        && (c != b']'))
        && (c != b'{'))
        && (c != b'}'))
        && (c != b'^'))
        && (c != b'$'))
}

// apps/bgrep/prefilter/classes.blood:596
pub fn byteset_contiguous_range(mut set: ByteSet256) -> (bool, u8, u8) {
    if set.wide {
        return (false, 0u8, 0u8);
    };
    let mut w0: usize = set.w0;
    let mut w1: usize = set.w1;
    if (w0 == 0usize) && (w1 == 0usize) {
        return (false, 0u8, 0u8);
    };
    let mut lo: usize = if (w0 != 0usize) {
        ((w0).trailing_zeros() as usize)
    } else {
        (64usize + ((w1).trailing_zeros() as usize))
    };
    let mut hi: usize = if (w1 != 0usize) {
        (127usize - ((w1).leading_zeros() as usize))
    } else {
        (63usize - ((w0).leading_zeros() as usize))
    };
    let mut cnt: usize = (((w0).count_ones() as usize) + ((w1).count_ones() as usize));
    if (hi >= lo) && (cnt == ((hi - lo) + 1usize)) {
        (true, (lo as u8), ((hi - lo) as u8))
    } else {
        (false, 0u8, 0u8)
    }
}

// apps/bgrep/prefilter/classes.blood:614
pub fn try_build_class_pair(mut q: &str, mut fold: bool) -> Option<ClassPair> {
    let mut n: usize = (q).len();
    if (n < 6usize) {
        return None;
    };
    let mut c1: u8 = (q).as_bytes()[0usize];
    if (!(is_plain_ascii_regex_byte(c1)) || ((q).as_bytes()[1usize] != b'[')) {
        return None;
    };
    let (after_cls, cls) = (parse_bracket_set(q, 2usize, fold))?;
    if ((((cls.wide || ((cls.w0 == 0usize) && (cls.w1 == 0usize))) || ByteSet256_allows(cls, 0u8))
        || ByteSet256_allows(cls, NL))
        || ByteSet256_allows(cls, 13u8))
    {
        return None;
    };
    if (after_cls >= n) {
        return None;
    };
    let mut qc: u8 = (q).as_bytes()[after_cls];
    let mut min_rep: u8 = if (qc == b'+') {
        1u8
    } else if (qc == b'*') {
        0u8
    } else {
        return None;
    };
    let mut pos: usize = (after_cls + 1usize);
    if (pos < n) && ((q).as_bytes()[pos] == b'?') {
        pos += 1usize;
    };
    if ((pos >= n) || ((pos + 1usize) != n)) {
        return None;
    };
    let mut c2: u8 = (q).as_bytes()[pos];
    if !(is_plain_ascii_regex_byte(c2)) {
        return None;
    };
    let mut b1_sk: bool = (fold && is_uni_fold_ascii(c1));
    let mut b2_sk: bool = (fold && is_uni_fold_ascii(c2));
    if b1_sk && b2_sk {
        return None;
    };
    let mut lo1: u8 = if fold { std_text_ascii_lower(c1) } else { c1 };
    let mut lo2: u8 = if fold { std_text_ascii_lower(c2) } else { c2 };
    let mut m1: u8 = if fold { fold_mask(lo1) } else { 0u8 };
    let mut m2: u8 = if fold { fold_mask(lo2) } else { 0u8 };
    let mut f1: usize = if fold {
        freq_fold(c1)
    } else {
        ((rx_BYTE_FREQ)[(c1 as usize)] as usize)
    };
    let mut f2: usize = if fold {
        freq_fold(c2)
    } else {
        ((rx_BYTE_FREQ)[(c2 as usize)] as usize)
    };
    let mut anchor_second: bool = if b1_sk {
        true
    } else if b2_sk {
        false
    } else {
        (f2 <= f1)
    };
    let (has_range, cls_lo, cls_span) = byteset_contiguous_range(cls);
    Some(ClassPair {
        b1: lo1,
        m1: m1,
        b2: lo2,
        m2: m2,
        min_rep: min_rep,
        cls_lo: cls_lo,
        cls_span: cls_span,
        has_range: has_range,
        anchor_second: anchor_second,
        b1_sk: b1_sk,
        b2_sk: b2_sk,
        whole: true,
        cls: cls,
    })
}
