// Ported from pkg/walk/ignore/eval.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/ignore/eval.blood:7
#[inline]
pub fn bloom_bits_pair(mut c0b: u8, mut c1b: u8, mut len: usize) -> (usize, usize) {
    let mut c0: usize = (c0b as usize);
    let mut c1: usize = (c1b as usize);
    let mut h0: usize = ((((c0 * 37usize) ^ (c1 * 17usize)) ^ (len * 13usize)) & 63usize);
    let mut h1: usize =
        (((((c0 * 7usize) ^ (c1 * 53usize)) ^ (len * 29usize)) ^ (c0 >> 2usize)) & 63usize);
    ((1usize << h0), (1usize << h1))
}

// pkg/walk/ignore/eval.blood:18
#[inline]
pub fn bloom_bits(
    mut s: &[u8],
    mut lo: usize,
    mut hi: usize,
    mut case_mode: CaseMode,
) -> (usize, usize) {
    let mut fold: bool = matches!(case_mode, CaseMode::Insensitive);
    let mut c0b: u8 = if fold {
        std_text_ascii_lower((s)[lo])
    } else {
        (s)[lo]
    };
    let mut c1b: u8 = if fold {
        std_text_ascii_lower((s)[(hi - 1usize)])
    } else {
        (s)[(hi - 1usize)]
    };
    bloom_bits_pair(c0b, c1b, (hi - lo))
}

// pkg/walk/ignore/eval.blood:27
#[inline]
pub fn path_bytes_eq_in(
    mut flavor: std_path_PathFlavor,
    mut a: &[u8],
    mut ao: usize,
    mut b: &[u8],
    mut bo: usize,
    mut len: usize,
    mut case_mode: CaseMode,
) -> bool {
    match flavor {
        std_path_PathFlavor::Posix => {
            if !(matches!(case_mode, CaseMode::Insensitive)) {
                std_bytes_eq(&(&(a)[ao..(ao + len)]), &(&(b)[bo..(bo + len)]))
            } else {
                bytes_eq_ci(a, ao, b, bo, len)
            }
        }
        std_path_PathFlavor::Windows => {
            for i in 0usize..len {
                let mut ca: u8 = (a)[(ao + i)];
                let mut cb: u8 = (b)[(bo + i)];
                if !(byte_eq(ca, cb, case_mode))
                    && !(((ca == 47u8) || (ca == 92u8)) && ((cb == 47u8) || (cb == 92u8)))
                {
                    return false;
                };
            }
            true
        }
    }
}

// pkg/walk/ignore/eval.blood:49
pub fn has_seg_seq_in(
    mut flavor: std_path_PathFlavor,
    mut text: &[u8],
    mut ts: usize,
    mut te: usize,
    mut pat: &[u8],
    mut po: usize,
    mut plen: usize,
    mut last_b: u8,
    mut case_mode: CaseMode,
) -> bool {
    if (((te <= ts) || ((te - ts) < plen)) || (plen == 0usize)) {
        return false;
    };
    let mut pos: usize = ((ts + plen) - 1usize);
    let mut fold: bool = matches!(case_mode, CaseMode::Insensitive);
    let mut last_lo: u8 = if fold {
        std_text_ascii_lower(last_b)
    } else {
        last_b
    };
    while (pos < te) {
        let mut hit: usize = find_byte_ci(text, pos, te, last_lo, fold);
        if (hit >= te) {
            return false;
        };
        let mut end: usize = (hit + 1usize);
        if ((end == te) || std_path_is_sep_in(flavor, (text)[end]))
            && (((end - plen) == ts) || std_path_is_sep_in(flavor, (text)[((end - plen) - 1usize)]))
            && ((plen == 1usize)
                || path_bytes_eq_in(flavor, pat, po, text, (end - plen), plen, case_mode))
        {
            return true;
        };
        pos = end;
    }
    false
}

// pkg/walk/ignore/eval.blood:69
pub fn base_sub_in(
    mut flavor: std_path_PathFlavor,
    mut base: &[u8],
    mut rel: &[u8],
    mut case_mode: CaseMode,
) -> usize {
    if (base.len() == 0usize) {
        return 0usize;
    };
    if (rel.len() > base.len())
        && std_path_is_sep_in(flavor, (rel)[base.len()])
        && path_bytes_eq_in(flavor, rel, 0usize, base, 0usize, base.len(), case_mode)
    {
        (base.len() + 1usize)
    } else {
        (rel.len() + 1usize)
    }
}

// pkg/walk/ignore/eval.blood:81
pub fn base_sub(mut base: &[u8], mut rel: &[u8], mut case_mode: CaseMode) -> usize {
    base_sub_in(std_path_host_flavor(), base, rel, case_mode)
}

// pkg/walk/ignore/eval.blood:91
pub fn base_sub_parent_in(
    mut flavor: std_path_PathFlavor,
    mut base: &[u8],
    mut parent_rel: &[u8],
    mut case_mode: CaseMode,
) -> usize {
    let mut blen: usize = base.len();
    if (blen == 0usize) {
        return 0usize;
    };
    let mut plen: usize = parent_rel.len();
    if (plen < blen) {
        return NO_SUB;
    };
    if (plen == blen) {
        if path_bytes_eq_in(flavor, parent_rel, 0usize, base, 0usize, blen, case_mode) {
            (blen + 1usize)
        } else {
            NO_SUB
        }
    } else if std_path_is_sep_in(flavor, (parent_rel)[blen])
        && path_bytes_eq_in(flavor, parent_rel, 0usize, base, 0usize, blen, case_mode)
    {
        (blen + 1usize)
    } else {
        NO_SUB
    }
}

// pkg/walk/ignore/eval.blood:106
pub fn eval_raw_rules_full(
    mut ig: &Ignore,
    mut rel: &[u8],
    mut leaf: usize,
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut anc_buf: &mut Bytes,
) -> () {
    let mut k: usize = ((*ig).raw_rules).len();
    while (k > 0usize) {
        k -= 1usize;
        let mut rr: RawRule = ((*ig).raw_rules)[k].clone();
        if (rr.score <= (*best)) {
            continue;
        };
        if ((rr.score & SCORE_SEQ_MASK) <= (*ig).git_floor) && rr.is_git {
            continue;
        };
        if rr.dir_only && !(matches!(kind, EntryKind::Dir)) {
            continue;
        };
        let mut pat: &[u8] = (rr.pattern).as_slice();
        let mut hit: bool = if rr.is_anc {
            if rr.anchored {
                match_ancestor_anchored_into(
                    pat,
                    &((((*ig).bases)[rr.base]).as_slice()),
                    rel,
                    (*ig).case_mode,
                    &mut (*anc_buf),
                )
            } else {
                leaf_seg_fast(
                    pat,
                    0usize,
                    pat.len(),
                    rel,
                    leaf,
                    rel.len(),
                    (*ig).case_mode,
                )
            }
        } else {
            let mut sub: usize =
                base_sub(&((((*ig).bases)[rr.base]).as_slice()), rel, (*ig).case_mode);
            if (sub > rel.len()) {
                false
            } else if rr.anchored {
                glob_at_plain(pat, 0usize, rel, sub, (*ig).case_mode)
            } else {
                leaf_seg_fast(
                    pat,
                    0usize,
                    pat.len(),
                    rel,
                    leaf,
                    rel.len(),
                    (*ig).case_mode,
                )
            }
        };
        if hit {
            (*best) = rr.score;
            (*state) = !(rr.negated);
        };
    }
}

// pkg/walk/ignore/eval.blood:134
pub fn eval_raw_rules_entry_in(
    mut flavor: std_path_PathFlavor,
    mut ig: &Ignore,
    mut git_floor: usize,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    let mut k: usize = ((*ig).raw_rules).len();
    while (k > 0usize) {
        k -= 1usize;
        let mut rr: RawRule = ((*ig).raw_rules)[k].clone();
        if (rr.score <= (*best)) {
            continue;
        };
        if ((rr.score & SCORE_SEQ_MASK) <= git_floor) && rr.is_git {
            continue;
        };
        if rr.dir_only && !(matches!(kind, EntryKind::Dir)) {
            continue;
        };
        let mut pat: &[u8] = (rr.pattern).as_slice();
        let mut hit: bool = if !(rr.anchored) {
            if rr.is_anc {
                leaf_seg_fast(
                    pat,
                    0usize,
                    pat.len(),
                    name,
                    0usize,
                    name.len(),
                    (*ig).case_mode,
                )
            } else {
                let mut sub: usize = base_sub_parent_in(
                    flavor,
                    &((((*ig).bases)[rr.base]).as_slice()),
                    parent_rel,
                    (*ig).case_mode,
                );
                ((sub != NO_SUB)
                    && leaf_seg_fast(
                        pat,
                        0usize,
                        pat.len(),
                        name,
                        0usize,
                        name.len(),
                        (*ig).case_mode,
                    ))
            }
        } else if (parent_rel.len() == 0usize) {
            if rr.is_anc {
                match_ancestor_anchored_into(
                    pat,
                    &((((*ig).bases)[rr.base]).as_slice()),
                    name,
                    (*ig).case_mode,
                    &mut ((*scratch).anc_buf),
                )
            } else {
                let mut sub: usize = base_sub_in(
                    flavor,
                    &((((*ig).bases)[rr.base]).as_slice()),
                    name,
                    (*ig).case_mode,
                );
                ((sub <= name.len()) && glob_at_plain(pat, 0usize, name, sub, (*ig).case_mode))
            }
        } else {
            if !((*scratch).ready) {
                fill_joined_rel_in(flavor, &mut ((*scratch).buf), parent_rel, name);
                (*scratch).ready = true;
            };
            let mut full: &[u8] = ((*scratch).buf).as_slice();
            if rr.is_anc {
                match_ancestor_anchored_into(
                    pat,
                    &((((*ig).bases)[rr.base]).as_slice()),
                    full,
                    (*ig).case_mode,
                    &mut ((*scratch).anc_buf),
                )
            } else {
                let mut sub: usize = base_sub_in(
                    flavor,
                    &((((*ig).bases)[rr.base]).as_slice()),
                    full,
                    (*ig).case_mode,
                );
                ((sub <= full.len()) && glob_at_plain(pat, 0usize, full, sub, (*ig).case_mode))
            }
        };
        if hit {
            (*best) = rr.score;
            (*state) = !(rr.negated);
        };
    }
}

// pkg/walk/ignore/eval.blood:179
pub fn contains_range_hint(
    mut text: &[u8],
    mut ts: usize,
    mut te: usize,
    mut pat: &[u8],
    mut po: usize,
    mut plen: usize,
    mut last_b: u8,
    mut mode: CaseMode,
) -> bool {
    if ((te - ts) < plen) {
        return false;
    };
    let mut fold: bool = matches!(mode, CaseMode::Insensitive);
    let mut first_b: u8 = if fold {
        std_text_ascii_lower((pat)[po])
    } else {
        (pat)[po]
    };
    let mut pos: usize = ((ts + plen) - 1usize);
    while (pos < te) {
        let mut hit: usize = find_byte_ci(text, pos, te, last_b, fold);
        if (hit >= te) {
            return false;
        };
        let mut st: usize = ((hit + 1usize) - plen);
        let mut f: u8 = if fold {
            std_text_ascii_lower((text)[st])
        } else {
            (text)[st]
        };
        if ((plen == 1usize)
            || ((f == first_b)
                && ((plen == 2usize)
                    || (if !(fold) {
                        std_bytes_eq(&(&(pat)[po..(po + plen)]), &(&(text)[st..(st + plen)]))
                    } else {
                        bytes_eq_ci(pat, po, text, st, plen)
                    }))))
        {
            return true;
        };
        pos = (hit + 1usize);
    }
    false
}

// pkg/walk/ignore/eval.blood:197
pub fn match_leaf_rule(
    mut ig: &Ignore,
    mut idx: usize,
    mut m: RuleMeta,
    mut text: &[u8],
    mut ls: usize,
    mut le: usize,
) -> bool {
    let mut mk: u8 = m.match_kind;
    if (mk == MK_ALWAYS) {
        return true;
    };
    let mut llen: usize = (le - ls);
    let mut mode: CaseMode = (*ig).case_mode;
    let mut fold: bool = matches!(mode, CaseMode::Insensitive);
    if (mk == MK_LEAF_SUFFIX) {
        let mut slen: usize = (m.s_len as usize);
        if ((llen < slen)
            || ((if fold {
                std_text_ascii_lower((text)[(le - 1usize)])
            } else {
                (text)[(le - 1usize)]
            }) != m.hint))
        {
            return false;
        };
        let mut pb: &[u8] = ((((*ig).rules)[idx]).pattern).as_bytes();
        let mut so: usize = (m.s_off as usize);
        return ((slen == 1usize)
            || (if !(fold) {
                std_bytes_eq(&(&(pb)[so..(so + slen)]), &(&(text)[(le - slen)..le]))
            } else {
                bytes_eq_ci(pb, so, text, (le - slen), slen)
            }));
    };
    if (mk == MK_LEAF_PREFIX) {
        let mut plen: usize = (m.p_len as usize);
        if ((llen < plen)
            || ((if fold {
                std_text_ascii_lower((text)[ls])
            } else {
                (text)[ls]
            }) != m.hint))
        {
            return false;
        };
        let mut pb: &[u8] = ((((*ig).rules)[idx]).pattern).as_bytes();
        let mut po: usize = (m.p_off as usize);
        return ((plen == 1usize)
            || (if !(fold) {
                std_bytes_eq(&(&(pb)[po..(po + plen)]), &(&(text)[ls..(ls + plen)]))
            } else {
                bytes_eq_ci(pb, po, text, ls, plen)
            }));
    };
    if (mk == MK_LEAF_AFFIX) {
        let mut plen: usize = (m.p_len as usize);
        let mut slen: usize = (m.s_len as usize);
        if ((llen < (plen + slen))
            || ((if fold {
                std_text_ascii_lower((text)[ls])
            } else {
                (text)[ls]
            }) != m.hint))
        {
            return false;
        };
        let mut pb: &[u8] = ((((*ig).rules)[idx]).pattern).as_bytes();
        let mut po: usize = (m.p_off as usize);
        let mut so: usize = (m.s_off as usize);
        return if !(fold) {
            (std_bytes_eq(&(&(pb)[po..(po + plen)]), &(&(text)[ls..(ls + plen)]))
                && std_bytes_eq(&(&(pb)[so..(so + slen)]), &(&(text)[(le - slen)..le])))
        } else {
            (bytes_eq_ci(pb, po, text, ls, plen) && bytes_eq_ci(pb, so, text, (le - slen), slen))
        };
    };
    if (mk == MK_LEAF_CONTAINS) {
        return contains_range_hint(
            text,
            ls,
            le,
            ((((*ig).rules)[idx]).pattern).as_bytes(),
            (m.p_off as usize),
            (m.p_len as usize),
            m.hint,
            mode,
        );
    };
    let mut po: usize = (m.p_off as usize);
    leaf_seg_fast(
        ((((*ig).rules)[idx]).pattern).as_bytes(),
        po,
        (po + (m.p_len as usize)),
        text,
        ls,
        le,
        mode,
    )
}

// pkg/walk/ignore/eval.blood:230
pub fn match_ancestor_lit(mut pat: &str, mut prefix: &[u8], mut rel: &[u8]) -> bool {
    let mut plen: usize = prefix.len();
    if (((*pat).len() != ((plen + 1usize) + rel.len())) || ((pat).as_bytes()[plen] != b'/')) {
        return false;
    };
    (bytes_eq_exact(pat, 0usize, prefix, 0usize, plen)
        && bytes_eq_exact(pat, (plen + 1usize), rel, 0usize, rel.len()))
}

// pkg/walk/ignore/eval.blood:237
pub fn match_ancestor_prefix(
    mut pat: &str,
    mut p_len: usize,
    mut prefix: &[u8],
    mut rel: &[u8],
) -> bool {
    let mut total: usize = ((prefix.len() + 1usize) + rel.len());
    if (total <= p_len) {
        return false;
    };
    if (p_len == prefix.len()) {
        return bytes_eq_exact(pat, 0usize, prefix, 0usize, p_len);
    };
    if (p_len < prefix.len()) {
        return (((prefix)[p_len] == 47u8) && bytes_eq_exact(pat, 0usize, prefix, 0usize, p_len));
    };
    let mut rem: usize = ((p_len - prefix.len()) - 1usize);
    (((((pat).as_bytes()[prefix.len()] == b'/') && ((rel)[rem] == 47u8))
        && bytes_eq_exact(pat, 0usize, prefix, 0usize, prefix.len()))
        && bytes_eq_exact(pat, (prefix.len() + 1usize), rel, 0usize, rem))
}

// pkg/walk/ignore/eval.blood:254
pub fn eval_rule_in(
    mut flavor: std_path_PathFlavor,
    mut ig: &Ignore,
    mut idx: usize,
    mut m: RuleMeta,
    mut rel: &[u8],
    mut leaf: usize,
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut anc_buf: &mut Bytes,
) -> () {
    if (m.score <= (*best)) {
        return ();
    };
    if ((m.score & SCORE_SEQ_MASK) <= (*ig).git_floor) && ((m.flags & FLAG_IS_GIT_TIER) != 0u8) {
        return ();
    };
    if ((m.flags & FLAG_DIR_ONLY) != 0u8) && !(matches!(kind, EntryKind::Dir)) {
        return ();
    };
    let mut mk: u8 = m.match_kind;
    let mut is_anc: bool = ((m.flags & FLAG_IS_ANCESTOR) != 0u8);
    let mut eff_anc: bool = ((m.flags & FLAG_EFF_ANCHORED) != 0u8);
    if (mk <= MK_LEAF_GLOB) {
        if is_anc {
            if eff_anc {
                return ();
            };
            if !(match_leaf_rule(&(*ig), idx, m, rel, leaf, rel.len())) {
                return ();
            };
        } else {
            if !(match_leaf_rule(&(*ig), idx, m, rel, leaf, rel.len())) {
                return ();
            };
            let mut sub: usize = if ((m.flags & FLAG_EMPTY_BASE) != 0u8) {
                0usize
            } else {
                base_sub_in(
                    flavor,
                    &((((*ig).bases)[m.base]).as_slice()),
                    rel,
                    (*ig).case_mode,
                )
            };
            if ((sub > rel.len()) || (eff_anc && (leaf != sub))) {
                return ();
            };
        };
        (*best) = m.score;
        (*state) = ((m.flags & FLAG_NEGATED) == 0u8);
        return ();
    };
    let mut fold: bool = matches!((*ig).case_mode, CaseMode::Insensitive);
    let mut hit: bool = if is_anc {
        let mut base: &[u8] = (((*ig).bases)[m.base]).as_slice();
        if ((m.flags & FLAG_HAS_FIRST_HINT) != 0u8)
            && ((base.len() == 0usize)
                || ((if fold {
                    std_text_ascii_lower((base)[0usize])
                } else {
                    (base)[0usize]
                }) != m.hint))
        {
            false
        } else if !(fold) && (mk == MK_PATH_LIT) {
            match_ancestor_lit(&((((*ig).rules)[idx]).pattern), base, rel)
        } else if !(fold) && (mk == MK_PATH_PREFIX) {
            match_ancestor_prefix(
                &((((*ig).rules)[idx]).pattern),
                (m.p_len as usize),
                base,
                rel,
            )
        } else {
            match_ancestor_anchored_into(
                ((((*ig).rules)[idx]).pattern).as_bytes(),
                base,
                rel,
                (*ig).case_mode,
                &mut (*anc_buf),
            )
        }
    } else {
        let mut sub: usize = if ((m.flags & FLAG_EMPTY_BASE) != 0u8) {
            0usize
        } else {
            base_sub_in(
                flavor,
                &((((*ig).bases)[m.base]).as_slice()),
                rel,
                (*ig).case_mode,
            )
        };
        if (sub > rel.len()) {
            false
        } else if ((m.flags & FLAG_HAS_FIRST_HINT) != 0u8)
            && ((sub >= rel.len())
                || ((if fold {
                    std_text_ascii_lower((rel)[sub])
                } else {
                    (rel)[sub]
                }) != m.hint))
        {
            false
        } else if (mk == MK_PATH_LIT) {
            let mut plen: usize = (m.p_len as usize);
            (((rel.len() - sub) == plen)
                && path_bytes_eq_in(
                    flavor,
                    ((((*ig).rules)[idx]).pattern).as_bytes(),
                    0usize,
                    rel,
                    sub,
                    plen,
                    (*ig).case_mode,
                ))
        } else if (mk == MK_PATH_PREFIX) {
            let mut plen: usize = (m.p_len as usize);
            ((((rel.len() - sub) > plen) && std_path_is_sep_in(flavor, (rel)[(sub + plen)]))
                && path_bytes_eq_in(
                    flavor,
                    ((((*ig).rules)[idx]).pattern).as_bytes(),
                    0usize,
                    rel,
                    sub,
                    plen,
                    (*ig).case_mode,
                ))
        } else if (mk == MK_PATH_CONTAINS) {
            let mut par_end: usize = if let std_path_PathFlavor::Posix = (flavor) {
                if (leaf > sub) { (leaf - 1usize) } else { sub }
            } else {
                let mut k: usize = rel.len();
                while (k > sub) && !(std_path_is_sep_in(flavor, (rel)[(k - 1usize)])) {
                    k = (k - 1usize);
                }
                if (k > sub) { (k - 1usize) } else { sub }
            };
            has_seg_seq_in(
                flavor,
                rel,
                sub,
                par_end,
                ((((*ig).rules)[idx]).pattern).as_bytes(),
                (m.p_off as usize),
                (m.p_len as usize),
                m.hint,
                (*ig).case_mode,
            )
        } else {
            glob_at_plain(
                ((((*ig).rules)[idx]).pattern).as_bytes(),
                0usize,
                rel,
                if eff_anc { sub } else { leaf },
                (*ig).case_mode,
            )
        }
    };
    if hit {
        (*best) = m.score;
        (*state) = ((m.flags & FLAG_NEGATED) == 0u8);
    };
}

// pkg/walk/ignore/eval.blood:320
pub fn eval_rule(
    mut ig: &Ignore,
    mut idx: usize,
    mut m: RuleMeta,
    mut rel: &[u8],
    mut leaf: usize,
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut anc_buf: &mut Bytes,
) -> () {
    eval_rule_in(
        std_path_host_flavor(),
        &(*ig),
        idx,
        m,
        rel,
        leaf,
        kind,
        &mut (*best),
        &mut (*state),
        &mut (*anc_buf),
    );
}

// pkg/walk/ignore/eval.blood:328
pub fn Ignore_scan_chain(
    mut ig: &Ignore,
    mut start: usize,
    mut rel: &[u8],
    mut leaf: usize,
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut anc_buf: &mut Bytes,
) -> () {
    let mut head: usize = start;
    while (head > 0usize) {
        let mut i: usize = (head - 1usize);
        head = ((*ig).prev_rule)[i];
        eval_rule(
            &(*ig),
            i,
            ((*ig).meta)[i],
            rel,
            leaf,
            kind,
            &mut (*best),
            &mut (*state),
            &mut (*anc_buf),
        );
    }
}

// pkg/walk/ignore/eval.blood:343
pub fn eval_rule_entry_in(
    mut flavor: std_path_PathFlavor,
    mut ig: &Ignore,
    mut idx: usize,
    mut m: RuleMeta,
    mut git_floor: usize,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    if (m.score <= (*best)) {
        return ();
    };
    if ((m.score & SCORE_SEQ_MASK) <= git_floor) && ((m.flags & FLAG_IS_GIT_TIER) != 0u8) {
        return ();
    };
    if ((m.flags & FLAG_DIR_ONLY) != 0u8) && !(matches!(kind, EntryKind::Dir)) {
        return ();
    };
    let mut mk: u8 = m.match_kind;
    let mut is_anc: bool = ((m.flags & FLAG_IS_ANCESTOR) != 0u8);
    let mut eff_anc: bool = ((m.flags & FLAG_EFF_ANCHORED) != 0u8);
    let mut leaf: usize = if (parent_rel.len() == 0usize) {
        0usize
    } else {
        (parent_rel.len() + 1usize)
    };
    if (mk <= MK_LEAF_GLOB) {
        if is_anc {
            if (eff_anc || !(match_leaf_rule(&(*ig), idx, m, name, 0usize, name.len()))) {
                return ();
            };
        } else {
            if !(match_leaf_rule(&(*ig), idx, m, name, 0usize, name.len())) {
                return ();
            };
            let mut sub: usize = if ((m.flags & FLAG_EMPTY_BASE) != 0u8) {
                0usize
            } else {
                base_sub_parent_in(
                    flavor,
                    &((((*ig).bases)[m.base]).as_slice()),
                    parent_rel,
                    (*ig).case_mode,
                )
            };
            if ((sub == NO_SUB) || (eff_anc && (leaf != sub))) {
                return ();
            };
        };
        (*best) = m.score;
        (*state) = ((m.flags & FLAG_NEGATED) == 0u8);
        return ();
    };
    if (parent_rel.len() == 0usize) {
        eval_rule_in(
            flavor,
            &(*ig),
            idx,
            m,
            name,
            0usize,
            kind,
            &mut (*best),
            &mut (*state),
            &mut ((*scratch).anc_buf),
        );
        return ();
    };
    if is_anc {
        let mut base: &[u8] = (((*ig).bases)[m.base]).as_slice();
        if ((m.flags & FLAG_HAS_FIRST_HINT) != 0u8)
            && ((base.len() == 0usize) || !(byte_eq((base)[0usize], m.hint, (*ig).case_mode)))
        {
            return ();
        };
    } else {
        let mut sub: usize = if ((m.flags & FLAG_EMPTY_BASE) != 0u8) {
            0usize
        } else {
            base_sub_parent_in(
                flavor,
                &((((*ig).bases)[m.base]).as_slice()),
                parent_rel,
                (*ig).case_mode,
            )
        };
        if (sub == NO_SUB) {
            return ();
        };
        if ((m.flags & FLAG_HAS_FIRST_HINT) != 0u8) {
            let mut fb: u8 = if (sub < parent_rel.len()) {
                (parent_rel)[sub]
            } else if (name.len() > 0usize) {
                (name)[0usize]
            } else {
                return ();
            };
            if !(byte_eq(fb, m.hint, (*ig).case_mode)) {
                return ();
            };
        };
        if (mk == MK_PATH_PREFIX) {
            let mut plen: usize = (m.p_len as usize);
            if (((sub + plen) == parent_rel.len())
                || (((sub + plen) < parent_rel.len())
                    && std_path_is_sep_in(flavor, (parent_rel)[(sub + plen)])))
                && path_bytes_eq_in(
                    flavor,
                    ((((*ig).rules)[idx]).pattern).as_bytes(),
                    0usize,
                    parent_rel,
                    sub,
                    plen,
                    (*ig).case_mode,
                )
            {
                (*best) = m.score;
                (*state) = ((m.flags & FLAG_NEGATED) == 0u8);
            };
            return ();
        };
        if (mk == MK_PATH_CONTAINS) {
            if (sub < parent_rel.len())
                && has_seg_seq_in(
                    flavor,
                    parent_rel,
                    sub,
                    parent_rel.len(),
                    ((((*ig).rules)[idx]).pattern).as_bytes(),
                    (m.p_off as usize),
                    (m.p_len as usize),
                    m.hint,
                    (*ig).case_mode,
                )
            {
                (*best) = m.score;
                (*state) = ((m.flags & FLAG_NEGATED) == 0u8);
            };
            return ();
        };
        if (mk == MK_PATH_LIT) {
            let mut plen: usize = (m.p_len as usize);
            if (sub < parent_rel.len()) {
                let mut pr_len: usize = (parent_rel.len() - sub);
                let mut pat: String = (((*ig).rules)[idx]).pattern.clone();
                if (plen == ((pr_len + 1usize) + name.len()))
                    && ((pat).as_bytes()[pr_len] == b'/')
                    && path_bytes_eq_in(
                        flavor,
                        (pat).as_bytes(),
                        0usize,
                        parent_rel,
                        sub,
                        pr_len,
                        (*ig).case_mode,
                    )
                    && path_bytes_eq_in(
                        flavor,
                        (pat).as_bytes(),
                        (pr_len + 1usize),
                        name,
                        0usize,
                        name.len(),
                        (*ig).case_mode,
                    )
                {
                    (*best) = m.score;
                    (*state) = ((m.flags & FLAG_NEGATED) == 0u8);
                };
            };
            return ();
        };
    };
    if !((*scratch).ready) {
        fill_joined_rel_in(flavor, &mut ((*scratch).buf), parent_rel, name);
        (*scratch).ready = true;
    };
    eval_rule_in(
        flavor,
        &(*ig),
        idx,
        m,
        &(((*scratch).buf).as_slice()),
        leaf,
        kind,
        &mut (*best),
        &mut (*state),
        &mut ((*scratch).anc_buf),
    );
}

// pkg/walk/ignore/eval.blood:420
pub fn Ignore_scan_chain_entry_in(
    mut ig: &Ignore,
    mut flavor: std_path_PathFlavor,
    mut start: usize,
    mut git_floor: usize,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    let mut head: usize = start;
    while (head > 0usize) {
        let mut i: usize = (head - 1usize);
        head = ((*ig).prev_rule)[i];
        eval_rule_entry_in(
            flavor,
            &(*ig),
            i,
            ((*ig).meta)[i],
            git_floor,
            parent_rel,
            name,
            kind,
            &mut (*best),
            &mut (*state),
            &mut (*scratch),
        );
    }
}

// pkg/walk/ignore/eval.blood:435
#[inline]
pub fn lookup_bucket_bytes(
    mut m: &HashMap<String, usize>,
    mut key: &[u8],
    mut case_mode: CaseMode,
) -> Option<usize> {
    if let CaseMode::Insensitive = (case_mode) {
        let mut has_upper: bool = 'done: {
            for i in 0usize..key.len() {
                let mut b: u8 = (key)[i];
                if (b >= b'A') && (b <= b'Z') {
                    break 'done true;
                };
            }
            { false }
        };
        if !(has_upper) {
            return (*m).lookup_bytes(key);
        };
        if (key.len() <= 32usize) {
            let mut tmp: [u8; 32] = [0u8; 32];
            for i in 0usize..key.len() {
                (tmp)[i] = std_text_ascii_lower((key)[i]);
            }
            return (*m).lookup_bytes((&(tmp)[0usize..key.len()]));
        };
        if (key.len() <= 256usize) {
            let mut tmp: [u8; 256] = [0u8; 256];
            for i in 0usize..key.len() {
                (tmp)[i] = std_text_ascii_lower((key)[i]);
            }
            return (*m).lookup_bytes((&(tmp)[0usize..key.len()]));
        };
        let mut low: Bytes = Vec::<u8>::with_capacity(key.len());
        lower_ascii_into(&mut (low), key);
        return (*m).lookup_bytes((low).as_slice());
    };
    (*m).lookup_bytes(key)
}

// pkg/walk/ignore/eval.blood:463
pub fn Ignore_verdict_bytes(mut ig: &Ignore, mut rel: &[u8], mut kind: EntryKind) -> Option<bool> {
    verdict_bytes_plain(&(*ig), rel, kind)
}

// pkg/walk/ignore/eval.blood:468
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ScanQuery {
    pub flavor: std_path_PathFlavor,
    pub git_floor: usize,
    pub nlo: usize,
    pub nhi: usize,
    pub plen: usize,
    pub kind: EntryKind,
    pub is_entry: bool,
    pub is_dir: bool,
    pub has_parent: bool,
    pub fb: u8,
    pub lb: u8,
    pub pf: u8,
}

// pkg/walk/ignore/eval.blood:474
pub fn byte_mask32(mut buf: &[u8], mut lo: usize, mut hi: usize) -> u32 {
    let mut m: u32 = 0u32;
    for k in lo..hi {
        m |= (1u32 << (((buf)[k] & 31u8) as u32));
    }
    m
}

// pkg/walk/ignore/eval.blood:481
pub fn eval_gen_idx(
    mut ig: &Ignore,
    mut meta_v: &[RuleMeta],
    mut q: ScanQuery,
    mut i: usize,
    mut nbuf: &[u8],
    mut pbuf: &[u8],
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    let mut m: RuleMeta = (meta_v)[i];
    if ((m.score <= (*best)) || (((m.flags & FLAG_DIR_ONLY) != 0u8) && !(q.is_dir))) {
        return ();
    };
    if (q.git_floor > 0usize)
        && ((m.score & SCORE_SEQ_MASK) <= q.git_floor)
        && ((m.flags & FLAG_IS_GIT_TIER) != 0u8)
    {
        return ();
    };
    if (m.match_kind == MK_LEAF_AFFIX)
        && (((q.nhi - q.nlo) < ((m.p_len as usize) + (m.s_len as usize)))
            || (q.lb != ((m.key_off & 0xffu16) as u8)))
    {
        return ();
    };
    if q.is_entry {
        eval_rule_entry_in(
            q.flavor,
            &(*ig),
            i,
            m,
            q.git_floor,
            pbuf,
            nbuf,
            q.kind,
            &mut (*best),
            &mut (*state),
            &mut (*scratch),
        );
    } else {
        eval_rule_in(
            q.flavor,
            &(*ig),
            i,
            m,
            nbuf,
            q.nlo,
            q.kind,
            &mut (*best),
            &mut (*state),
            &mut ((*scratch).anc_buf),
        );
    };
}

// pkg/walk/ignore/eval.blood:491
pub fn scan_hints(
    mut ig: &Ignore,
    mut meta_v: &[RuleMeta],
    mut q: ScanQuery,
    mut b: &HintBucket,
    mut needle: u8,
    mut nbuf: &[u8],
    mut pbuf: &[u8],
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    let mut hv: &[u8] = ((*b).hints).as_slice();
    let mut iv: &[u32] = ((*b).idxs).as_slice();
    let mut n: usize = hv.len();
    let mut k: usize = 0usize;
    let mut vn: Lane<16> = Lane::<16>::splat(needle);
    while ((k + 16usize) <= n) {
        let mut mm: u32 = ((Lane::<16>::load(hv, k)).eqv(vn)).bitmask();
        while (mm != 0u32) {
            eval_gen_idx(
                &(*ig),
                &(meta_v),
                q,
                ((iv)[(k + ((mm).trailing_zeros() as usize))] as usize),
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
            mm &= (mm - 1u32);
        }
        k += 16usize;
    }
    while (k < n) {
        if ((hv)[k] == needle) {
            eval_gen_idx(
                &(*ig),
                &(meta_v),
                q,
                ((iv)[k] as usize),
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
        };
        k += 1usize;
    }
}

// pkg/walk/ignore/eval.blood:503
pub fn scan_masks(
    mut ig: &Ignore,
    mut meta_v: &[RuleMeta],
    mut q: ScanQuery,
    mut b: &MaskBucket,
    mut have: u32,
    mut nbuf: &[u8],
    mut pbuf: &[u8],
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    let mut mv: &[u32] = ((*b).masks).as_slice();
    let mut iv: &[u32] = ((*b).idxs).as_slice();
    let mut n: usize = mv.len();
    let mut k: usize = 0usize;
    let mut vh: U32x4 = U32x4::splat(have);
    while ((k + 4usize) <= n) {
        let mut vm: U32x4 = std_simd_u32x4_load_slice(mv, k);
        let mut mm: u32 = ((vh & vm).eqv(vm)).bitmask();
        while (mm != 0u32) {
            eval_gen_idx(
                &(*ig),
                &(meta_v),
                q,
                ((iv)[(k + ((mm).trailing_zeros() as usize))] as usize),
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
            mm &= (mm - 1u32);
        }
        k += 4usize;
    }
    while (k < n) {
        if ((have & (mv)[k]) == (mv)[k]) {
            eval_gen_idx(
                &(*ig),
                &(meta_v),
                q,
                ((iv)[k] as usize),
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
        };
        k += 1usize;
    }
}

// pkg/walk/ignore/eval.blood:518
pub fn scan_general(
    mut ig: &Ignore,
    mut q: ScanQuery,
    mut nbuf: &[u8],
    mut pbuf: &[u8],
    mut best: &mut usize,
    mut state: &mut bool,
    mut scratch: &mut EntryScratch,
) -> () {
    let mut meta_v: &[RuleMeta] = ((*ig).meta).as_slice();
    let mut rv: &[u32] = ((*ig).gen_rest).as_slice();
    let mut g: usize = rv.len();
    while (g > 0usize) {
        g -= 1usize;
        let mut i: usize = ((rv)[g] as usize);
        let mut m: RuleMeta = (meta_v)[i];
        if q.has_parent
            && ((m.flags & (FLAG_HAS_FIRST_HINT | FLAG_EMPTY_BASE))
                == (FLAG_HAS_FIRST_HINT | FLAG_EMPTY_BASE))
            && ((if (q.plen > 0usize) { q.pf } else { q.fb }) != m.hint)
        {
            continue;
        };
        eval_gen_idx(
            &(*ig),
            &(meta_v),
            q,
            i,
            nbuf,
            pbuf,
            &mut (*best),
            &mut (*state),
            &mut (*scratch),
        );
    }
    if ((((*ig).gen_pf.idxs).len() > 0usize) || (((*ig).gen_pc.idxs).len() > 0usize)) {
        if q.has_parent {
            if (q.plen > 0usize) {
                if (((*ig).gen_pf.idxs).len() > 0usize) {
                    scan_hints(
                        &(*ig),
                        &(meta_v),
                        q,
                        &((*ig).gen_pf),
                        q.pf,
                        nbuf,
                        pbuf,
                        &mut (*best),
                        &mut (*state),
                        &mut (*scratch),
                    );
                };
                if (((*ig).gen_pc.idxs).len() > 0usize) {
                    scan_masks(
                        &(*ig),
                        &(meta_v),
                        q,
                        &((*ig).gen_pc),
                        byte_mask32(pbuf, 0usize, q.plen),
                        nbuf,
                        pbuf,
                        &mut (*best),
                        &mut (*state),
                        &mut (*scratch),
                    );
                };
            };
        } else if ((!(matches!(q.flavor, std_path_PathFlavor::Posix))
            || (!(q.is_entry) && (q.nlo == 1usize)))
            || (q.is_entry && has_byte_range(nbuf, q.nlo, q.nhi, 47u8)))
        {
            for r in ((*ig).gen_pf.idxs).iter().cloned() {
                eval_gen_idx(
                    &(*ig),
                    &(meta_v),
                    q,
                    (r as usize),
                    nbuf,
                    pbuf,
                    &mut (*best),
                    &mut (*state),
                    &mut (*scratch),
                );
            }
            for r in ((*ig).gen_pc.idxs).iter().cloned() {
                eval_gen_idx(
                    &(*ig),
                    &(meta_v),
                    q,
                    (r as usize),
                    nbuf,
                    pbuf,
                    &mut (*best),
                    &mut (*state),
                    &mut (*scratch),
                );
            }
        };
    };
    if (q.nhi > q.nlo) {
        if (((*ig).gen_nc.idxs).len() > 0usize) {
            scan_masks(
                &(*ig),
                &(meta_v),
                q,
                &((*ig).gen_nc),
                byte_mask32(nbuf, q.nlo, q.nhi),
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
        };
        if (((*ig).gen_lb.idxs).len() > 0usize) {
            scan_hints(
                &(*ig),
                &(meta_v),
                q,
                &((*ig).gen_lb),
                q.lb,
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
        };
        if (((*ig).gen_fb.idxs).len() > 0usize) {
            scan_hints(
                &(*ig),
                &(meta_v),
                q,
                &((*ig).gen_fb),
                q.fb,
                nbuf,
                pbuf,
                &mut (*best),
                &mut (*state),
                &mut (*scratch),
            );
        };
    };
}

// pkg/walk/ignore/eval.blood:547
pub fn verdict_bytes_plain(mut ig: &Ignore, mut rel: &[u8], mut kind: EntryKind) -> Option<bool> {
    if !(Ignore_has_any_rules(&(*ig))) {
        return None;
    };
    let mut best: usize = 0usize;
    let mut state: bool = false;
    let mut n: usize = rel.len();
    let mut leaf: usize = n;
    let mut dot: usize = n;
    while (leaf > 0usize) {
        let mut b: u8 = (rel)[(leaf - 1usize)];
        if (b == 47u8) {
            break;
        };
        if (b == 46u8) && (dot == n) {
            dot = (leaf - 1usize);
        };
        leaf = (leaf - 1usize);
    }
    let mut is_dir: bool = matches!(kind, EntryKind::Dir);
    let mut fold: bool = matches!((*ig).case_mode, CaseMode::Insensitive);
    let mut llen: usize = (n - leaf);
    let mut fb: u8 = if (llen > 0usize) {
        let mut b: u8 = (rel)[leaf];
        if fold { std_text_ascii_lower(b) } else { b }
    } else {
        0u8
    };
    let mut lb: u8 = if (llen > 0usize) {
        let mut b: u8 = (rel)[(n - 1usize)];
        if fold { std_text_ascii_lower(b) } else { b }
    } else {
        0u8
    };
    let mut sc: EntryScratch = EntryScratch_new();
    if (is_dir || ((*ig).exact_files > 0usize)) && ((*ig).exact_b0 != 0usize) && (llen > 0usize) {
        let (b0, b1) = bloom_bits_pair(fb, lb, llen);
        if (((*ig).exact_b0 & b0) != 0usize) && (((*ig).exact_b1 & b1) != 0usize) {
            if let Some(head) =
                (lookup_bucket_bytes(&((*ig).exact), &(&(rel)[leaf..n]), (*ig).case_mode))
            {
                Ignore_scan_chain(
                    &(*ig),
                    head,
                    rel,
                    leaf,
                    kind,
                    &mut (best),
                    &mut (state),
                    &mut (sc.anc_buf),
                );
            };
        };
    };
    if (best < (*ig).max_ext_score)
        && (is_dir || ((*ig).ext_files > 0usize))
        && ((dot + 1usize) < n)
    {
        let mut elo: usize = (dot + 1usize);
        let mut eb: u8 = (rel)[elo];
        let mut ef: u8 = if fold { std_text_ascii_lower(eb) } else { eb };
        let (b0, b1) = bloom_bits_pair(ef, lb, (n - elo));
        if (((*ig).ext_b0 & b0) != 0usize) && (((*ig).ext_b1 & b1) != 0usize) {
            if let Some(head) =
                (lookup_bucket_bytes(&((*ig).ext), &(&(rel)[elo..n]), (*ig).case_mode))
            {
                Ignore_scan_chain(
                    &(*ig),
                    head,
                    rel,
                    leaf,
                    kind,
                    &mut (best),
                    &mut (state),
                    &mut (sc.anc_buf),
                );
            };
        };
    };
    if (best < (*ig).max_gen_score) && (is_dir || ((*ig).general_files > 0usize)) {
        let mut flavor: std_path_PathFlavor = std_path_host_flavor();
        let mut plen: usize = if (leaf > 0usize) {
            (leaf - 1usize)
        } else {
            0usize
        };
        let mut pf: u8 = if (plen > 0usize) {
            let mut b: u8 = (rel)[0usize];
            if fold { std_text_ascii_lower(b) } else { b }
        } else {
            0u8
        };
        let mut q: ScanQuery = ScanQuery {
            flavor: flavor,
            git_floor: (*ig).git_floor,
            nlo: leaf,
            nhi: n,
            plen: plen,
            kind: kind,
            is_entry: false,
            is_dir: is_dir,
            has_parent: ((matches!(flavor, std_path_PathFlavor::Posix)) && (leaf != 1usize)),
            fb: fb,
            lb: lb,
            pf: pf,
        };
        scan_general(&(*ig), q, rel, rel, &mut (best), &mut (state), &mut (sc));
    };
    if (((*ig).raw_rules).len() > 0usize) {
        eval_raw_rules_full(
            &(*ig),
            rel,
            leaf,
            kind,
            &mut (best),
            &mut (state),
            &mut (sc.anc_buf),
        );
    };
    if (best > 0usize) { Some(state) } else { None }
}

// pkg/walk/ignore/eval.blood:597
pub fn Ignore_verdict(mut ig: &Ignore, mut rel: &str, mut kind: EntryKind) -> Option<bool> {
    Ignore_verdict_bytes(&(*ig), (rel).as_bytes(), kind)
}

// pkg/walk/ignore/eval.blood:605
pub fn ignore_verdict_ranked_entry_in(
    mut flavor: std_path_PathFlavor,
    mut ig: &Ignore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut skip_git: bool,
    mut scratch: &mut EntryScratch,
) -> Option<(u8, bool)> {
    ignore_verdict_ranked_entry_plain(
        flavor,
        &(*ig),
        parent_rel,
        name,
        kind,
        skip_git,
        &mut (*scratch),
    )
}

// pkg/walk/ignore/eval.blood:615
pub fn ignore_verdict_ranked_entry_plain(
    mut flavor: std_path_PathFlavor,
    mut ig: &Ignore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut skip_git: bool,
    mut scratch: &mut EntryScratch,
) -> Option<(u8, bool)> {
    if !(Ignore_has_any_rules(&(*ig))) {
        return None;
    };
    let mut git_floor: usize = if skip_git {
        usize::MAX
    } else {
        (*ig).git_floor
    };
    let mut best: usize = 0usize;
    let mut state: bool = false;
    let mut is_dir: bool = matches!(kind, EntryKind::Dir);
    let mut fold: bool = matches!((*ig).case_mode, CaseMode::Insensitive);
    let mut nlen: usize = name.len();
    let mut fb: u8 = if (nlen > 0usize) {
        let mut b: u8 = (name)[0usize];
        if fold { std_text_ascii_lower(b) } else { b }
    } else {
        0u8
    };
    let mut lb: u8 = if (nlen > 0usize) {
        let mut b: u8 = (name)[(nlen - 1usize)];
        if fold { std_text_ascii_lower(b) } else { b }
    } else {
        0u8
    };
    if (is_dir || ((*ig).exact_files > 0usize)) && ((*ig).exact_b0 != 0usize) && (nlen > 0usize) {
        let (b0, b1) = bloom_bits_pair(fb, lb, nlen);
        if (((*ig).exact_b0 & b0) != 0usize) && (((*ig).exact_b1 & b1) != 0usize) {
            if let Some(head) = (lookup_bucket_bytes(&((*ig).exact), name, (*ig).case_mode)) {
                Ignore_scan_chain_entry_in(
                    &(*ig),
                    flavor,
                    head,
                    git_floor,
                    parent_rel,
                    name,
                    kind,
                    &mut (best),
                    &mut (state),
                    &mut (*scratch),
                );
            };
        };
    };
    if (best < (*ig).max_ext_score) && (is_dir || ((*ig).ext_files > 0usize)) && (nlen > 1usize) {
        let mut dot: usize = nlen;
        while (dot > 0usize) {
            dot = (dot - 1usize);
            if ((name)[dot] == 46u8) {
                let mut elo: usize = (dot + 1usize);
                if (elo < nlen) {
                    let mut eb: u8 = (name)[elo];
                    let mut ef: u8 = if fold { std_text_ascii_lower(eb) } else { eb };
                    let (b0, b1) = bloom_bits_pair(ef, lb, (nlen - elo));
                    if (((*ig).ext_b0 & b0) != 0usize) && (((*ig).ext_b1 & b1) != 0usize) {
                        if let Some(head) = (lookup_bucket_bytes(
                            &((*ig).ext),
                            &(&(name)[elo..nlen]),
                            (*ig).case_mode,
                        )) {
                            Ignore_scan_chain_entry_in(
                                &(*ig),
                                flavor,
                                head,
                                git_floor,
                                parent_rel,
                                name,
                                kind,
                                &mut (best),
                                &mut (state),
                                &mut (*scratch),
                            );
                        };
                    };
                };
                break;
            };
        }
    };
    if (best < (*ig).max_gen_score) && (is_dir || ((*ig).general_files > 0usize)) {
        let mut has_parent: bool = (parent_rel.len() > 0usize);
        let mut pf: u8 = if has_parent {
            let mut b: u8 = (parent_rel)[0usize];
            if fold { std_text_ascii_lower(b) } else { b }
        } else {
            0u8
        };
        let mut q: ScanQuery = ScanQuery {
            flavor: flavor,
            git_floor: git_floor,
            nlo: 0usize,
            nhi: nlen,
            plen: parent_rel.len(),
            kind: kind,
            is_entry: true,
            is_dir: is_dir,
            has_parent: has_parent,
            fb: fb,
            lb: lb,
            pf: pf,
        };
        scan_general(
            &(*ig),
            q,
            name,
            parent_rel,
            &mut (best),
            &mut (state),
            &mut (*scratch),
        );
    };
    if (((*ig).raw_rules).len() > 0usize) {
        eval_raw_rules_entry_in(
            flavor,
            &(*ig),
            git_floor,
            parent_rel,
            name,
            kind,
            &mut (best),
            &mut (state),
            &mut (*scratch),
        );
    };
    if (best > 0usize) {
        Some((((best >> 56usize) as u8), state))
    } else {
        None
    }
}

// pkg/walk/ignore/eval.blood:666
#[inline]
pub fn ignore_verdict_ranked_entry(
    mut ig: &Ignore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut skip_git: bool,
    mut scratch: &mut EntryScratch,
) -> Option<(u8, bool)> {
    ignore_verdict_ranked_entry_in(
        std_path_host_flavor(),
        &(*ig),
        parent_rel,
        name,
        kind,
        skip_git,
        &mut (*scratch),
    )
}

// pkg/walk/ignore/eval.blood:674
#[inline]
pub fn ignore_verdict_entry_in(
    mut flavor: std_path_PathFlavor,
    mut ig: &Ignore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> Option<bool> {
    match ignore_verdict_ranked_entry_in(
        flavor,
        &(*ig),
        parent_rel,
        name,
        kind,
        false,
        &mut (*scratch),
    ) {
        Some(value) => Some(value.1),
        None => None,
    }
}

// pkg/walk/ignore/eval.blood:686
#[inline]
pub fn ignore_verdict_entry(
    mut ig: &Ignore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> Option<bool> {
    ignore_verdict_entry_in(
        std_path_host_flavor(),
        &(*ig),
        parent_rel,
        name,
        kind,
        &mut (*scratch),
    )
}

// pkg/walk/ignore/eval.blood:693
pub fn Ignore_ignored_bytes(mut ig: &Ignore, mut rel: &[u8], mut kind: EntryKind) -> bool {
    match Ignore_verdict_bytes(&(*ig), rel, kind) {
        Some(value) => value,
        None => false,
    }
}

// pkg/walk/ignore/eval.blood:702
pub fn Ignore_ignored(mut ig: &Ignore, mut rel: &str, mut kind: EntryKind) -> bool {
    Ignore_ignored_bytes(&(*ig), (rel).as_bytes(), kind)
}
