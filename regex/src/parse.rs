// Ported from pkg/regex/parse.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse.blood:9
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub root: usize,
    pub parts: Vec<Part>,
    pub sets: Vec<Set>,
    pub anchored: bool,
    pub mixed_anchor: bool,
    pub has_lazy: bool,
    pub has_choice: bool,
    pub has_multiline: bool,
    pub has_lookaround: bool,
    pub captures: usize,
    pub capture_names: Vec<String>,
    pub text_len: usize,
    pub has_upper: bool,
    pub ascii_fast: bool,
    pub word_unicode: bool,
    pub builtin: bool,
    pub raw_bytes: bool,
    pub byte_mode: bool,
    pub raw_ill: bool,
    pub literal_newline_at: Option<usize>,
    pub literal_cr_at: Option<usize>,
    pub literal_nul_at: Option<usize>,
}

// pkg/regex/parse.blood:48
#[derive(Clone, Debug, PartialEq)]
pub struct RequiredLiteral {
    pub text: String,
    pub fold: bool,
}

// pkg/regex/parse.blood:58
#[derive(Clone, Debug, PartialEq)]
pub struct PatternInfo {
    pub has_upper_literal: bool,
    pub allows_ascii_fast: bool,
    pub can_match_newline: bool,
    pub lead_literals: Vec<String>,
    pub required_literals: Vec<RequiredLiteral>,
    pub anchored_start: bool,
    pub literal_newline_at: Option<usize>,
    pub literal_cr_at: Option<usize>,
    pub literal_nul_at: Option<usize>,
    pub literal_alts: Vec<String>,
    pub required_non_ascii_atom: bool,
    pub has_lookaround: bool,
}

// pkg/regex/parse.blood:87
pub fn parse(mut text: &str, mut u: &Unicode) -> Result<Parsed, Refused> {
    Ok({ (parse_with(&(text), &(*u), false))? })
}

// pkg/regex/parse.blood:94
pub fn parse_unicode(mut text: &str) -> Result<Parsed, Refused> {
    Ok({ (parse_with(&(text), &(empty_unicode()), true))? })
}

// pkg/regex/parse.blood:100
pub fn pat_clamp_refused(
    mut text: &str,
    mut from: usize,
    mut to: usize,
    mut why: String,
) -> Refused {
    let mut c_from: usize = if (from <= (*text).len()) {
        from
    } else {
        (*text).len()
    };
    while (c_from > 0) && (c_from < (*text).len()) && (((text).as_bytes()[c_from] & 192u8) == 128u8)
    {
        c_from = (c_from - 1);
    }
    let mut c_to: usize = if (to <= (*text).len()) {
        to
    } else {
        (*text).len()
    };
    if (c_to < c_from) {
        c_to = c_from;
    };
    while (c_to < (*text).len()) && (((text).as_bytes()[c_to] & 192u8) == 128u8) {
        c_to = (c_to + 1);
    }
    Refused {
        from: c_from,
        to: c_to,
        why: why.to_owned(),
    }
}

// pkg/regex/parse.blood:113
pub fn parse_with(mut text: &str, mut u: &Unicode, mut builtin: bool) -> Result<Parsed, Refused> {
    Ok({ (parse_with_budget(&(text), &(*u), builtin, BudgetMode::ConstBounded))? })
}

// pkg/regex/parse.blood:117
pub fn parse_with_budget(
    mut text: &str,
    mut u: &Unicode,
    mut builtin: bool,
    mut budget: BudgetMode,
) -> Result<Parsed, Refused> {
    Ok({
        (parse_with_mode(
            &(text),
            &(*u),
            builtin,
            budget,
            Flags {
                icase: false,
                unicode: true,
                dotall: false,
                multiline: false,
                crlf: false,
                extended: false,
                swap_greed: false,
            },
            false,
            false,
        ))?
    })
}

// pkg/regex/parse.blood:126
pub fn parse_with_mode(
    mut text: &str,
    mut u: &Unicode,
    mut builtin: bool,
    mut budget: BudgetMode,
    mut flags: Flags,
    mut posix_ucp: bool,
    mut raw_ill: bool,
) -> Result<Parsed, Refused> {
    Ok({
        (parse_with_dialect(
            &(text),
            &(*u),
            builtin,
            budget,
            flags,
            posix_ucp,
            raw_ill,
            Dialect::Default,
        ))?
    })
}

// pkg/regex/parse.blood:131
pub fn pat_check_bytes(mut text: &str, mut budget: BudgetMode) -> Result<(), Refused> {
    Ok({
        let mut max_bytes: usize = pat_max_bytes(budget);
        if ((*text).len() > max_bytes) {
            return Err(pat_clamp_refused(
                &(text),
                max_bytes,
                (*text).len(),
                format!("a pattern may be at most {} bytes", max_bytes),
            ));
        };
    })
}

// pkg/regex/parse.blood:138
pub fn parse_with_dialect(
    mut text: &str,
    mut u: &Unicode,
    mut builtin: bool,
    mut budget: BudgetMode,
    mut flags: Flags,
    mut posix_ucp: bool,
    mut raw_ill: bool,
    mut dialect: Dialect,
) -> Result<Parsed, Refused> {
    Ok({
        (pat_check_bytes(&(text), budget))?;
        let mut p: Parser = pat_parser(&(text), builtin);
        p.budget = budget;
        p.flags = flags;
        p.posix_ucp = posix_ucp;
        p.raw_ill = raw_ill;
        let mut root: usize = match (|| -> Result<_, Refused> {
            Ok({
                match dialect {
                    Dialect::Default => {
                        let mut ast = pcre_ast_new();
                        (pat_tree(&mut (p), &(*u), &mut (ast)))?
                    }
                    Dialect::PosixBre => (pat_posix_tree(&mut (p), &(*u), true))?,
                    Dialect::PosixEre => (pat_posix_tree(&mut (p), &(*u), false))?,
                }
            })
        })() {
            Ok(value) => value,
            Err(Refused {
                from: from,
                to: to,
                why: why,
            }) => return Err(pat_clamp_refused(&(text), from, to, why.to_owned())),
        };
        let mut max_nodes: usize = if let BudgetMode::Runtime = (budget) {
            PIKE_RUNTIME_MAX_OPS
        } else {
            MAX_NODES
        };
        if (pat_node_cost(&(p.parts), root) > max_nodes) {
            return Err(Refused {
                from: 0,
                to: (*text).len(),
                why: format!("the pattern exceeds the {} node budget", max_nodes),
            });
        };
        let mut raw_bytes: bool = 'done: {
            for i in 0..(p.sets).len() {
                let mut rs: Vec<Chars> = ((p.sets)[i]).ranges.clone();
                if ((rs).len() > 0) && (((rs)[((rs).len() - 1)]).hi > PAT_SCALARS) {
                    break 'done true;
                };
            }
            { false }
        };
        let mut byte_mode: bool = !(p.flags.unicode);
        let mut all_front: bool = pat_front(&(p.parts), root, true);
        let mut start: Front = pat_starting(&(p.parts), root);
        let mut anchored: bool = ((matches!(start, Front::All)) && all_front);
        let mut mixed_anchor: bool = ((matches!(start, Front::Some)) || !(all_front));
        let mut has_lookaround: bool = pat_has_lookaround(&(p.parts));
        Parsed {
            root: root,
            parts: p.parts.clone(),
            sets: p.sets.clone(),
            anchored: anchored,
            mixed_anchor: mixed_anchor,
            has_lookaround: has_lookaround,
            has_lazy: p.has_lazy,
            has_choice: p.has_choice,
            has_multiline: p.has_multiline,
            captures: p.captures,
            capture_names: p.capture_names.clone(),
            text_len: (*text).len(),
            has_upper: p.has_upper,
            ascii_fast: p.ascii_fast,
            word_unicode: p.flags.unicode,
            builtin: builtin,
            raw_bytes: raw_bytes,
            byte_mode: byte_mode,
            raw_ill: raw_ill,
            literal_newline_at: p.literal_newline_at,
            literal_cr_at: p.literal_cr_at,
            literal_nul_at: p.literal_nul_at,
        }
    })
}

// pkg/regex/parse.blood:189
pub fn parse_runtime(mut text: &str) -> Result<Parsed, Refused> {
    Ok({ (parse_with_budget(&(text), &(empty_unicode()), true, BudgetMode::Runtime))? })
}

// pkg/regex/parse.blood:195
pub fn parse_runtime_with_unicode(mut text: &str, mut u: &Unicode) -> Result<Parsed, Refused> {
    Ok({ (parse_with_budget(&(text), &(*u), false, BudgetMode::Runtime))? })
}

// pkg/regex/parse.blood:202
pub fn parse_unicode_ucp(mut text: &str) -> Result<Parsed, Refused> {
    Ok({
        (parse_with_mode(
            &(text),
            &(empty_unicode()),
            true,
            BudgetMode::ConstBounded,
            Flags {
                icase: false,
                unicode: true,
                dotall: false,
                multiline: false,
                crlf: false,
                extended: false,
                swap_greed: false,
            },
            true,
            false,
        ))?
    })
}

// pkg/regex/parse.blood:209
pub fn parse_runtime_bytes(mut text: &str) -> Result<Parsed, Refused> {
    Ok({
        (parse_with_mode(
            &(text),
            &(empty_unicode()),
            true,
            BudgetMode::Runtime,
            Flags {
                icase: false,
                unicode: false,
                dotall: false,
                multiline: false,
                crlf: false,
                extended: false,
                swap_greed: false,
            },
            false,
            false,
        ))?
    })
}

// pkg/regex/parse.blood:216
pub fn parse_runtime_lossy(mut text: &str) -> Result<Parsed, Refused> {
    Ok({
        (parse_with_mode(
            &(text),
            &(empty_unicode()),
            true,
            BudgetMode::Runtime,
            Flags {
                icase: false,
                unicode: true,
                dotall: false,
                multiline: false,
                crlf: false,
                extended: false,
                swap_greed: false,
            },
            false,
            true,
        ))?
    })
}

// pkg/regex/parse.blood:221
pub fn analyze_runtime(mut pattern: &str) -> Result<PatternInfo, Refused> {
    Ok({ Parsed_info(&((parse_runtime(&(pattern)))?)) })
}

// pkg/regex/parse.blood:224
pub fn analyze(mut pattern: &str) -> Result<PatternInfo, Refused> {
    Ok({ Parsed_info(&((parse_unicode(&(pattern)))?)) })
}

// pkg/regex/parse.blood:232
pub fn analyze_options(mut pattern: &str, mut fold: bool) -> Result<PatternInfo, Refused> {
    Ok({
        if !(fold) {
            return Ok((analyze_runtime(&(pattern)))?);
        };
        Parsed_info(
            &((parse_with_mode(
                &(pattern),
                &(empty_unicode()),
                true,
                BudgetMode::Runtime,
                Flags {
                    icase: true,
                    unicode: true,
                    dotall: false,
                    multiline: false,
                    crlf: false,
                    extended: false,
                    swap_greed: false,
                },
                false,
                false,
            ))?),
        )
    })
}

// pkg/regex/parse.blood:238
pub fn Parsed_info(mut parsed: &Parsed) -> PatternInfo {
    PatternInfo {
        has_upper_literal: (*parsed).has_upper,
        allows_ascii_fast: (*parsed).ascii_fast,
        can_match_newline: part_can_match_nl(&((*parsed).parts), &((*parsed).sets), (*parsed).root),
        lead_literals: extract_lead_literals(&(*parsed)),
        required_literals: extract_required_literals(&(*parsed)),
        anchored_start: (*parsed).anchored,
        literal_newline_at: (*parsed).literal_newline_at,
        literal_cr_at: (*parsed).literal_cr_at,
        literal_nul_at: (*parsed).literal_nul_at,
        literal_alts: pat_literal_alts(&(*parsed)),
        required_non_ascii_atom: pat_required_non_ascii_atom(&(*parsed)),
        has_lookaround: (*parsed).has_lookaround,
    }
}

// pkg/regex/parse.blood:259
pub fn Parsed_clear_lazy(mut parsed: &mut Parsed) -> () {
    (*parsed).has_lazy = false;
}

// pkg/regex/parse.blood:268
pub fn Parsed_required_literal_sets(mut parsed: &Parsed) -> Vec<Vec<String>> {
    extract_required_literal_sets(&(*parsed))
}

// pkg/regex/parse.blood:272
pub fn pat_note_nl(mut p: &mut Parser, mut at: usize, mut c: usize) -> () {
    if (c == 10)
        && let None = ((*p).literal_newline_at)
    {
        (*p).literal_newline_at = Some(at);
    };
}

// pkg/regex/parse.blood:278
pub fn pat_note_cr(mut p: &mut Parser, mut at: usize, mut c: usize) -> () {
    if (c == 13)
        && let None = ((*p).literal_cr_at)
    {
        (*p).literal_cr_at = Some(at);
    };
}

// pkg/regex/parse.blood:284
pub fn pat_note_nul(mut p: &mut Parser, mut at: usize, mut c: usize) -> () {
    if (c == 0)
        && let None = ((*p).literal_nul_at)
    {
        (*p).literal_nul_at = Some(at);
    };
}

// pkg/regex/parse.blood:290
pub fn pat_note_scalar(mut p: &mut Parser, mut c: usize) -> () {
    if (c >= 128) {
        (*p).ascii_fast = false;
    };
    if (((*p).flags.icase || (c >= PAT_SCALARS)) || ((c >= 55296) && (c <= 57343))) {
        return ();
    };
    if (((c >= 65) && (c <= 90))
        || ((c >= 128)
            && (std_text_lower_char(BChar { value: (c as u32) }) != BChar { value: (c as u32) })))
    {
        (*p).has_upper = true;
    };
}
