// Ported from pkg/regex/match.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/match.blood:27
#[derive(Clone, Debug, PartialEq)]
pub struct Matcher {
    pub stride: usize,
    pub next: Vec<u16>,
    pub accepts: Vec<usize>,
    pub inv: Vec<usize>,
    pub alphabet: Alphabet,
    pub anchored: bool,
    pub fwd: Dfa,
    pub un: Dfa,
    pub fast: bool,
    pub skip: SkipKind,
    pub lead: LeadSkip,
    pub inner: InnerSkip,
    pub teddy: Option<Teddy>,
    pub teddy_full: bool,
    pub wide: Option<AhoCorasick>,
    pub prefilter: Prefilter,
    pub word_mask: usize,
    pub word_start: usize,
    pub prog: PikeProg,
    pub use_pike: bool,
    pub wrap_word: bool,
    pub ill_prev_word: bool,
    pub word_uni: bool,
    pub has_uni_nwb: bool,
    pub single_lead: SingleLead,
    pub longest: bool,
}

// pkg/regex/match.blood:81
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum SkipKind {
    None,
    Byte { b: u8 },
    Byte2 { a: u8, b: u8 },
    Byte3 { a: u8, b: u8, c: u8 },
    Fold2 { a: u8, b: u8 },
    Fold3 { a: u8, b: u8, c: u8 },
    Range { lo: u8, span: u8 },
}

// pkg/regex/match.blood:94
#[derive(Clone, Debug, PartialEq)]
pub struct Dfa {
    pub trans: Vec<u32>,
    pub accepts: Vec<usize>,
    pub inv: Vec<usize>,
    pub shift: u8,
    pub direct: Vec<u16>,
}

// pkg/regex/match.blood:103
pub const MATCH_BIT: u32 = (1u32 << 31u32);

// pkg/regex/match.blood:107
pub const PURE_MATCH_BIT: u32 = (1u32 << 30u32);

// pkg/regex/match.blood:110
pub const STATE_MASK: u32 = 0x3fff_ffffu32;

// pkg/regex/match.blood:115
pub const DIRECT_MAX_STATES: usize = 64;

// pkg/regex/match.blood:116
pub const DIRECT_MAX_ENTRIES: usize = 16384;

// pkg/regex/match.blood:117
pub const DPURE_MATCH_BIT: u32 = 0x4000u32;

// pkg/regex/match.blood:118
pub const DSTATE_MASK: u32 = 0x3fffu32;

// pkg/regex/match.blood:119
pub const DDEAD_ENTRY: u16 = 0xfffeu16;

// pkg/regex/match.blood:120
pub const DDEAD_U32: u32 = 0xfffeu32;

// pkg/regex/match.blood:121
pub const DWIDE_ENTRY: u16 = 0xffffu16;

// pkg/regex/match.blood:127
pub const MATCH_STATES: usize = 16384;

// pkg/regex/match.blood:130
pub const FLAT_ENTRIES: usize = 262144;

// pkg/regex/match.blood:133
pub fn match_no_dfa() -> Dfa {
    Dfa {
        trans: Vec::<u32>::new(),
        accepts: Vec::<usize>::new(),
        inv: Vec::<usize>::new(),
        shift: 0u8,
        direct: Vec::<u16>::new(),
    }
}

// pkg/regex/match.blood:138
pub fn Matcher_uses_pike(mut m: &Matcher) -> bool {
    (*m).use_pike
}

// pkg/regex/match.blood:150
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Dialect {
    Default,
    PosixEre,
    PosixBre,
}

// pkg/regex/match.blood:162
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct CompileOptions {
    pub unicode: bool,
    pub ucp: bool,
    pub word: bool,
    pub budget: BudgetMode,
    pub longest: bool,
    pub dialect: Dialect,
}

// pkg/regex/match.blood:187
pub fn Matcher_compile(mut pattern: &str, mut options: CompileOptions) -> Result<Matcher, Refused> {
    Ok({
        let mut parsed: Parsed = (parse_with_dialect(
            &(pattern),
            &(empty_unicode()),
            true,
            options.budget,
            Flags {
                icase: false,
                unicode: options.unicode,
                dotall: false,
                multiline: false,
                crlf: false,
                extended: false,
                swap_greed: false,
            },
            options.ucp,
            false,
            options.dialect,
        ))?;
        let mut m: Matcher = if options.word {
            let mut ws: Set = if parsed.word_unicode {
                Set {
                    ranges: word_ranges(),
                }
            } else {
                pat_ascii_word()
            };
            (word_matcher(parsed.clone(), ws.clone(), options.budget))?
        } else {
            (matcher_from_parsed(&(parsed), WB_NONE, false, options.budget))?
        };
        apply_longest(m.clone(), options.longest)
    })
}

// pkg/regex/match.blood:209
pub fn Matcher_compile_with_unicode(
    mut pattern: &str,
    mut tables: &Unicode,
    mut options: CompileOptions,
) -> Result<Matcher, Refused> {
    Ok({
        let mut parsed: Parsed = (parse_with_dialect(
            &(pattern),
            &(*tables),
            false,
            options.budget,
            Flags {
                icase: false,
                unicode: options.unicode,
                dotall: false,
                multiline: false,
                crlf: false,
                extended: false,
                swap_greed: false,
            },
            options.ucp,
            false,
            options.dialect,
        ))?;
        let mut m: Matcher = if options.word {
            let mut ws: Set = if parsed.word_unicode {
                let mut p: Parser = pat_parser("", false);
                (pat_word(&mut (p), &(*tables)))?
            } else {
                pat_ascii_word()
            };
            (word_matcher(parsed.clone(), ws.clone(), options.budget))?
        } else {
            (matcher_from_parsed(&(parsed), WB_NONE, false, options.budget))?
        };
        apply_longest(m.clone(), options.longest)
    })
}

// pkg/regex/match.blood:239
pub fn Matcher_from_parsed(
    mut parsed: &Parsed,
    mut options: CompileOptions,
) -> Result<Matcher, Refused> {
    Ok({
        let mut m: Matcher = if options.word {
            if !((*parsed).builtin) && (*parsed).word_unicode {
                return Err(Refused{from: 0,to: (*parsed).text_len,why: "whole-word compilation of custom Unicode tables requires Matcher.compile_with_unicode".to_owned()});
            };
            let mut ws: Set = if (*parsed).word_unicode {
                Set {
                    ranges: word_ranges(),
                }
            } else {
                pat_ascii_word()
            };
            if ((ws.ranges).len() == 0) {
                return Err(Refused {
                    from: 0,
                    to: (*parsed).text_len,
                    why: "the pinned Unicode rows name no scalar for this class".to_owned(),
                });
            };
            let mut wid: usize = find_word_set(&((*parsed).sets), &(ws));
            if (wid < ((*parsed).sets).len()) {
                (matcher_from_parsed(&(*parsed), wid, true, options.budget))?
            } else {
                let mut max_atoms: usize = pat_max_atoms(options.budget);
                if (((*parsed).sets).len() >= max_atoms) {
                    return Err(Refused {
                        from: 0,
                        to: (*parsed).text_len,
                        why: format!("a pattern may name at most {} distinct atoms", max_atoms),
                    });
                };
                (word_matcher((*parsed).clone(), ws.clone(), options.budget))?
            }
        } else {
            (matcher_from_parsed(&(*parsed), WB_NONE, false, options.budget))?
        };
        apply_longest(m.clone(), options.longest)
    })
}

// pkg/regex/match.blood:264
pub fn apply_longest(mut m: Matcher, mut longest: bool) -> Matcher {
    if longest {
        m.longest = true;
        m.prog.longest = true;
    };
    m.clone()
}

// pkg/regex/match.blood:272
pub fn find_word_set(mut sets: &Vec<Set>, mut ws: &Set) -> usize {
    for i in 0..(*sets).len() {
        if pat_set_eq(&((*sets)[i]), &(*ws)) {
            return i;
        };
    }
    (*sets).len()
}

// pkg/regex/match.blood:279
pub fn word_matcher(
    mut parsed: Parsed,
    mut ws: Set,
    mut budget: BudgetMode,
) -> Result<Matcher, Refused> {
    Ok({
        if ((ws.ranges).len() == 0) {
            return Err(Refused {
                from: 0,
                to: parsed.text_len,
                why: "the pinned Unicode rows name no scalar for this class".to_owned(),
            });
        };
        let mut wid: usize = find_word_set(&(parsed.sets), &(ws));
        if (wid == (parsed.sets).len()) {
            (parsed.sets).push(ws.clone());
        };
        let mut max_atoms: usize = pat_max_atoms(budget);
        if ((parsed.sets).len() > max_atoms) {
            return Err(Refused {
                from: 0,
                to: parsed.text_len,
                why: format!("a pattern may name at most {} distinct atoms", max_atoms),
            });
        };
        (matcher_from_parsed(&(parsed), wid, true, budget))?
    })
}

// pkg/regex/match.blood:289
pub fn is_word_scalar(mut c: u32) -> bool {
    is_word(c)
}

// pkg/regex/match.blood:292
pub fn pat_has_not_boundary(mut parts: &Vec<Part>) -> bool {
    for i in 0..(*parts).len() {
        if let Part::WordBound {
            kind: WordBoundKind::NotBoundary,
            ..
        } = ((*parts)[i].clone())
        {
            return true;
        };
    }
    false
}

// pkg/regex/match.blood:299
pub fn matcher_from_parsed(
    mut parsed: &Parsed,
    mut extra_wb: usize,
    mut wrap_word: bool,
    mut budget: BudgetMode,
) -> Result<Matcher, Refused> {
    Ok({
        let mut tlen: usize = (*parsed).text_len;
        let mut wb: usize = pat_wb_set(&((*parsed).parts));
        let mut mixed_wb: bool = false;
        if ((wb == WB_MIXED) || ((wrap_word && (wb != WB_NONE)) && (wb != extra_wb))) {
            if let BudgetMode::Runtime = (budget) {
                mixed_wb = true;
            } else {
                return Err(Refused {
                    from: 0,
                    to: tlen,
                    why: "mixing Unicode and ASCII word boundaries in one pattern is refused"
                        .to_owned(),
                });
            };
        };
        if wrap_word {
            wb = extra_wb;
        };
        let mut word_uni: bool = if ((wb == WB_NONE) || (wb == WB_MIXED)) {
            false
        } else {
            wb_unicode(&(((*parsed).sets)[wb]))
        };
        let mut ill_prev_word: bool = (word_uni
            && (wrap_word || pat_start_half_unicode(&((*parsed).parts), &((*parsed).sets))));
        let mut wide: Option<AhoCorasick> = if (*parsed).raw_bytes {
            None
        } else {
            extract_aho(&(*parsed))
        };
        let mut wide_any: bool = matches!(wide, Some(_));
        let mut pike_cap: usize = if (wide_any || (matches!(budget, BudgetMode::Runtime))) {
            PIKE_RUNTIME_MAX_OPS
        } else {
            PIKE_MAX_OPS
        };
        let mut plan: PrefilterPlan = extract_prefilter_plan(&(*parsed));
        let mut prefilter: Prefilter = plan.pf;
        let mut tex: TeddyExtract = extract_teddy(
            &(*parsed),
            wrap_word,
            !(matches!(plan.inner, InnerSkip::None)),
        );
        let mut teddy_full: bool = tex.full;
        if (*parsed).raw_bytes {
            return Ok((byte_matcher(
                &(*parsed),
                extra_wb,
                prefilter,
                plan.inner,
                tex.clone(),
                pike_cap,
                wide.clone(),
            ))?);
        };
        let mut over_nfa: bool = ((matches!(budget, BudgetMode::Runtime))
            && (pat_node_cost(&((*parsed).parts), (*parsed).root) > MAX_NODES));
        let mut use_pike: bool = (((((wide_any || (*parsed).mixed_anchor)
            || (*parsed).has_multiline)
            || (*parsed).has_lazy)
            || mixed_wb)
            || over_nfa);
        let mut words: usize = pat_sig_words(((*parsed).sets).len());
        let mut sig: Vec<usize> = vec![0; words];
        let mut split: Vec<Piece> =
            pat_partition_mode(&((*parsed).sets), &mut (sig), words, (*parsed).raw_ill);
        let mut pieces: Vec<Piece> = pat_compact(
            &(if (*parsed).raw_ill {
                split.clone()
            } else {
                pat_coalesce_surrogates(split.clone())
            }),
            &mut (sig),
            words,
        );
        let mut count: usize = ((sig).len() / words);
        if ((count + 1) > PAT_CLASSES) {
            if (wide_any
                || (if let BudgetMode::Runtime = (budget)
                    && (*parsed).builtin
                {
                    true
                } else {
                    false
                }))
            {
                return Ok((byte_matcher(
                    &(*parsed),
                    extra_wb,
                    prefilter,
                    plan.inner,
                    tex.clone(),
                    pike_cap,
                    wide.clone(),
                ))?);
            };
            return Err(Refused {
                from: 0,
                to: tlen,
                why: "the pattern names more classes than one mask holds".to_owned(),
            });
        };
        let mut masks: Vec<usize> = pat_masks(&(sig), words, ((*parsed).sets).len());
        let mut word_mask: usize = if ((wb == WB_NONE) || (wb == WB_MIXED)) {
            0
        } else {
            (masks)[wb]
        };
        let mut counted: Option<PikeProg> = if wrap_word {
            None
        } else {
            counted_program(&(*parsed), &(masks))
        };
        if (use_pike || matches!(counted, Some(_))) {
            let mut prog = match counted.clone() {
                Some(run) => run.clone(),
                None => {
                    (pike_compile_prog_with_cap(
                        &(*parsed),
                        &(masks),
                        count,
                        word_mask,
                        wrap_word,
                        word_uni,
                        plan.inner,
                        tex.teddy.clone(),
                        teddy_full,
                        pike_cap,
                    ))?
                }
            };
            let mut alphabet: Alphabet = pat_alphabet_mode(&(pieces), (*parsed).raw_ill);
            let mut direct = matches!(prog.run, Some(_));
            if !(direct) {
                pike_init_accel(&mut (prog), &(alphabet));
            };
            let mut fast =
                ((direct && ((alphabet.pages).len() == 0)) && ((alphabet.cells).len() == 1));
            return Ok(Matcher {
                stride: count,
                next: Vec::<u16>::new(),
                accepts: Vec::<usize>::new(),
                inv: Vec::<usize>::new(),
                alphabet: alphabet.clone(),
                anchored: (*parsed).anchored,
                fwd: match_no_dfa(),
                un: match_no_dfa(),
                fast: fast,
                skip: SkipKind::None,
                lead: LeadSkip::None,
                inner: InnerSkip::None,
                teddy: None,
                teddy_full: false,
                prefilter: prefilter,
                wide: wide.clone(),
                word_mask: word_mask,
                word_start: 1,
                prog: prog,
                use_pike: !(direct),
                wrap_word: wrap_word,
                ill_prev_word: ill_prev_word,
                word_uni: word_uni,
                has_uni_nwb: false,
                single_lead: SingleLead::None,
                longest: false,
            });
        };
        let mut teddy_opt: Option<Teddy> = tex.teddy.clone();
        let mut prog: PikeProg = (pike_compile_prog_with_cap(
            &(*parsed),
            &(masks),
            count,
            word_mask,
            wrap_word,
            word_uni,
            plan.inner,
            None,
            false,
            pike_cap,
        ))?;
        let mut all: usize = if ((count + 1) >= 64) {
            usize::MAX
        } else {
            ((1 << (count + 1)) - 1)
        };
        let mut n: Nfa = nfa();
        let mut end: usize = accept(&mut (n));
        let mut strict_not: bool = pat_strict_not(&(*parsed));
        let mut lanes: LanePair = if (word_mask == 0) {
            let mut s: usize = pat_lower(
                &mut (n),
                &((*parsed).parts),
                (*parsed).root,
                &(masks),
                (1 << count),
                all,
                strict_not,
                end,
            );
            LanePair { nw: s, w: s }
        } else if wrap_word {
            let mut end_nw: usize = if word_uni {
                ahead(&mut (n), (all ^ word_mask), end)
            } else {
                ahead_inv(&mut (n), (all ^ word_mask), end)
            };
            let mut inner: LanePair = pat_lower_wb(
                &mut (n),
                &((*parsed).parts),
                (*parsed).root,
                &(masks),
                word_mask,
                word_uni,
                (1 << count),
                all,
                strict_not,
                LanePair {
                    nw: end_nw,
                    w: end_nw,
                },
            );
            LanePair {
                nw: inner.nw,
                w: ahead(&mut (n), 0, end),
            }
        } else {
            pat_lower_wb(
                &mut (n),
                &((*parsed).parts),
                (*parsed).root,
                &(masks),
                word_mask,
                word_uni,
                (1 << count),
                all,
                strict_not,
                LanePair { nw: end, w: end },
            )
        };
        let mut why: String = node_over(&(n));
        if (why.len() > 0) {
            if let BudgetMode::Runtime = (budget) {
                prog.teddy = teddy_opt.clone();
                prog.teddy_full = teddy_full;
                return Ok(Matcher {
                    stride: count,
                    next: Vec::<u16>::new(),
                    accepts: Vec::<usize>::new(),
                    inv: Vec::<usize>::new(),
                    alphabet: pat_alphabet_mode(&(pieces), (*parsed).raw_ill),
                    anchored: (*parsed).anchored,
                    fwd: match_no_dfa(),
                    un: match_no_dfa(),
                    fast: false,
                    skip: SkipKind::None,
                    lead: LeadSkip::None,
                    inner: InnerSkip::None,
                    teddy: None,
                    teddy_full: false,
                    prefilter: prefilter,
                    wide: None,
                    word_mask: word_mask,
                    word_start: 1,
                    prog: prog.clone(),
                    use_pike: true,
                    wrap_word: wrap_word,
                    ill_prev_word: ill_prev_word,
                    word_uni: word_uni,
                    has_uni_nwb: false,
                    single_lead: SingleLead::None,
                    longest: false,
                });
            };
            return Err(Refused {
                from: 0,
                to: tlen,
                why: why.to_owned(),
            });
        };
        let mut full: bool = false;
        let mut settled: bool = false;
        let mut blow: bool = false;
        let mut m: Matcher = match_dfa(
            &(n),
            lanes.nw,
            lanes.w,
            (count + 1),
            &mut (full),
            &mut (settled),
            &mut (blow),
        );
        if !(settled) {
            return Err(Refused {
                from: 0,
                to: tlen,
                why: "the pattern's assertions do not settle".to_owned(),
            });
        };
        if (blow || full) && teddy_full && (matches!(teddy_opt, Some(_))) {
            let mut alphabet: Alphabet = pat_alphabet_mode(&(pieces), (*parsed).raw_ill);
            return Ok(Matcher {
                stride: count,
                next: Vec::<u16>::new(),
                accepts: Vec::<usize>::new(),
                inv: Vec::<usize>::new(),
                alphabet: alphabet.clone(),
                anchored: false,
                fwd: match_no_dfa(),
                un: match_no_dfa(),
                fast: false,
                skip: SkipKind::None,
                lead: LeadSkip::None,
                inner: InnerSkip::None,
                teddy: teddy_opt.clone(),
                teddy_full: true,
                prefilter: prefilter,
                wide: None,
                word_mask: word_mask,
                word_start: 1,
                prog: prog.clone(),
                use_pike: false,
                wrap_word: wrap_word,
                ill_prev_word: ill_prev_word,
                word_uni: word_uni,
                has_uni_nwb: false,
                single_lead: SingleLead::None,
                longest: false,
            });
        };
        if (blow || full) && (matches!(budget, BudgetMode::Runtime)) {
            prog.teddy = teddy_opt.clone();
            prog.teddy_full = teddy_full;
            return Ok(Matcher {
                stride: count,
                next: Vec::<u16>::new(),
                accepts: Vec::<usize>::new(),
                inv: Vec::<usize>::new(),
                alphabet: pat_alphabet_mode(&(pieces), (*parsed).raw_ill),
                anchored: (*parsed).anchored,
                fwd: match_no_dfa(),
                un: match_no_dfa(),
                fast: false,
                skip: SkipKind::None,
                lead: LeadSkip::None,
                inner: InnerSkip::None,
                teddy: None,
                teddy_full: false,
                prefilter: prefilter,
                wide: None,
                word_mask: word_mask,
                word_start: 1,
                prog: prog.clone(),
                use_pike: true,
                wrap_word: wrap_word,
                ill_prev_word: ill_prev_word,
                word_uni: word_uni,
                has_uni_nwb: false,
                single_lead: SingleLead::None,
                longest: false,
            });
        };
        if blow {
            return Err(Refused {
                from: 0,
                to: tlen,
                why: "the pattern asks for more compile work than the budget allows".to_owned(),
            });
        };
        if full {
            let mut why: String = "the pattern needs more than ".to_owned();
            regex_decimal(&mut (why), MATCH_STATES);
            (why).push_str(" DFA states");
            return Err(Refused {
                from: 0,
                to: tlen,
                why: why.to_owned(),
            });
        };
        let mut alphabet: Alphabet = pat_alphabet_mode(&(pieces), (*parsed).raw_ill);
        let mut word_start: usize = if (lanes.w != lanes.nw) { 2 } else { 1 };
        let mut classes: usize = (count + 1);
        let mut has_flat: bool = true;
        let mut fwd_states: usize = (m.accepts).len();
        let mut fwd: Dfa = match_flat(&(m), classes, &mut (has_flat));
        let mut un_states: usize = 0usize;
        let mut un: Dfa = if has_flat && !((*parsed).anchored) {
            match_unanchored(
                &mut (n),
                lanes.nw,
                lanes.w,
                word_mask,
                all,
                classes,
                &mut (has_flat),
                &mut (un_states),
            )
        } else {
            match_no_dfa()
        };
        let mut fast: bool =
            ((has_flat && ((alphabet.pages).len() == 0)) && ((alphabet.cells).len() == 1));
        let mut can_skip: bool = ((((has_flat && !((*parsed).anchored))
            && ((un.accepts).len() > 1))
            && ((un.accepts)[1] == 0))
            && (((word_mask == 0) || ((un.accepts).len() <= 2)) || ((un.accepts)[2] == 0)));
        let mut skip: SkipKind = if can_skip {
            match_skip(&(un), &(alphabet), &(pieces), (word_mask != 0))
        } else {
            SkipKind::None
        };
        let mut lead = if can_skip { prog.lead } else { LeadSkip::None };
        let mut inner = if can_skip {
            prog.inner
        } else {
            InnerSkip::None
        };
        let mut lead_full: bool = match prog.lead {
            LeadSkip::Exact { full: full, .. } => full,
            LeadSkip::Fold { full: full, .. } => full,
            _ => false,
        };
        if !(teddy_full) && !(lead_full) {
            if ((fwd.trans).len() > 0usize)
                && (fwd_states >= 2usize)
                && (fwd_states <= DIRECT_MAX_STATES)
            {
                fwd.direct = match_build_direct(&(fwd), fwd_states, count, &(alphabet));
            };
            let mut un_hot: bool = (((has_flat && !((*parsed).anchored))
                && (matches!(teddy_opt, None)))
                && (!(matches!(inner, InnerSkip::None))
                    || ((matches!(lead, LeadSkip::None))
                        && ((matches!(skip, SkipKind::None))
                            || (matches!(skip, SkipKind::Range { .. }))))));
            if un_hot && (un_states >= 2usize) && (un_states <= DIRECT_MAX_STATES) {
                un.direct = match_build_direct(&(un), un_states, count, &(alphabet));
            };
        };
        let mut has_uni_nwb: bool = (word_uni && pat_has_not_boundary(&((*parsed).parts)));
        let mut single_lead: SingleLead = if !((*parsed).anchored)
            && !(teddy_full)
            && (matches!(teddy_opt, None))
            && (matches!(prog.run, None))
            && (matches!(lead, LeadSkip::None))
            && (prog.min_bytes >= 1usize)
            && ((fwd.direct).len() >= 512usize)
        {
            match_single_lead(
                &(alphabet),
                &(fwd),
                &(m.accepts),
                &(m.inv),
                &(m.next),
                m.stride,
                word_start,
                has_uni_nwb,
            )
        } else {
            SingleLead::None
        };
        Matcher {
            stride: m.stride,
            next: m.next.clone(),
            accepts: m.accepts.clone(),
            inv: m.inv.clone(),
            alphabet: alphabet.clone(),
            anchored: (*parsed).anchored,
            fwd: fwd.clone(),
            un: un.clone(),
            fast: fast,
            skip: skip,
            lead: lead,
            inner: inner,
            teddy: teddy_opt.clone(),
            teddy_full: teddy_full,
            prefilter: prefilter,
            wide: None,
            word_mask: word_mask,
            word_start: word_start,
            prog: prog.clone(),
            use_pike: false,
            wrap_word: wrap_word,
            ill_prev_word: ill_prev_word,
            word_uni: word_uni,
            has_uni_nwb: has_uni_nwb,
            single_lead: single_lead,
            longest: false,
        }
    })
}

// pkg/regex/match.blood:475
pub fn byte_matcher(
    mut parsed: &Parsed,
    mut extra_wb: usize,
    mut prefilter: Prefilter,
    mut inner: InnerSkip,
    mut tex: TeddyExtract,
    mut cap: usize,
    mut wide: Option<AhoCorasick>,
) -> Result<Matcher, Refused> {
    Ok({
        let mut atoms: Vec<Set> = Vec::<Set>::new();
        let mut wrap_word = (extra_wb != WB_NONE);
        let mut word_edges = (if wrap_word && let Some(_) = (wide.clone()) {
            true
        } else {
            false
        });
        if word_edges {
            (atoms).push(Set {
                ranges: ((((*parsed).sets)[extra_wb]).ranges).clone(),
            });
        };
        let mut words: usize = pat_sig_words((atoms).len());
        let mut sig: Vec<usize> = vec![0; words];
        let mut pieces: Vec<Piece> = pat_compact(
            &(pat_partition(&(atoms), &mut (sig), words)),
            &mut (sig),
            words,
        );
        let mut count: usize = ((sig).len() / words);
        let mut masks: Vec<usize> = pat_masks(&(sig), words, (atoms).len());
        let mut word_mask: usize = if word_edges { (masks)[0] } else { 0 };
        let mut word_uni = (wrap_word && wb_unicode(&(((*parsed).sets)[extra_wb])));
        let mut prog = (pike_compile_raw_prog(
            &(*parsed),
            wrap_word,
            word_uni,
            inner,
            tex.teddy.clone(),
            tex.full,
            cap,
        ))?;
        let mut direct = matches!(prog.run, Some(_));
        Matcher {
            stride: count,
            next: Vec::<u16>::new(),
            accepts: Vec::<usize>::new(),
            inv: Vec::<usize>::new(),
            alphabet: pat_alphabet_mode(&(pieces), (*parsed).raw_ill),
            anchored: (*parsed).anchored,
            fwd: match_no_dfa(),
            un: match_no_dfa(),
            fast: direct,
            skip: SkipKind::None,
            lead: LeadSkip::None,
            inner: InnerSkip::None,
            teddy: None,
            teddy_full: false,
            prefilter: prefilter,
            wide: wide.clone(),
            word_mask: word_mask,
            word_start: 1,
            prog: prog.clone(),
            use_pike: !(direct),
            wrap_word: wrap_word,
            ill_prev_word: word_uni,
            word_uni: word_uni,
            has_uni_nwb: false,
            single_lead: SingleLead::None,
            longest: false,
        }
    })
}

// pkg/regex/match.blood:504
pub fn match_flat(mut m: &Matcher, mut classes: usize, mut fast: &mut bool) -> Dfa {
    let mut eof: usize = (classes - 1);
    let mut all: usize = if ((eof + 1) >= 64) {
        usize::MAX
    } else {
        ((1usize << (eof + 1)) - 1)
    };
    let mut states: usize = ((*m).accepts).len();
    let mut shift: u8 = 0u8;
    let mut row: usize = 1;
    while (row < eof) {
        row = (row * 2);
        shift = (shift + 1u8);
    }
    if (((states == 0) || (states > MATCH_STATES)) || ((states * row) > FLAT_ENTRIES)) {
        (*fast) = false;
        return match_no_dfa();
    };
    let mut cap: usize = 1;
    while (cap < (states * row)) {
        cap = (cap * 2);
    }
    let mut trans: Vec<u32> = vec![0u32; cap];
    for s in 0..states {
        for k in 0..eof {
            let mut to: usize = (((*m).next)[((s * (*m).stride) + k)] as usize);
            if (to != 0) {
                let mut acc: usize = ((*m).accepts)[to];
                let mut e: u32 = ((to << (shift as usize)) as u32);
                if (acc != 0) {
                    e = (e | MATCH_BIT);
                    if ((acc & all) == all) && inv_allows(&((*m).inv), to) {
                        e = (e | PURE_MATCH_BIT);
                    };
                };
                (trans)[((s * row) + k)] = e;
            };
        }
    }
    let mut acap: usize = 2;
    while (acap < states) {
        acap = (acap * 2);
    }
    let mut accepts: Vec<usize> = vec![0usize; acap];
    for s in 0..states {
        (accepts)[s] = ((*m).accepts)[s];
    }
    (*fast) = true;
    Dfa {
        trans: trans.clone(),
        accepts: accepts.clone(),
        inv: ((*m).inv).clone(),
        shift: shift,
        direct: Vec::<u16>::new(),
    }
}

// pkg/regex/match.blood:542
pub fn match_build_direct(
    mut dfa: &Dfa,
    mut states: usize,
    mut eof: usize,
    mut alphabet: &Alphabet,
) -> Vec<u16> {
    let mut trans: &[u32] = (&((*dfa).trans)[0..((*dfa).trans).len()]);
    if (((((states < 2usize) || (states > DIRECT_MAX_STATES)) || (eof == 0usize))
        || (eof > 64usize))
        || (trans.len() == 0usize))
    {
        return Vec::<u16>::new();
    };
    let mut tmask: usize = (trans.len() - 1usize);
    if ((trans.len() & tmask) != 0usize) {
        return Vec::<u16>::new();
    };
    let mut shift: u32 = (((*dfa).shift as u32) & 31u32);
    let mut row: usize = (1usize << (shift as usize));
    let mut cap: usize = 512usize;
    while (cap < (states * 256usize)) {
        cap = (cap * 2usize);
    }
    let mut direct: Vec<u16> = vec![DWIDE_ENTRY; cap];
    let mut rmap: [u16; 64] = [0u16; 64];
    let mut s: usize = 1usize;
    while (s < states) {
        let mut srow: usize = (s * row);
        let mut k: usize = 0usize;
        while (k < eof) {
            let mut e: u32 = (trans)[((srow + k) & tmask)];
            (rmap)[k] = if (e == 0u32) {
                DDEAD_ENTRY
            } else {
                let mut to: u32 = ((e & STATE_MASK) >> shift);
                (((to << 8u32) | ((e >> 16u32) & 0xc000u32)) as u16)
            };
            k = (k + 1usize);
        }
        let mut base: usize = (s * 256usize);
        let mut b: usize = 0usize;
        while (b < 128usize) {
            (direct)[(base + b)] = (rmap)[((((*alphabet).ascii)[b] as usize) & 63usize)];
            b = (b + 1usize);
        }
        s = (s + 1usize);
    }
    direct.clone()
}

// pkg/regex/match.blood:588
pub fn match_unanchored(
    mut n: &mut Nfa,
    mut start0: usize,
    mut start1: usize,
    mut word_mask: usize,
    mut all: usize,
    mut classes: usize,
    mut fast: &mut bool,
    mut out_states: &mut usize,
) -> Dfa {
    (*out_states) = 0usize;
    if !(*fast) {
        return match_no_dfa();
    };
    let mut need: usize = if (word_mask == 0) { 2 } else { 5 };
    if ((((*n).nodes).len() + need) > MAX_NODES) {
        (*fast) = false;
        return match_no_dfa();
    };
    let mut root0: usize = 0;
    let mut root1: usize = 0;
    if (word_mask == 0) {
        let mut loop_id: usize = add(&mut (*n), Node::Take { mask: all, to: 0 });
        root0 = add(
            &mut (*n),
            Node::Fork {
                first: start0,
                second: loop_id,
            },
        );
        root1 = root0;
        if !((*n).over) {
            ((*n).nodes)[loop_id] = Node::Take {
                mask: all,
                to: root0,
            };
        };
    } else {
        let mut loop_w: usize = add(
            &mut (*n),
            Node::Take {
                mask: word_mask,
                to: 0,
            },
        );
        let mut loop_nw: usize = add(
            &mut (*n),
            Node::Take {
                mask: (all ^ word_mask),
                to: 0,
            },
        );
        let mut loop_both: usize = add(
            &mut (*n),
            Node::Fork {
                first: loop_w,
                second: loop_nw,
            },
        );
        root0 = add(
            &mut (*n),
            Node::Fork {
                first: start0,
                second: loop_both,
            },
        );
        root1 = add(
            &mut (*n),
            Node::Fork {
                first: start1,
                second: loop_both,
            },
        );
        if !((*n).over) {
            ((*n).nodes)[loop_w] = Node::Take {
                mask: word_mask,
                to: root1,
            };
            ((*n).nodes)[loop_nw] = Node::Take {
                mask: (all ^ word_mask),
                to: root0,
            };
        };
    };
    let mut full: bool = false;
    let mut settled: bool = false;
    let mut blown: bool = false;
    let mut m: Matcher = match_dfa(
        &(*n),
        root0,
        root1,
        classes,
        &mut (full),
        &mut (settled),
        &mut (blown),
    );
    if ((full || !(settled)) || blown) {
        (*fast) = false;
        return match_no_dfa();
    };
    let mut ok: bool = false;
    let mut dfa: Dfa = match_flat(&(m), classes, &mut (ok));
    if ok {
        (*out_states) = (m.accepts).len();
        dfa.clone()
    } else {
        (*fast) = false;
        match_no_dfa()
    }
}

// pkg/regex/match.blood:637
#[inline]
pub fn Matcher_has_flat_dfa(mut m: &Matcher) -> bool {
    (matches!((*m).prog.run, Some(_))
        || ((((*m).fwd.trans).len() > 0) && ((*m).anchored || (((*m).un.trans).len() > 0))))
}

// pkg/regex/match.blood:642
pub fn Matcher_has_teddy(mut m: &Matcher) -> bool {
    ((matches!((*m).teddy, Some(_))) || (matches!((*m).prog.teddy, Some(_))))
}

// pkg/regex/match.blood:647
pub fn Matcher_teddy_is_full(mut m: &Matcher) -> bool {
    ((*m).teddy_full || (*m).prog.teddy_full)
}

// pkg/regex/match.blood:654
pub fn match_skip(
    mut t: &Dfa,
    mut alphabet: &Alphabet,
    mut pieces: &Vec<Piece>,
    mut has_wb: bool,
) -> SkipKind {
    if (((*t).accepts)[1] != 0) {
        return SkipKind::None;
    };
    let mut two: bool = (has_wb && (((*t).accepts).len() > 2));
    if two && (((*t).accepts)[2] != 0) {
        return SkipKind::None;
    };
    let mut r1: u32 = (1u32 << ((*t).shift as u32));
    let mut r2: u32 = if two {
        (2u32 << ((*t).shift as u32))
    } else {
        r1
    };
    for i in 0..(*pieces).len() {
        let mut pc: Piece = (*pieces)[i];
        if (pc.hi > 128) {
            let mut e1: u32 = ((*t).trans)[((r1 as usize) + pc.class)];
            if (e1 != r1) && (!(two) || (e1 != r2)) {
                return SkipKind::None;
            };
            if two {
                let mut e2: u32 = ((*t).trans)[((r2 as usize) + pc.class)];
                if (e2 != r1) && (e2 != r2) {
                    return SkipKind::None;
                };
            };
        };
    }
    let mut lo_mask: usize = 0;
    let mut hi_mask: usize = 0;
    for b in 0..128 {
        let mut cls: usize = (((*alphabet).ascii)[b] as usize);
        let mut e1: u32 = ((*t).trans)[((r1 as usize) + cls)];
        let mut leaves: bool = ((e1 != r1) && (!(two) || (e1 != r2)));
        if !(leaves) && two {
            let mut e2: u32 = ((*t).trans)[((r2 as usize) + cls)];
            leaves = ((e2 != r1) && (e2 != r2));
        };
        if leaves {
            if (b < 64) {
                lo_mask = (lo_mask | (1usize << b));
            } else {
                hi_mask = (hi_mask | (1usize << (b - 64)));
            };
        };
    }
    skip_from_ascii_mask(lo_mask, hi_mask)
}

// pkg/regex/match.blood:695
pub fn match_dfa(
    mut n: &Nfa,
    mut root: usize,
    mut root1: usize,
    mut classes: usize,
    mut full: &mut bool,
    mut settled: &mut bool,
    mut blow: &mut bool,
) -> Matcher {
    let mut eof: usize = (classes - 1);
    let mut allk: usize = if (classes >= 64) {
        usize::MAX
    } else {
        ((1usize << classes) - 1)
    };
    let mut states: Vec<Vec<usize>> = Vec::<Vec<usize>>::new();
    (states).reserve(16);
    (states).push(Vec::<usize>::new());
    (states).push(vec![root]);
    if (root1 != root) {
        (states).push(vec![root1]);
    };
    let mut nlen: usize = ((*n).nodes).len();
    let mut seen: Vec<u32> = vec![0u32; nlen];
    let mut queued: Vec<u32> = vec![0u32; nlen];
    let mut next: Vec<u16> = Vec::<u16>::new();
    (next).reserve((eof * 16));
    let mut index: Vec<usize> = vec![0; 64];
    index_seed(&(states), &mut (index));
    let mut spent: usize = 0;
    let mut stack: Vec<usize> = Vec::<usize>::new();
    let mut work: Vec<usize> = Vec::<usize>::new();
    let mut take_pc: Vec<usize> = Vec::<usize>::new();
    let mut take_mask: Vec<usize> = Vec::<usize>::new();
    let mut take_to: Vec<usize> = Vec::<usize>::new();
    let mut out: Vec<usize> = Vec::<usize>::new();
    let mut gate: Vec<usize> = Vec::<usize>::new();
    let mut queue: Vec<usize> = Vec::<usize>::new();
    for _k in 0..eof {
        (next).push(0);
    }
    let mut _gen: u32 = 0u32;
    let mut sgen: u32 = 0u32;
    let mut s: usize = 1;
    (*blow) = false;
    while (s < (states).len()) && ((states).len() <= MATCH_STATES) && !(*blow) {
        let mut has_ahead: bool = false;
        let mut any_mask: usize = 0usize;
        {
            let mut start: Vec<usize> = (states)[s].clone();
            sgen = (sgen + 1u32);
            (work).clear();
            (take_pc).clear();
            (take_mask).clear();
            (take_to).clear();
            spent = (spent
                + match_closure(
                    &(*n),
                    &(start),
                    &mut (stack),
                    &mut (work),
                    &mut (take_pc),
                    &mut (take_mask),
                    &mut (take_to),
                    &mut (seen),
                    sgen,
                    allk,
                    &mut (any_mask),
                    &mut (has_ahead),
                ));
            if has_ahead {
                if ((gate).len() == 0usize) {
                    gate = vec![0usize; nlen];
                };
                (queue).clear();
                spent = (spent
                    + match_gates(&(*n), &(start), &(work), &mut (gate), &mut (queue), allk));
            };
        };
        if (spent > COMPILE_WORK_BUDGET) {
            (*blow) = true;
            break;
        };
        let mut take_n: usize = (take_mask).len();
        if has_ahead {
            any_mask = 0usize;
            for i in 0..take_n {
                let mut eff: usize = ((take_mask)[i] & (gate)[(take_pc)[i]]);
                (take_mask)[i] = eff;
                any_mask = (any_mask | eff);
            }
        };
        if (take_n == 0usize) {
            for _k in 0..eof {
                (next).push(0u16);
            }
        } else if (take_n == 1usize) {
            let mut single_id: u16 = 0u16;
            let mut have_single: bool = false;
            for k in 0..eof {
                spent = (spent + 1usize);
                if (spent > COMPILE_WORK_BUDGET) {
                    (*blow) = true;
                    break;
                };
                if ((any_mask & (1usize << k)) == 0usize) {
                    (next).push(0u16);
                } else {
                    if !(have_single) {
                        (out).clear();
                        (out).push((take_to)[0]);
                        single_id = (intern_cloned(&mut (states), &mut (index), &(out)) as u16);
                        have_single = true;
                    };
                    (next).push(single_id);
                };
            }
        } else {
            let mut tm: &[usize] = (&(take_mask)[0..take_n]);
            let mut tt: &[usize] = (&(take_to)[0..take_n]);
            for k in 0..eof {
                spent = (spent + take_n);
                if (spent > COMPILE_WORK_BUDGET) {
                    (*blow) = true;
                    break;
                };
                let mut bit: usize = (1usize << k);
                if ((any_mask & bit) == 0usize) {
                    (next).push(0u16);
                    continue;
                };
                (out).clear();
                _gen = (_gen + 1u32);
                for i in 0..take_n {
                    if (((tm)[i] & bit) != 0usize) {
                        let mut to: usize = (tt)[i];
                        if ((queued)[to] != _gen) {
                            (queued)[to] = _gen;
                            (out).push(to);
                        };
                    };
                }
                if ((out).len() > 1usize) {
                    match_sort_in_place(&mut (out));
                };
                (next).push((intern_cloned(&mut (states), &mut (index), &(out)) as u16));
            }
        };
        s = (s + 1);
    }
    (*full) = (s < (states).len());
    let mut reach_inv: Vec<u8> = Vec::<u8>::new();
    let mut reach: Vec<usize> = node_accepts(&(*n), &mut (reach_inv), &mut (*settled));
    let mut accepts: Vec<usize> = Vec::<usize>::new();
    (accepts).reserve((states).len());
    let mut nwords: usize = (((states).len() + 63) >> 6);
    let mut inv: Vec<usize> = vec![0usize; nwords];
    for st in 0..(states).len() {
        let mut bits: usize = 0;
        let mut ok_inv: bool = false;
        let mut set: Vec<usize> = (states)[st].clone();
        for i in 0..(set).len() {
            let mut nid: usize = (set)[i];
            bits = (bits | (reach)[nid]);
            if ((reach_inv)[nid] != 0u8) {
                ok_inv = true;
            };
        }
        (accepts).push(bits);
        if ok_inv {
            let mut w: usize = (st >> 6);
            (inv)[w] = ((inv)[w] | (1usize << (st & 63)));
        };
    }
    Matcher {
        stride: eof,
        next: next.clone(),
        accepts: accepts.clone(),
        inv: inv.clone(),
        alphabet: Alphabet {
            ascii: [0u8; 128],
            pages: Vec::<u16>::new(),
            cells: Vec::<u8>::new(),
            raw_ill: false,
        },
        anchored: false,
        fwd: match_no_dfa(),
        un: match_no_dfa(),
        fast: false,
        skip: SkipKind::None,
        lead: LeadSkip::None,
        inner: InnerSkip::None,
        teddy: None,
        teddy_full: false,
        prefilter: Prefilter::None,
        wide: None,
        word_mask: 0,
        word_start: 1,
        prog: empty_pike_prog(),
        use_pike: false,
        wrap_word: false,
        ill_prev_word: false,
        word_uni: false,
        has_uni_nwb: false,
        single_lead: SingleLead::None,
        longest: false,
    }
}

// pkg/regex/match.blood:831
pub const PAT_SETTLE: usize = (4 * PAT_DEPTH);

// pkg/regex/match.blood:838
pub fn node_accepts(mut n: &Nfa, mut inv_out: &mut Vec<u8>, mut settled: &mut bool) -> Vec<usize> {
    let mut nodes: usize = ((*n).nodes).len();
    let mut mask: Vec<usize> = numbers(nodes, 0);
    (*inv_out) = vec![0u8; nodes];
    (*settled) = false;
    for _round in 0..PAT_SETTLE {
        let mut changed: bool = false;
        for pc in 0..nodes {
            let mut v: usize = 0;
            let mut iv: u8 = 0u8;
            match ((*n).nodes)[pc] {
                Node::Match => {
                    v = usize::MAX;
                    iv = 1u8;
                }
                Node::Fork {
                    first: first,
                    second: second,
                } => {
                    v = ((mask)[first] | (mask)[second]);
                    iv = ((*inv_out)[first] | (*inv_out)[second]);
                }
                Node::Ahead {
                    mask: bits,
                    to: to,
                    inv: inv,
                } => {
                    v = (bits & (mask)[to]);
                    iv = if inv { (*inv_out)[to] } else { 0u8 };
                }
                Node::Take { mask: _, to: _ } => (),
            };
            if (v != (mask)[pc]) {
                (mask)[pc] = v;
                changed = true;
            };
            if (iv != (*inv_out)[pc]) {
                (*inv_out)[pc] = iv;
                changed = true;
            };
        }
        if !(changed) {
            (*settled) = true;
            break;
        };
    }
    mask.clone()
}

// pkg/regex/match.blood:872
pub fn match_closure(
    mut n: &Nfa,
    mut threads: &Vec<usize>,
    mut stack: &mut Vec<usize>,
    mut work: &mut Vec<usize>,
    mut take_pc: &mut Vec<usize>,
    mut take_mask: &mut Vec<usize>,
    mut take_to: &mut Vec<usize>,
    mut seen: &mut Vec<u32>,
    mut _gen: u32,
    mut allk: usize,
    mut any_mask: &mut usize,
    mut has_ahead: &mut bool,
) -> usize {
    (*stack).clear();
    for i in 0..(*threads).len() {
        (*stack).push((*threads)[i]);
    }
    let mut visits: usize = 0;
    while ((*stack).len() > 0) {
        let mut pc: usize = (*stack).pop().expect("nonempty buffer");
        if ((*seen)[pc] != _gen) {
            (*seen)[pc] = _gen;
            visits = (visits + 1);
            (*work).push(pc);
            match ((*n).nodes)[pc] {
                Node::Match => (),
                Node::Fork {
                    first: first,
                    second: second,
                } => {
                    (*stack).push(second);
                    (*stack).push(first);
                }
                Node::Ahead {
                    mask: _,
                    to: to,
                    inv: _,
                } => {
                    (*has_ahead) = true;
                    (*stack).push(to);
                }
                Node::Take { mask: mask, to: to } => {
                    let mut eff: usize = (mask & allk);
                    (*take_pc).push(pc);
                    (*take_mask).push(eff);
                    (*take_to).push(to);
                    (*any_mask) = ((*any_mask) | eff);
                }
            };
        };
    }
    visits
}

// pkg/regex/match.blood:908
#[cold]
pub fn match_gates(
    mut n: &Nfa,
    mut threads: &Vec<usize>,
    mut work: &Vec<usize>,
    mut gate: &mut Vec<usize>,
    mut queue: &mut Vec<usize>,
    mut all: usize,
) -> usize {
    let mut spent: usize = 0;
    for i in 0..(*work).len() {
        (*gate)[(*work)[i]] = 0;
    }
    for i in 0..(*threads).len() {
        let mut pc: usize = (*threads)[i];
        (*gate)[pc] = all;
        (*queue).push(pc);
    }
    while ((*queue).len() > 0) {
        let mut pc: usize = (*queue).pop().expect("nonempty buffer");
        let mut g: usize = (*gate)[pc];
        match ((*n).nodes)[pc] {
            Node::Fork {
                first: first,
                second: second,
            } => {
                if (((*gate)[first] | g) != (*gate)[first]) {
                    (*gate)[first] = ((*gate)[first] | g);
                    (*queue).push(first);
                    spent = (spent + 1);
                };
                if (((*gate)[second] | g) != (*gate)[second]) {
                    (*gate)[second] = ((*gate)[second] | g);
                    (*queue).push(second);
                    spent = (spent + 1);
                };
            }
            Node::Ahead {
                mask: mask,
                to: to,
                inv: _,
            } => {
                let mut t: usize = (g & mask);
                if (((*gate)[to] | t) != (*gate)[to]) {
                    (*gate)[to] = ((*gate)[to] | t);
                    (*queue).push(to);
                    spent = (spent + 1);
                };
            }
            Node::Match | Node::Take { .. } => (),
        };
    }
    spent
}

// pkg/regex/match.blood:947
pub fn match_sort_in_place(mut out: &mut Vec<usize>) -> () {
    let mut n: usize = (*out).len();
    if (n < 2) {
        return ();
    };
    if (n > 16usize) {
        let mut tmp: Vec<usize> = Vec::<usize>::with_capacity(n);
        for i in 0..n {
            (tmp).push((*out)[i]);
        }
        (tmp).sort_unstable();
        for i in 0..n {
            (*out)[i] = (tmp)[i];
        }
        return ();
    };
    for i in 1..n {
        let mut x: usize = (*out)[i];
        let mut j: usize = i;
        while (j > 0) && ((*out)[(j - 1)] > x) {
            (*out)[j] = (*out)[(j - 1)];
            j = (j - 1);
        }
        (*out)[j] = x;
    }
}

// pkg/regex/match.blood:971
pub fn ascii() -> Unicode {
    let mut folding: String = "".to_owned();
    for c in 65..91 {
        (folding).push_str("00");
        (folding).push_str(&(match_hex(c)));
        (folding).push_str("; C; 00");
        (folding).push_str(&(match_hex((c + 32))));
        (folding).push_str(";\n");
    }
    Unicode {
        general: match_bytes("0030..0039 ; Nd\n0041..005A ; Lu\n0061..007A ; Ll\n"),
        properties: match_bytes("0009..000D ; White_Space\n0020 ; White_Space\n"),
        folding: match_bytes(&(folding)),
    }
}

// pkg/regex/match.blood:988
pub fn match_hex(mut b: usize) -> String {
    let mut out: String = "".to_owned();
    (out).push_str(&(std_text_from_scalar((std_enc_hex_digit_upper((b >> 4) as u8) as u32))));
    (out).push_str(&(std_text_from_scalar((std_enc_hex_digit_upper((b) as u8) as u32))));
    out.to_owned()
}

// pkg/regex/match.blood:996
pub fn match_bytes(mut s: &str) -> Vec<u8> {
    let mut b: Vec<u8> = vec![0; (*s).len()];
    (b).copy_from_str(0, s.to_owned(), 0, (*s).len());
    b.clone()
}
