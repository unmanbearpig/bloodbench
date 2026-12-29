// Ported from pkg/walk/ignore/index.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/ignore/index.blood:5
pub fn is_path_lit_range(mut pat: &[u8], mut lo: usize, mut hi: usize) -> bool {
    let mut i: usize = lo;
    while (i < hi) {
        let mut b: u8 = (pat)[i];
        if (((((b == 42u8) || (b == 63u8)) || (b == 91u8)) || (b == 92u8)) || (b == 123u8)) {
            return false;
        };
        i = (i + 1usize);
    }
    true
}

// pkg/walk/ignore/index.blood:17
#[inline]
pub fn lit_mask32(mut pat: &[u8], mut lo: usize, mut hi: usize) -> u32 {
    let mut m: u32 = 0u32;
    for i in lo..hi {
        let mut b: u8 = (pat)[i];
        if (b != 47u8) && (b != 92u8) {
            m = (m | (1u32 << ((b & 31u8) as u32)));
        };
    }
    m
}

// pkg/walk/ignore/index.blood:24
pub fn classify_single_seg(
    mut pat: &str,
    mut gs: usize,
    mut bucket: Bucket,
    mut klo: u16,
    mut klen: u16,
    mut eff_anchored: bool,
) -> RulePlan {
    let mut n: usize = (*pat).len();
    let mut runs: usize = 0usize;
    let mut r1_lo: usize = 0usize;
    let mut r1_hi: usize = 0usize;
    let mut r2_lo: usize = 0usize;
    let mut r2_hi: usize = 0usize;
    let mut i: usize = gs;
    while (i < n) {
        let mut b: u8 = (pat).as_bytes()[i];
        if ((((b == 63u8) || (b == b'[')) || (b == b'\\')) || (b == b'{')) {
            return RulePlan {
                bucket: bucket,
                match_kind: MK_LEAF_GLOB,
                eff_anchored: eff_anchored,
                has_first_hint: false,
                hint: 0u8,
                key_off: klo,
                key_len: klen,
                p_off: (gs as u16),
                p_len: ((n - gs) as u16),
                s_off: 0u16,
                s_len: 0u16,
            };
        };
        if (b == 42u8) {
            let mut lo: usize = i;
            while (i < n) && ((pat).as_bytes()[i] == 42u8) {
                i = (i + 1usize);
            }
            runs = (runs + 1usize);
            if (runs == 1usize) {
                r1_lo = lo;
                r1_hi = i;
            } else if (runs == 2usize) {
                r2_lo = lo;
                r2_hi = i;
            } else {
                return RulePlan {
                    bucket: bucket,
                    match_kind: MK_LEAF_GLOB,
                    eff_anchored: eff_anchored,
                    has_first_hint: false,
                    hint: 0u8,
                    key_off: klo,
                    key_len: klen,
                    p_off: (gs as u16),
                    p_len: ((n - gs) as u16),
                    s_off: 0u16,
                    s_len: 0u16,
                };
            };
        } else {
            i = (i + 1usize);
        };
    }
    if (runs == 1usize) {
        let mut plen: usize = (r1_lo - gs);
        let mut slen: usize = (n - r1_hi);
        if (plen == 0usize) && (slen == 0usize) {
            return RulePlan {
                bucket: bucket,
                match_kind: MK_ALWAYS,
                eff_anchored: eff_anchored,
                has_first_hint: false,
                hint: 0u8,
                key_off: klo,
                key_len: klen,
                p_off: 0u16,
                p_len: 0u16,
                s_off: 0u16,
                s_len: 0u16,
            };
        };
        if (plen == 0usize) {
            if let Bucket::Ext = (bucket)
                && ((r1_hi + 1usize) == (klo as usize))
                && ((pat).as_bytes()[r1_hi] == b'.')
            {
                return RulePlan {
                    bucket: bucket,
                    match_kind: MK_ALWAYS,
                    eff_anchored: eff_anchored,
                    has_first_hint: false,
                    hint: 0u8,
                    key_off: klo,
                    key_len: klen,
                    p_off: 0u16,
                    p_len: 0u16,
                    s_off: 0u16,
                    s_len: 0u16,
                };
            };
            return RulePlan {
                bucket: bucket,
                match_kind: MK_LEAF_SUFFIX,
                eff_anchored: eff_anchored,
                has_first_hint: false,
                hint: (pat).as_bytes()[(n - 1usize)],
                key_off: klo,
                key_len: klen,
                p_off: 0u16,
                p_len: 0u16,
                s_off: (r1_hi as u16),
                s_len: (slen as u16),
            };
        };
        if (slen == 0usize) {
            return RulePlan {
                bucket: bucket,
                match_kind: MK_LEAF_PREFIX,
                eff_anchored: eff_anchored,
                has_first_hint: true,
                hint: (pat).as_bytes()[gs],
                key_off: klo,
                key_len: klen,
                p_off: (gs as u16),
                p_len: (plen as u16),
                s_off: 0u16,
                s_len: 0u16,
            };
        };
        let mut aklo: u16 = if let Bucket::General = (bucket) {
            ((pat).as_bytes()[(n - 1usize)] as u16)
        } else {
            klo
        };
        return RulePlan {
            bucket: bucket,
            match_kind: MK_LEAF_AFFIX,
            eff_anchored: eff_anchored,
            has_first_hint: true,
            hint: (pat).as_bytes()[gs],
            key_off: aklo,
            key_len: klen,
            p_off: (gs as u16),
            p_len: (plen as u16),
            s_off: (r1_hi as u16),
            s_len: (slen as u16),
        };
    };
    if (runs == 2usize) && (r1_lo == gs) && (r2_hi == n) && (r2_lo > r1_hi) {
        let mut mk32: u32 = if let Bucket::General = (bucket) {
            lit_mask32((pat).as_bytes(), r1_hi, r2_lo)
        } else {
            0u32
        };
        return RulePlan {
            bucket: bucket,
            match_kind: MK_LEAF_CONTAINS,
            eff_anchored: eff_anchored,
            has_first_hint: false,
            hint: (pat).as_bytes()[(r2_lo - 1usize)],
            key_off: if let Bucket::General = (bucket) {
                ((mk32 & 0xffffu32) as u16)
            } else {
                klo
            },
            key_len: if let Bucket::General = (bucket) {
                ((mk32 >> 16u32) as u16)
            } else {
                klen
            },
            p_off: (r1_hi as u16),
            p_len: ((r2_lo - r1_hi) as u16),
            s_off: 0u16,
            s_len: 0u16,
        };
    };
    RulePlan {
        bucket: bucket,
        match_kind: MK_LEAF_GLOB,
        eff_anchored: eff_anchored,
        has_first_hint: false,
        hint: 0u8,
        key_off: klo,
        key_len: klen,
        p_off: (gs as u16),
        p_len: ((n - gs) as u16),
        s_off: 0u16,
        s_len: 0u16,
    }
}

// pkg/walk/ignore/index.blood:105
pub fn classify_rule(mut pat: &str, mut anchored: bool) -> RulePlan {
    let mut n: usize = (*pat).len();
    if ((n == 0usize) || (n > MAX_FAST_PAT)) {
        return RulePlan {
            bucket: Bucket::General,
            match_kind: MK_GLOB,
            eff_anchored: anchored,
            has_first_hint: false,
            hint: 0u8,
            key_off: 0u16,
            key_len: 0u16,
            p_off: 0u16,
            p_len: 0u16,
            s_off: 0u16,
            s_len: 0u16,
        };
    };
    if ((pat).as_bytes()[0usize] == 42u8) && (n >= 3usize) && ((pat).as_bytes()[1usize] == b'.') {
        let mut ok_ext: bool = true;
        let mut j: usize = 2usize;
        while (j < n) {
            let mut b: u8 = (pat).as_bytes()[j];
            if (((((((b == 42u8) || (b == b'.')) || (b == b'/')) || (b == 63u8)) || (b == b'['))
                || (b == b'\\'))
                || (b == b'{'))
            {
                ok_ext = false;
                break;
            };
            j = (j + 1usize);
        }
        if ok_ext {
            return RulePlan {
                bucket: Bucket::Ext,
                match_kind: MK_ALWAYS,
                eff_anchored: anchored,
                has_first_hint: false,
                hint: 0u8,
                key_off: 2u16,
                key_len: ((n - 2usize) as u16),
                p_off: 0u16,
                p_len: 0u16,
                s_off: 0u16,
                s_len: 0u16,
            };
        };
    };
    let mut gs: usize = if anchored {
        strip_globstar_prefix(pat)
    } else {
        0usize
    };
    let mut seg_lo: usize = if anchored {
        pat_leaf_start(pat, 0usize)
    } else {
        0usize
    };
    let mut single_seg: bool = (seg_lo == gs);
    let mut is_bare_gs: bool = ((((n - gs) == 2usize) && ((pat).as_bytes()[gs] == 42u8))
        && ((pat).as_bytes()[(gs + 1usize)] == 42u8));
    let mut eff_anchored: bool = if single_seg && ((gs > 0usize) || is_bare_gs) {
        false
    } else {
        anchored
    };
    let mut bucket: Bucket = Bucket::General;
    let mut klo: u16 = 0u16;
    let mut klen: u16 = 0u16;
    let mut all_lit: bool = (seg_lo < n);
    if (seg_lo < n) {
        let mut tail_lo: usize = seg_lo;
        let mut i: usize = seg_lo;
        while (i < n) {
            let mut b: u8 = (pat).as_bytes()[i];
            if (b == b'\\') {
                all_lit = false;
                i = if ((i + 1usize) < n) { (i + 2usize) } else { n };
                tail_lo = i;
            } else if (b == b'[') {
                all_lit = false;
                i = skip_class((pat).as_bytes(), i, n);
                tail_lo = i;
            } else if (((b == 42u8) || (b == 63u8)) || (b == b'{')) {
                all_lit = false;
                i = (i + 1usize);
                tail_lo = i;
            } else {
                i = (i + 1usize);
            };
        }
        if all_lit {
            bucket = Bucket::Exact;
            klo = (seg_lo as u16);
            klen = ((n - seg_lo) as u16);
        } else {
            let mut dot: usize = n;
            while (dot > tail_lo) {
                dot = (dot - 1usize);
                if ((pat).as_bytes()[dot] == b'.') {
                    if ((dot + 1usize) < n) {
                        bucket = Bucket::Ext;
                        klo = ((dot + 1usize) as u16);
                        klen = (((n - dot) - 1usize) as u16);
                    };
                    break;
                };
            }
        };
    };
    if single_seg {
        if all_lit {
            return RulePlan {
                bucket: bucket,
                match_kind: MK_ALWAYS,
                eff_anchored: eff_anchored,
                has_first_hint: false,
                hint: 0u8,
                key_off: klo,
                key_len: klen,
                p_off: 0u16,
                p_len: 0u16,
                s_off: 0u16,
                s_len: 0u16,
            };
        };
        return classify_single_seg(pat, gs, bucket, klo, klen, eff_anchored);
    };
    if is_path_lit_range((pat).as_bytes(), 0usize, n) {
        return RulePlan {
            bucket: bucket,
            match_kind: MK_PATH_LIT,
            eff_anchored: eff_anchored,
            has_first_hint: true,
            hint: (pat).as_bytes()[0usize],
            key_off: klo,
            key_len: klen,
            p_off: 0u16,
            p_len: (n as u16),
            s_off: 0u16,
            s_len: 0u16,
        };
    };
    if (n >= 4usize)
        && ((pat).as_bytes()[(n - 3usize)] == b'/')
        && ((pat).as_bytes()[(n - 2usize)] == 42u8)
        && ((pat).as_bytes()[(n - 1usize)] == 42u8)
    {
        if is_path_lit_range((pat).as_bytes(), 0usize, (n - 3usize)) {
            return RulePlan {
                bucket: bucket,
                match_kind: MK_PATH_PREFIX,
                eff_anchored: eff_anchored,
                has_first_hint: true,
                hint: (pat).as_bytes()[0usize],
                key_off: klo,
                key_len: klen,
                p_off: 0u16,
                p_len: ((n - 3usize) as u16),
                s_off: 0u16,
                s_len: 0u16,
            };
        };
        if (gs > 0usize)
            && (n >= (gs + 4usize))
            && ((pat).as_bytes()[gs] != b'/')
            && ((pat).as_bytes()[(n - 4usize)] != b'/')
            && is_path_lit_range((pat).as_bytes(), gs, (n - 3usize))
        {
            let mut mk32: u32 = lit_mask32((pat).as_bytes(), gs, (n - 3usize));
            return RulePlan {
                bucket: Bucket::General,
                match_kind: MK_PATH_CONTAINS,
                eff_anchored: eff_anchored,
                has_first_hint: false,
                hint: (pat).as_bytes()[(n - 4usize)],
                key_off: ((mk32 & 0xffffu32) as u16),
                key_len: ((mk32 >> 16u32) as u16),
                p_off: (gs as u16),
                p_len: (((n - 3usize) - gs) as u16),
                s_off: 0u16,
                s_len: 0u16,
            };
        };
    };
    let mut fb: u8 = (pat).as_bytes()[0usize];
    let mut has_fb: bool = ((((((gs == 0usize) && (fb != 42u8)) && (fb != 63u8)) && (fb != 91u8))
        && (fb != 92u8))
        && (fb != 123u8));
    RulePlan {
        bucket: bucket,
        match_kind: MK_GLOB,
        eff_anchored: eff_anchored,
        has_first_hint: has_fb,
        hint: if has_fb { fb } else { 0u8 },
        key_off: klo,
        key_len: klen,
        p_off: 0u16,
        p_len: 0u16,
        s_off: 0u16,
        s_len: 0u16,
    }
}

// pkg/walk/ignore/index.blood:226
pub fn bucket_push_fold(
    mut m: &mut HashMap<String, usize>,
    mut pattern: &str,
    mut klo: usize,
    mut khi: usize,
    mut case_mode: CaseMode,
    mut head: usize,
) -> usize {
    if !(matches!(case_mode, CaseMode::Insensitive)) {
        if (klo == 0usize) && (khi == (*pattern).len()) {
            return bucket_push(&mut (*m), pattern, head);
        };
        return bucket_push(&mut (*m), &(&(pattern)[klo..khi]), head);
    };
    if (klo == 0usize) && (khi == (*pattern).len()) {
        return bucket_push(&mut (*m), &(lower_ascii_str(pattern)), head);
    };
    let mut sub: String = (&(pattern)[klo..khi]).to_owned();
    bucket_push(&mut (*m), &(lower_ascii_str(&(sub))), head)
}

// pkg/walk/ignore/index.blood:237
pub fn bucket_pop_fold(
    mut m: &mut HashMap<String, usize>,
    mut pattern: &str,
    mut klo: usize,
    mut khi: usize,
    mut case_mode: CaseMode,
    mut prev: usize,
) -> () {
    if !(matches!(case_mode, CaseMode::Insensitive)) {
        if (klo == 0usize) && (khi == (*pattern).len()) {
            bucket_pop(&mut (*m), pattern, prev);
        } else {
            bucket_pop(&mut (*m), &(&(pattern)[klo..khi]), prev);
        };
        return ();
    };
    if (klo == 0usize) && (khi == (*pattern).len()) {
        bucket_pop(&mut (*m), &(lower_ascii_str(pattern)), prev);
    } else {
        let mut sub: String = (&(pattern)[klo..khi]).to_owned();
        bucket_pop(&mut (*m), &(lower_ascii_str(&(sub))), prev);
    };
}

// pkg/walk/ignore/index.blood:250
pub fn bucket_push(mut m: &mut HashMap<String, usize>, mut key: &str, mut head: usize) -> usize {
    m.insert(key.to_owned(), head).unwrap_or(0)
}

// pkg/walk/ignore/index.blood:257
pub fn bucket_pop(mut m: &mut HashMap<String, usize>, mut key: &str, mut prev: usize) -> () {
    if prev == 0 {
        m.remove(key);
    } else if let Some(slot) = m.get_mut(key) {
        *slot = prev;
    }
}
