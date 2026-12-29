// Ported from pkg/walk/ignore/parse.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/ignore/parse.blood:4
pub fn Ignore_push_base_bytes(mut ig: &mut Ignore, mut base: &[u8], mut is_anc: bool) -> usize {
    let mut id: usize = ((*ig).bases).len();
    ((*ig).snaps).push(FilterSnap {
        at_rule: ((*ig).rules).len(),
        exact_b0: (*ig).exact_b0,
        exact_b1: (*ig).exact_b1,
        ext_b0: (*ig).ext_b0,
        ext_b1: (*ig).ext_b1,
        max_ext_score: (*ig).max_ext_score,
        max_gen_score: (*ig).max_gen_score,
        max_tier: (*ig).max_tier,
    });
    let mut b: Bytes = Vec::<u8>::with_capacity(base.len());
    (b).extend_from_slice(base);
    ((*ig).bases).push(b.clone());
    ((*ig).is_ancestor).push(is_anc);
    id
}

// pkg/walk/ignore/parse.blood:20
pub fn Ignore_add(mut ig: &mut Ignore, mut base: &str, mut text: &str) -> () {
    Ignore_add_tiered(&mut (*ig), base, BaseKind::UnderRoot, text, Tier::Gitignore);
}

// pkg/walk/ignore/parse.blood:26
#[inline]
pub fn bom_len(mut data: &[u8]) -> usize {
    if (data.len() >= 3usize)
        && ((data)[0usize] == 0xEFu8)
        && ((data)[1usize] == 0xBBu8)
        && ((data)[2usize] == 0xBFu8)
    {
        3usize
    } else {
        0usize
    }
}

// pkg/walk/ignore/parse.blood:35
pub const MAX_BRACE_FILE_VARIANTS: usize = 65_536;

// pkg/walk/ignore/parse.blood:42
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct BraceBudget {
    pub variants: usize,
    pub bytes: usize,
}

// pkg/walk/ignore/parse.blood:44
pub fn BraceBudget_file() -> BraceBudget {
    BraceBudget {
        variants: MAX_BRACE_FILE_VARIANTS,
        bytes: MAX_IGNORE_FILE_BYTES,
    }
}

// pkg/walk/ignore/parse.blood:50
pub fn BraceBudget_take(
    mut budget: &mut BraceBudget,
    mut variants: usize,
    mut bytes: usize,
) -> bool {
    if ((variants > (*budget).variants) || (bytes > (*budget).bytes)) {
        return false;
    };
    (*budget).variants = ((*budget).variants - variants);
    (*budget).bytes = ((*budget).bytes - bytes);
    true
}

// pkg/walk/ignore/parse.blood:63
pub fn Ignore_add_tiered_bytes(
    mut ig: &mut Ignore,
    mut base: &[u8],
    mut kind: BaseKind,
    mut text: &str,
    mut tier: Tier,
) -> () {
    let mut is_anc: bool = matches!(kind, BaseKind::Ancestor);
    let mut id: usize = Ignore_push_base_bytes(&mut (*ig), base, is_anc);
    let mut rank: u8 = tier_rank(tier);
    let mut budget: BraceBudget = BraceBudget_file();
    let mut lo: usize = bom_len((text).as_bytes());
    let mut n: usize = (*text).len();
    let mut bytes: &[u8] = (text).as_bytes();
    while (lo < n) {
        let mut hi: usize = std_bytes_find_byte(&(bytes), lo, n, b'\n');
        if (hi > lo) {
            Ignore_add_line_range(&mut (*ig), id, is_anc, text, lo, hi, rank, &mut (budget));
        };
        lo = (hi + 1usize);
    }
}

// pkg/walk/ignore/parse.blood:78
pub fn Ignore_add_tiered(
    mut ig: &mut Ignore,
    mut base: &str,
    mut kind: BaseKind,
    mut text: &str,
    mut tier: Tier,
) -> () {
    Ignore_add_tiered_bytes(&mut (*ig), (base).as_bytes(), kind, text, tier);
}

// pkg/walk/ignore/parse.blood:83
pub fn decode_utf8_line(mut line: &[u8]) -> Option<String> {
    match (|| -> Result<_, Malformed> { Ok({ Some((std_bytes_to_str(line))?) }) })() {
        Ok(value) => value,
        Err(Malformed { .. }) => None,
    }
}

// pkg/walk/ignore/parse.blood:90
pub fn trim_ignore_end_bytes(mut src: &[u8], mut start: usize, mut raw_end: usize) -> usize {
    let mut end: usize = raw_end;
    if (end > start) && ((src)[(end - 1usize)] == 13u8) {
        end = (end - 1usize);
    };
    while (end > start) && ((src)[(end - 1usize)] == 32u8) {
        if trailing_bs_odd(src, start, (end - 1usize)) {
            break;
        };
        end = (end - 1usize);
    }
    end
}

// pkg/walk/ignore/parse.blood:101
pub fn Ignore_add_raw_line_range(
    mut ig: &mut Ignore,
    mut base_id: usize,
    mut is_anc: bool,
    mut src: &[u8],
    mut start: usize,
    mut raw_end: usize,
    mut rank: u8,
) -> () {
    let mut end: usize = trim_ignore_end_bytes(src, start, raw_end);
    if ((end <= start) || ((src)[start] == 35u8)) {
        return ();
    };
    let mut lo: usize = start;
    let mut hi: usize = end;
    let mut negated: bool = ((src)[lo] == 33u8);
    if negated {
        lo = (lo + 1usize);
    };
    let mut dir_only: bool = false;
    if (hi > lo) && ((src)[(hi - 1usize)] == 47u8) {
        dir_only = true;
        hi = (hi - 1usize);
    };
    let mut lead: bool = ((hi > lo) && ((src)[lo] == 47u8));
    if lead {
        lo = (lo + 1usize);
    };
    if ((hi <= lo) || trailing_bs_odd(src, lo, hi)) {
        return ();
    };
    let mut anchored: bool = (lead || has_byte_range(src, lo, hi, 47u8));
    let mut seq: usize = ((((*ig).rules).len() + ((*ig).raw_rules).len()) + 1usize);
    let mut score: usize = (((rank as usize) << 56usize) | seq);
    let mut pat: Bytes = Vec::<u8>::with_capacity((hi - lo));
    (pat).extend_from_slice(&(&(src)[lo..hi]));
    if (rank > (*ig).max_tier) {
        (*ig).max_tier = rank;
    };
    ((*ig).raw_rules).push(RawRule {
        base: base_id,
        pattern: pat.clone(),
        negated: negated,
        dir_only: dir_only,
        anchored: anchored,
        score: score,
        is_anc: is_anc,
        is_git: ((rank == 1u8) || (rank == 2u8)),
    });
}

// pkg/walk/ignore/parse.blood:133
pub fn Ignore_add_bytes_tiered_raw(
    mut ig: &mut Ignore,
    mut base: &[u8],
    mut kind: BaseKind,
    mut data: &[u8],
    mut tier: Tier,
) -> () {
    let mut whole_ok: bool = match (|| -> Result<_, Malformed> {
        Ok({
            Ignore_add_tiered_bytes(&mut (*ig), base, kind, &((std_bytes_to_str(data))?), tier);
            true
        })
    })() {
        Ok(value) => value,
        Err(Malformed { .. }) => false,
    };
    if whole_ok {
        return ();
    };
    let mut is_anc: bool = matches!(kind, BaseKind::Ancestor);
    let mut id: usize = Ignore_push_base_bytes(&mut (*ig), base, is_anc);
    let mut rank: u8 = tier_rank(tier);
    let mut budget: BraceBudget = BraceBudget_file();
    let mut lo: usize = bom_len(data);
    while (lo < data.len()) {
        let mut hi: usize = std_bytes_find_byte(&(data), lo, data.len(), 10u8);
        if (hi > lo) {
            if let Some(line) = (decode_utf8_line(&(&(data)[lo..hi]))) {
                Ignore_add_line_range(
                    &mut (*ig),
                    id,
                    is_anc,
                    &(line),
                    0usize,
                    line.len(),
                    rank,
                    &mut (budget),
                );
            } else {
                Ignore_add_raw_line_range(&mut (*ig), id, is_anc, data, lo, hi, rank);
            };
        };
        if (hi >= data.len()) {
            break;
        };
        lo = (hi + 1usize);
    }
}

// pkg/walk/ignore/parse.blood:158
pub fn Ignore_add_bytes_tiered(
    mut ig: &mut Ignore,
    mut base: &str,
    mut kind: BaseKind,
    mut data: &[u8],
    mut tier: Tier,
) -> () {
    Ignore_add_bytes_tiered_raw(&mut (*ig), (base).as_bytes(), kind, data, tier);
}

// pkg/walk/ignore/parse.blood:167
pub fn Ignore_push_brace_variant(
    mut ig: &mut Ignore,
    mut base_id: usize,
    mut is_anc: bool,
    mut raw: String,
    mut negated: bool,
    mut outer_dir_only: bool,
    mut outer_lead: bool,
    mut rank: u8,
) -> () {
    let mut lo: usize = 0usize;
    let mut hi: usize = raw.len();
    let mut dir_only: bool = outer_dir_only;
    if !(outer_dir_only) && (hi > lo) && ((raw).as_bytes()[(hi - 1usize)] == b'/') {
        dir_only = true;
        hi = (hi - 1usize);
    };
    let mut lead: bool = outer_lead;
    if !(outer_lead) && (hi > lo) && ((raw).as_bytes()[lo] == b'/') {
        lead = true;
        lo = (lo + 1usize);
    };
    if ((hi <= lo) || trailing_bs_odd((raw).as_bytes(), lo, hi)) {
        return ();
    };
    let mut anchored: bool = (lead || has_byte_range((raw).as_bytes(), lo, hi, 47u8));
    let mut pat: String = if (lo == 0usize) && (hi == raw.len()) {
        raw.to_owned()
    } else {
        (&(raw)[lo..hi]).to_owned()
    };
    Ignore_push_rule(
        &mut (*ig),
        base_id,
        is_anc,
        pat.to_owned(),
        negated,
        dir_only,
        anchored,
        rank,
    );
}

// pkg/walk/ignore/parse.blood:199
pub fn Ignore_try_push_flat_brace(
    mut ig: &mut Ignore,
    mut base_id: usize,
    mut is_anc: bool,
    mut src: &str,
    mut lo: usize,
    mut hi: usize,
    mut negated: bool,
    mut dir_only: bool,
    mut outer_lead: bool,
    mut rank: u8,
    mut budget: &mut BraceBudget,
) -> bool {
    let mut open: usize = hi;
    let mut close: usize = hi;
    let mut alts: usize = 0usize;
    let mut seg_lo: usize = 0usize;
    let mut i: usize = lo;
    while (i < hi) {
        let mut b: u8 = (src).as_bytes()[i];
        if ((b == b'\\') || (b == b'[')) {
            return false;
        };
        if (b == b'{') {
            if (open < hi) {
                return false;
            };
            open = i;
            seg_lo = (i + 1usize);
        } else if (b == b'}') {
            if ((open == hi) || (close < hi)) {
                return false;
            };
            if (i > seg_lo) {
                alts = (alts + 1usize);
            };
            close = i;
        } else if (b == 44u8) && (open < hi) && (close == hi) {
            if (i > seg_lo) {
                alts = (alts + 1usize);
            };
            seg_lo = (i + 1usize);
        };
        i = (i + 1usize);
    }
    if (((close >= hi) || (alts == 0usize)) || (alts > MAX_BRACE_VARIANTS)) {
        return false;
    };
    let mut pre_len: usize = (open - lo);
    let mut suf_lo: usize = (close + 1usize);
    let mut suf_len: usize = (hi - suf_lo);
    let mut grow: usize = ((alts * (pre_len + suf_len)) + ((close - open) - 1usize));
    if ((grow > MAX_BRACE_BYTES) || !(BraceBudget_take(&mut (*budget), alts, grow))) {
        return false;
    };
    let mut alo: usize = (open + 1usize);
    let mut k: usize = alo;
    while (k <= close) {
        if ((k == close) || ((src).as_bytes()[k] == 44u8)) {
            let mut alen: usize = (k - alo);
            if (alen > 0usize) {
                let mut built: String = if (pre_len == 0usize) && (suf_len == 0usize) {
                    (&(src)[alo..k]).to_owned()
                } else if (suf_len == 0usize) {
                    format!("{}{}", (src)[lo..open].to_owned(), (src)[alo..k].to_owned())
                } else if (pre_len == 0usize) {
                    format!(
                        "{}{}",
                        (src)[alo..k].to_owned(),
                        (src)[suf_lo..hi].to_owned()
                    )
                } else {
                    let mut blen: usize = ((pre_len + alen) + suf_len);
                    let mut tmp: String = if (blen <= 23usize) {
                        "".to_owned()
                    } else {
                        String::with_capacity(blen)
                    };
                    (tmp).push_str(&(&(src)[lo..open]));
                    (tmp).push_str(&(&(src)[alo..k]));
                    (tmp).push_str(&(&(src)[suf_lo..hi]));
                    tmp.to_owned()
                };
                Ignore_push_brace_variant(
                    &mut (*ig),
                    base_id,
                    is_anc,
                    built.to_owned(),
                    negated,
                    dir_only,
                    outer_lead,
                    rank,
                );
            };
            alo = (k + 1usize);
        };
        k = (k + 1usize);
    }
    true
}

// pkg/walk/ignore/parse.blood:271
pub fn Ignore_add_line_range(
    mut ig: &mut Ignore,
    mut base_id: usize,
    mut is_anc: bool,
    mut src: &str,
    mut start: usize,
    mut raw_end: usize,
    mut rank: u8,
    mut budget: &mut BraceBudget,
) -> () {
    let mut end: usize = trim_ignore_end_bytes((src).as_bytes(), start, raw_end);
    if ((end <= start) || ((src).as_bytes()[start] == 35u8)) {
        return ();
    };
    let mut lo: usize = start;
    let mut hi: usize = end;
    let mut negated: bool = ((src).as_bytes()[lo] == b'!');
    if negated {
        lo = (lo + 1usize);
    };
    let mut dir_only: bool = false;
    if (hi > lo) && ((src).as_bytes()[(hi - 1usize)] == b'/') {
        dir_only = true;
        hi = (hi - 1usize);
    };
    let mut lead: bool = ((hi > lo) && ((src).as_bytes()[lo] == b'/'));
    if lead {
        lo = (lo + 1usize);
    };
    if ((hi <= lo) || trailing_bs_odd((src).as_bytes(), lo, hi)) {
        return ();
    };
    let mut has_slash: bool = false;
    let mut has_brace: bool = false;
    let mut si: usize = lo;
    while (si < hi) {
        let mut sb: u8 = (src).as_bytes()[si];
        if (sb == 47u8) {
            has_slash = true;
        } else if (sb == 123u8) {
            has_brace = true;
        };
        si = (si + 1usize);
    }
    let mut anchored: bool = (lead || has_slash);
    if !(has_brace) {
        Ignore_push_rule(
            &mut (*ig),
            base_id,
            is_anc,
            (&(src)[lo..hi]).to_owned(),
            negated,
            dir_only,
            anchored,
            rank,
        );
    } else if !(Ignore_try_push_flat_brace(
        &mut (*ig),
        base_id,
        is_anc,
        src,
        lo,
        hi,
        negated,
        dir_only,
        lead,
        rank,
        &mut (*budget),
    )) {
        let mut variants: Vec<String> = expand_braces(&((&(src)[lo..hi]).to_owned()));
        let mut bytes: usize = 0usize;
        for v in (variants).iter().cloned() {
            bytes = (bytes + v.len());
        }
        if ((variants).len() > 1usize)
            && !(BraceBudget_take(&mut (*budget), (variants).len(), bytes))
        {
            Ignore_push_brace_variant(
                &mut (*ig),
                base_id,
                is_anc,
                (&(src)[lo..hi]).to_owned(),
                negated,
                dir_only,
                lead,
                rank,
            );
            return ();
        };
        for i in 0..(variants).len() {
            if (((variants)[i]).len() > 0usize) {
                Ignore_push_brace_variant(
                    &mut (*ig),
                    base_id,
                    is_anc,
                    ((variants)[i]).to_owned(),
                    negated,
                    dir_only,
                    lead,
                    rank,
                );
            };
        }
    };
}

// pkg/walk/ignore/parse.blood:316
pub fn Ignore_push_rule(
    mut ig: &mut Ignore,
    mut base: usize,
    mut is_anc: bool,
    mut pattern_in: String,
    mut negated: bool,
    mut dir_only: bool,
    mut anchored: bool,
    mut tier: u8,
) -> () {
    let mut pattern: String = pattern_in.to_owned();
    let mut idx: usize = ((*ig).rules).len();
    let mut plan: RulePlan = classify_rule(&(pattern), anchored);
    let mut is_file_rule: bool = !(dir_only);
    let mut seq: usize = ((idx + ((*ig).raw_rules).len()) + 1usize);
    let mut score: usize = (((tier as usize) << 56usize) | seq);
    if (tier > (*ig).max_tier) {
        (*ig).max_tier = tier;
    };
    let mut flags: u8 = 0u8;
    if negated {
        flags = (flags | FLAG_NEGATED);
    };
    if dir_only {
        flags = (flags | FLAG_DIR_ONLY);
    };
    if plan.eff_anchored {
        flags = (flags | FLAG_EFF_ANCHORED);
    };
    if is_anc {
        flags = (flags | FLAG_IS_ANCESTOR);
    };
    if ((tier == 1u8) || (tier == 2u8)) {
        flags = (flags | FLAG_IS_GIT_TIER);
    };
    if plan.has_first_hint {
        flags = (flags | FLAG_HAS_FIRST_HINT);
    };
    let mut empty_base: bool = (!(is_anc) && ((((*ig).bases)[base]).len() == 0usize));
    if empty_base {
        flags = (flags | FLAG_EMPTY_BASE);
    };
    let mut hint: u8 = if let CaseMode::Insensitive = ((*ig).case_mode) {
        std_text_ascii_lower(plan.hint)
    } else {
        plan.hint
    };
    let mut m_klo: u16 = if (matches!((*ig).case_mode, CaseMode::Insensitive))
        && (matches!(plan.bucket, Bucket::General))
        && (plan.match_kind == MK_LEAF_AFFIX)
    {
        (std_text_ascii_lower(((plan.key_off & 0xffu16) as u8)) as u16)
    } else {
        plan.key_off
    };
    let mut prev: usize = match plan.bucket {
        Bucket::Exact => {
            let mut klo: usize = (plan.key_off as usize);
            let mut khi: usize = (klo + (plan.key_len as usize));
            if is_file_rule {
                (*ig).exact_files = ((*ig).exact_files + 1usize);
            };
            let (b0, b1) = bloom_bits((pattern).as_bytes(), klo, khi, (*ig).case_mode);
            (*ig).exact_b0 = ((*ig).exact_b0 | b0);
            (*ig).exact_b1 = ((*ig).exact_b1 | b1);
            bucket_push_fold(
                &mut ((*ig).exact),
                &(pattern),
                klo,
                khi,
                (*ig).case_mode,
                (idx + 1usize),
            )
        }
        Bucket::Ext => {
            let mut klo: usize = (plan.key_off as usize);
            let mut khi: usize = (klo + (plan.key_len as usize));
            if is_file_rule {
                (*ig).ext_files = ((*ig).ext_files + 1usize);
            };
            let (b0, b1) = bloom_bits((pattern).as_bytes(), klo, khi, (*ig).case_mode);
            (*ig).ext_b0 = ((*ig).ext_b0 | b0);
            (*ig).ext_b1 = ((*ig).ext_b1 | b1);
            if (score > (*ig).max_ext_score) {
                (*ig).max_ext_score = score;
            };
            bucket_push_fold(
                &mut ((*ig).ext),
                &(pattern),
                klo,
                khi,
                (*ig).case_mode,
                (idx + 1usize),
            )
        }
        Bucket::General => {
            if is_file_rule {
                (*ig).general_files = ((*ig).general_files + 1usize);
            };
            if (score > (*ig).max_gen_score) {
                (*ig).max_gen_score = score;
            };
            ((*ig).general).push(idx);
            let mut i32_idx: u32 = (idx as u32);
            let mut mk: u8 = plan.match_kind;
            if ((mk == MK_LEAF_PREFIX) || (mk == MK_LEAF_AFFIX)) {
                ((*ig).gen_fb.hints).push(hint);
                ((*ig).gen_fb.idxs).push(i32_idx);
            } else if (mk == MK_LEAF_SUFFIX) {
                ((*ig).gen_lb.hints).push(hint);
                ((*ig).gen_lb.idxs).push(i32_idx);
            } else if (mk == MK_PATH_PREFIX) && empty_base {
                ((*ig).gen_pf.hints).push(hint);
                ((*ig).gen_pf.idxs).push(i32_idx);
            } else if (mk == MK_LEAF_CONTAINS) {
                ((*ig).gen_nc.masks).push(((m_klo as u32) | ((plan.key_len as u32) << 16u32)));
                ((*ig).gen_nc.idxs).push(i32_idx);
            } else if (mk == MK_PATH_CONTAINS) && !(is_anc) {
                ((*ig).gen_pc.masks).push(((m_klo as u32) | ((plan.key_len as u32) << 16u32)));
                ((*ig).gen_pc.idxs).push(i32_idx);
            } else {
                ((*ig).gen_rest).push(i32_idx);
            };
            0usize
        }
    };
    ((*ig).rules).push(Rule {
        base: base,
        pattern: pattern.to_owned(),
        negated: negated,
        dir_only: dir_only,
        anchored: anchored,
        tier: tier,
    });
    ((*ig).prev_rule).push(prev);
    ((*ig).meta).push(RuleMeta {
        score: score,
        base: base,
        flags: flags,
        match_kind: plan.match_kind,
        hint: hint,
        bucket: plan.bucket,
        key_off: m_klo,
        key_len: plan.key_len,
        p_off: plan.p_off,
        p_len: plan.p_len,
        s_off: plan.s_off,
        s_len: plan.s_len,
    });
}
