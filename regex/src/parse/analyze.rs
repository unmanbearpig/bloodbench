// Ported from pkg/regex/parse/analyze.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse/analyze.blood:6
pub fn pat_has_lookaround(mut parts: &Vec<Part>) -> bool {
    for i in 0..(*parts).len() {
        if let Part::Not { .. } = ((*parts)[i].clone()) {
            return true;
        };
    }
    false
}

// pkg/regex/parse/analyze.blood:14
pub fn pat_bare_root(mut parts: &Vec<Part>, mut id: usize) -> usize {
    match (*parts)[id].clone() {
        Part::Capture { body: body, .. } => pat_bare_root(&(*parts), body),
        _ => id,
    }
}

// pkg/regex/parse/analyze.blood:23
pub fn pat_literal_scalar(mut s: &Set) -> Option<String> {
    let Some(c) = (literal_scalar(&(*s))) else {
        return None;
    };
    Some(std_text_from_scalar((c as u32)))
}

// pkg/regex/parse/analyze.blood:30
pub fn pat_literal_arm(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
) -> Option<String> {
    match (*parts)[id].clone() {
        Part::Sym { set: set } => pat_literal_scalar(&((*sets)[set])),
        Part::Capture { body: body, .. } => pat_literal_arm(&(*parts), &(*sets), body),
        Part::Series { kids: kids } => {
            if ((kids).len() == 0) {
                return None;
            };
            let mut out: String = "".to_owned();
            for k in 0..(kids).len() {
                match pat_literal_arm(&(*parts), &(*sets), (kids)[k]) {
                    Some(s) => out.push_str(&(s)),
                    None => return None,
                };
            }
            Some(out.to_owned())
        }
        _ => None,
    }
}

// pkg/regex/parse/analyze.blood:52
pub fn pat_literal_alts(mut parsed: &Parsed) -> Vec<String> {
    let mut root: usize = pat_bare_root(&((*parsed).parts), (*parsed).root);
    let mut out: Vec<String> = Vec::<String>::new();
    match ((*parsed).parts)[root].clone() {
        Part::Choice { kids: kids } => {
            if ((kids).len() < 2) {
                return out.clone();
            };
            for k in 0..(kids).len() {
                match pat_literal_arm(&((*parsed).parts), &((*parsed).sets), (kids)[k]) {
                    Some(s) => (out).push(s.to_owned()),
                    None => return Vec::<String>::new(),
                };
            }
        }
        _ => {
            if let Some(s) = (pat_literal_arm(&((*parsed).parts), &((*parsed).sets), root)) {
                (out).push(s.to_owned());
            }
        }
    };
    out.clone()
}

// pkg/regex/parse/analyze.blood:75
pub fn pat_required_non_ascii_atom(mut parsed: &Parsed) -> bool {
    let mut root: usize = pat_bare_root(&((*parsed).parts), (*parsed).root);
    let mut set_id: Option<usize> = match ((*parsed).parts)[root].clone() {
        Part::Sym { set: set } => Some(set),
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (min >= 1) && (max >= 1) {
                match ((*parsed).parts)[pat_bare_root(&((*parsed).parts), body)].clone() {
                    Part::Sym { set: set } => Some(set),
                    _ => None,
                }
            } else {
                None
            }
        }
        _ => None,
    };
    match set_id {
        None => false,
        Some(id) => {
            let mut s: Set = ((*parsed).sets)[id].clone();
            (((s.ranges).len() > 0) && (((s.ranges)[0]).lo >= 128))
        }
    }
}

// pkg/regex/parse/analyze.blood:104
pub fn pat_node_cost(mut parts: &Vec<Part>, mut id: usize) -> usize {
    match (*parts)[id].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => usize::MAX,
        Part::Nothing => 0,
        Part::Sym { .. }
        | Part::AtEnd
        | Part::AtStart
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::Not { .. }
        | Part::WordBound { .. } => 1,
        Part::Capture { body: body, .. } => pat_saturating_add(2, pat_node_cost(&(*parts), body)),
        Part::Series { kids: kids } => {
            let mut total: usize = 0;
            for k in 0..(kids).len() {
                total = pat_saturating_add(total, pat_node_cost(&(*parts), (kids)[k]));
            }
            total
        }
        Part::Choice { kids: kids } => {
            let mut total: usize = if ((kids).len() > 1) {
                ((kids).len() - 1)
            } else {
                0
            };
            for k in 0..(kids).len() {
                total = pat_saturating_add(total, pat_node_cost(&(*parts), (kids)[k]));
            }
            total
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: possessive,
            lazy: _,
        } => {
            if (max == 0) {
                return 0;
            };
            let mut bc: usize = pat_node_cost(&(*parts), body);
            let mut step: usize = if (bc == 0) { 1 } else { bc };
            if (max == usize::MAX) {
                let mut extra: usize = if possessive { 2 } else { 1 };
                pat_saturating_add(pat_saturating_mul(pat_saturating_add(min, 1), step), extra)
            } else {
                let mut req: usize = pat_saturating_mul(min, step);
                let mut opt: usize = pat_saturating_mul((max - min), pat_saturating_add(step, 1));
                let mut extra: usize = if possessive { 1 } else { 0 };
                pat_saturating_add(pat_saturating_add(req, opt), extra)
            }
        }
    }
}

// pkg/regex/parse/analyze.blood:137
pub fn part_can_match_nl(mut parts: &Vec<Part>, mut sets: &Vec<Set>, mut id: usize) -> bool {
    match (*parts)[id].clone() {
        Part::Sym { set: set } => pat_holds(&((*sets)[set]), 10),
        Part::Series { kids: kids } | Part::Choice { kids: kids } => {
            for k in 0..(kids).len() {
                if part_can_match_nl(&(*parts), &(*sets), (kids)[k]) {
                    return true;
                };
            }
            false
        }
        Part::Capture { body: body, .. } => part_can_match_nl(&(*parts), &(*sets), body),
        Part::Repeat {
            body: body,
            min: _,
            max: max,
            possessive: _,
            lazy: _,
        } => ((max > 0) && part_can_match_nl(&(*parts), &(*sets), body)),
        _ => false,
    }
}

// pkg/regex/parse/analyze.blood:149
#[derive(Clone, Debug, PartialEq)]
pub struct LeadEntry {
    pub text: String,
    pub open: bool,
}

// pkg/regex/parse/analyze.blood:150
pub fn lead_close(mut cur: &mut Vec<LeadEntry>) -> () {
    for item in (*cur).iter_mut() {
        (*item).open = false;
    }
}

// pkg/regex/parse/analyze.blood:151
pub fn lead_open(mut cur: &Vec<LeadEntry>) -> usize {
    let mut n: usize = 0;
    for i in 0..(*cur).len() {
        if ((*cur)[i]).open {
            n = (n + 1);
        };
    }
    n
}

// pkg/regex/parse/analyze.blood:153
pub fn lead_lits_walk(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut cur: &mut Vec<LeadEntry>,
    mut depth: usize,
) -> () {
    let mut open_cnt: usize = lead_open(&(*cur));
    if ((depth > PAT_DEPTH) || (open_cnt == 0)) {
        lead_close(&mut (*cur));
        return ();
    };
    match (*parts)[id].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => lead_close(&mut (*cur)),
        Part::Nothing
        | Part::AtStart
        | Part::LineStart { .. }
        | Part::WordBound { .. }
        | Part::Not { .. } => (),
        Part::AtEnd | Part::LineEnd { .. } => lead_close(&mut (*cur)),
        Part::Capture { body: body, .. } => {
            lead_lits_walk(&(*parts), &(*sets), body, &mut (*cur), (depth + 1))
        }
        Part::Sym { set: set } => {
            let Some(ch) = (pat_literal_scalar(&((*sets)[set]))) else {
                lead_close(&mut (*cur));
                return ();
            };
            for item in (*cur).iter_mut() {
                if (*item).open && (((*item).text.len() + ch.len()) <= LITERAL_LIMIT) {
                    (*item).text.push_str(&(ch));
                } else {
                    (*item).open = false;
                };
            }
        }
        Part::Series { kids: kids } => {
            for k in 0..(kids).len() {
                lead_lits_walk(&(*parts), &(*sets), (kids)[k], &mut (*cur), (depth + 1));
                if (lead_open(&(*cur)) == 0) {
                    return ();
                };
            }
        }
        Part::Choice { kids: kids } => {
            let mut n: usize = (kids).len();
            if (n <= 1) {
                if (n == 1) {
                    lead_lits_walk(&(*parts), &(*sets), (kids)[0], &mut (*cur), (depth + 1));
                };
                return ();
            };
            if (((n > 64) || (open_cnt > (64 / n)))
                || ((((*cur).len() - open_cnt) + (open_cnt * n)) > 64))
            {
                lead_close(&mut (*cur));
                return ();
            };
            let mut next: Vec<LeadEntry> =
                Vec::<LeadEntry>::with_capacity((((*cur).len() - open_cnt) + (open_cnt * n)));
            for i in 0..(*cur).len() {
                if !(((*cur)[i]).open) {
                    (next).push(LeadEntry {
                        text: (((*cur)[i]).text).to_owned(),
                        open: false,
                    });
                    continue;
                };
                for k in 0..n {
                    let mut sub: Vec<LeadEntry> = vec![LeadEntry {
                        text: (((*cur)[i]).text).to_owned(),
                        open: true,
                    }];
                    lead_lits_walk(&(*parts), &(*sets), (kids)[k], &mut (sub), (depth + 1));
                    if (((next).len() + (sub).len()) > 64) {
                        lead_close(&mut (*cur));
                        return ();
                    };
                    (next).reserve((sub).len());
                    for item in (sub).iter_mut() {
                        (next).push(LeadEntry {
                            text: std::mem::take(&mut ((*item).text)),
                            open: (*item).open,
                        });
                    }
                }
            }
            (*cur) = next.clone();
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (max == 0) {
                return ();
            };
            let mut reps: usize = if (min <= 64) { min } else { 64 };
            for _r in 0..reps {
                lead_lits_walk(&(*parts), &(*sets), body, &mut (*cur), (depth + 1));
                if (lead_open(&(*cur)) == 0) {
                    return ();
                };
            }
            if ((max > min) || (min > reps)) {
                lead_close(&mut (*cur));
            };
        }
    };
}

// pkg/regex/parse/analyze.blood:198
pub fn extract_lead_literals(mut parsed: &Parsed) -> Vec<String> {
    let mut cur: Vec<LeadEntry> = vec![LeadEntry {
        text: "".to_owned(),
        open: true,
    }];
    lead_lits_walk(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        &mut (cur),
        0,
    );
    let mut out: Vec<String> = Vec::<String>::with_capacity((cur).len());
    for item in (cur).iter_mut() {
        if ((*item).text.len() == 0) {
            return Vec::<String>::new();
        };
        (out).push(std::mem::take(&mut ((*item).text)));
    }
    out.clone()
}

// pkg/regex/parse/analyze.blood:206
pub const REQ_MAX_ARMS: usize = 8;

// pkg/regex/parse/analyze.blood:208
pub fn req_min_len(mut lits: &[RequiredLiteral]) -> usize {
    if (lits.len() == 0) {
        return 0;
    };
    let mut mn: usize = (((lits)[0]).text).len();
    for i in 1..lits.len() {
        if ((((lits)[i]).text).len() < mn) {
            mn = (((lits)[i]).text).len();
        };
    }
    mn
}

// pkg/regex/parse/analyze.blood:217
pub fn req_any_fold(mut lits: &[RequiredLiteral]) -> bool {
    for i in 0..lits.len() {
        if ((lits)[i]).fold {
            return true;
        };
    }
    false
}

// pkg/regex/parse/analyze.blood:222
pub const REQ_FREQ_CEIL: usize = 1200;

// pkg/regex/parse/analyze.blood:224
pub fn req_lit_min_freq(mut rl: &RequiredLiteral) -> usize {
    let mut best: usize = REQ_FREQ_CEIL;
    for i in 0..(*rl).text.len() {
        let mut b: u8 = ((*rl).text).as_bytes()[i];
        let mut lb: u8 = if (*rl).fold && (b >= b'A') && (b <= b'Z') {
            (b | 32u8)
        } else {
            b
        };
        let mut f: usize = entry_freq(lb, (*rl).fold);
        if (f < best) {
            best = f;
        };
    }
    best
}

// pkg/regex/parse/analyze.blood:235
pub fn req_score(mut lits: &[RequiredLiteral]) -> usize {
    let mut n: usize = lits.len();
    if (n == 0) {
        return 0;
    };
    let mut mn: usize = req_min_len(&(lits));
    if (mn == 0) {
        return 0;
    };
    let mut worst: usize = 0;
    for i in 0..n {
        let mut f: usize = req_lit_min_freq(&((lits)[i]));
        if (f > worst) {
            worst = f;
        };
    }
    let mut capped: usize = if (mn > 16) { 16 } else { mn };
    let mut trigram_bonus: usize = if (mn >= 3) { 100000 } else { 0 };
    let mut arm_score: usize = if (n <= REQ_MAX_ARMS) {
        (((REQ_MAX_ARMS + 1) - n) * 2000)
    } else {
        0
    };
    let mut rarity_bonus: usize = (REQ_FREQ_CEIL - worst);
    let mut exact_bonus: usize = if req_any_fold(&(lits)) { 0 } else { 50 };
    ((((trigram_bonus + arm_score) + rarity_bonus) + (capped * 15)) + exact_bonus)
}

// pkg/regex/parse/analyze.blood:253
pub fn req_pick_better(
    mut cur: Vec<RequiredLiteral>,
    mut cand: Vec<RequiredLiteral>,
) -> Vec<RequiredLiteral> {
    if (req_score(&((cand).as_slice())) > req_score(&((cur).as_slice()))) {
        cand.clone()
    } else {
        cur.clone()
    }
}

// pkg/regex/parse/analyze.blood:257
pub fn req_append_byte(mut cur: &mut Vec<RequiredLiteral>, mut b: u8, mut fold: bool) -> bool {
    if ((*cur).len() == 0) {
        return false;
    };
    for i in 0..(*cur).len() {
        if ((((*cur)[i]).text).len() >= LITERAL_LIMIT) {
            return false;
        };
    }
    let mut ch: String = std_text_from_scalar((b as u32));
    for item in (*cur).iter_mut() {
        (*item).text.push_str(&(ch));
        if fold {
            (*item).fold = true;
        };
    }
    true
}

// pkg/regex/parse/analyze.blood:270
pub fn req_dedup_push(mut dst: &mut Vec<RequiredLiteral>, mut item: RequiredLiteral) -> bool {
    for i in 0..(*dst).len() {
        if (((*dst)[i]).text == item.text) && (((*dst)[i]).fold == item.fold) {
            return true;
        };
    }
    if ((*dst).len() >= REQ_MAX_ARMS) {
        return false;
    };
    (*dst).push(item.clone());
    true
}

// pkg/regex/parse/analyze.blood:281
pub fn req_lits_walk(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
) -> Vec<RequiredLiteral> {
    if (depth > PAT_DEPTH) {
        return Vec::<RequiredLiteral>::new();
    };
    match (*parts)[id].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => Vec::<RequiredLiteral>::new(),
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::WordBound { .. }
        | Part::Not { .. } => Vec::<RequiredLiteral>::new(),
        Part::Capture { body: body, .. } => req_lits_walk(&(*parts), &(*sets), body, (depth + 1)),
        Part::Sym { set: set } => {
            let ExactByte {
                ok: ok,
                b: b,
                fold: fold,
            } = exact_ascii(&((*sets)[set]));
            if !(ok) {
                return Vec::<RequiredLiteral>::new();
            };
            vec![RequiredLiteral {
                text: std_text_from_scalar((b as u32)),
                fold: fold,
            }]
        }
        Part::Series { kids: kids } => {
            let mut best: Vec<RequiredLiteral> = Vec::<RequiredLiteral>::new();
            let mut run: Vec<RequiredLiteral> = vec![RequiredLiteral {
                text: "".to_owned(),
                fold: false,
            }];
            for k in 0..(kids).len() {
                let mut kid: usize = (kids)[k];
                match (*parts)[kid].clone() {
                    Part::Nothing
                    | Part::AtStart
                    | Part::LineStart { .. }
                    | Part::WordBound { .. }
                    | Part::Not { .. } => (),
                    Part::AtEnd | Part::LineEnd { .. } => {
                        best = req_pick_better(best.clone(), run.clone());
                        run = vec![RequiredLiteral {
                            text: "".to_owned(),
                            fold: false,
                        }];
                    }
                    Part::Sym { set: set } => {
                        let ExactByte {
                            ok: ok,
                            b: b,
                            fold: fold,
                        } = exact_ascii(&((*sets)[set]));
                        if ok && req_append_byte(&mut (run), b, fold) {
                            ();
                        } else {
                            best = req_pick_better(best.clone(), run.clone());
                            run = vec![RequiredLiteral {
                                text: "".to_owned(),
                                fold: false,
                            }];
                        };
                    }
                    Part::Repeat {
                        body: body,
                        min: min,
                        max: max,
                        possessive: _,
                        lazy: _,
                    } => {
                        let mut handled: bool = false;
                        if (min >= 1) && (max >= min) {
                            if let Part::Sym { set: set } = ((*parts)[body].clone()) {
                                let ExactByte {
                                    ok: ok,
                                    b: b,
                                    fold: fold,
                                } = exact_ascii(&((*sets)[set]));
                                if ok {
                                    let mut reps: usize = if (min <= LITERAL_LIMIT) {
                                        min
                                    } else {
                                        LITERAL_LIMIT
                                    };
                                    for _r in 0..reps {
                                        if !(req_append_byte(&mut (run), b, fold)) {
                                            break;
                                        };
                                    }
                                    if ((max > min) || (min > reps)) {
                                        best = req_pick_better(best.clone(), run.clone());
                                        run = vec![RequiredLiteral {
                                            text: "".to_owned(),
                                            fold: false,
                                        }];
                                    };
                                    handled = true;
                                };
                            };
                        };
                        if !(handled) {
                            best = req_pick_better(best.clone(), run.clone());
                            run = vec![RequiredLiteral {
                                text: "".to_owned(),
                                fold: false,
                            }];
                            if (min >= 1) && (max >= min) {
                                let mut sub: Vec<RequiredLiteral> =
                                    req_lits_walk(&(*parts), &(*sets), body, (depth + 1));
                                best = req_pick_better(best.clone(), sub.clone());
                            };
                        };
                    }
                    _ => {
                        let mut sub: Vec<RequiredLiteral> =
                            req_lits_walk(&(*parts), &(*sets), kid, (depth + 1));
                        let mut appended: bool = false;
                        if let Part::Capture { .. } = ((*parts)[kid].clone()) {
                            let mut bare: usize = pat_bare_root(&(*parts), kid);
                            if let Part::Sym { set: set } = ((*parts)[bare].clone()) {
                                let ExactByte {
                                    ok: ok,
                                    b: b,
                                    fold: fold,
                                } = exact_ascii(&((*sets)[set]));
                                if ok && req_append_byte(&mut (run), b, fold) {
                                    appended = true;
                                };
                            };
                        };
                        if !(appended) {
                            best = req_pick_better(best.clone(), run.clone());
                            best = req_pick_better(best.clone(), sub.clone());
                            run = vec![RequiredLiteral {
                                text: "".to_owned(),
                                fold: false,
                            }];
                        };
                    }
                };
            }
            req_pick_better(best.clone(), run.clone())
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return Vec::<RequiredLiteral>::new();
            };
            let mut out: Vec<RequiredLiteral> = Vec::<RequiredLiteral>::new();
            for k in 0..(kids).len() {
                let mut arm: Vec<RequiredLiteral> =
                    req_lits_walk(&(*parts), &(*sets), (kids)[k], (depth + 1));
                if (((arm).len() == 0) || (req_min_len(&((arm).as_slice())) == 0)) {
                    return Vec::<RequiredLiteral>::new();
                };
                for item in (arm).iter_mut() {
                    if !(req_dedup_push(
                        &mut (out),
                        RequiredLiteral {
                            text: std::mem::take(&mut ((*item).text)),
                            fold: (*item).fold,
                        },
                    )) {
                        return Vec::<RequiredLiteral>::new();
                    };
                }
            }
            out.clone()
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if ((min == 0) || (max == 0)) {
                return Vec::<RequiredLiteral>::new();
            };
            if let Part::Sym { set: set } = ((*parts)[body].clone()) {
                let ExactByte {
                    ok: ok,
                    b: b,
                    fold: fold,
                } = exact_ascii(&((*sets)[set]));
                if ok {
                    let mut reps: usize = if (min <= LITERAL_LIMIT) {
                        min
                    } else {
                        LITERAL_LIMIT
                    };
                    let mut s: String = "".to_owned();
                    let mut ch: String = std_text_from_scalar((b as u32));
                    for _r in 0..reps {
                        s.push_str(&(ch));
                    }
                    return vec![RequiredLiteral {
                        text: s.to_owned(),
                        fold: fold,
                    }];
                };
            };
            req_lits_walk(&(*parts), &(*sets), body, (depth + 1))
        }
    }
}

// pkg/regex/parse/analyze.blood:392
pub fn extract_required_literals(mut parsed: &Parsed) -> Vec<RequiredLiteral> {
    let mut raw: Vec<RequiredLiteral> =
        req_lits_walk(&((*parsed).parts), &((*parsed).sets), (*parsed).root, 0);
    if (((raw).len() == 0) || (req_min_len(&((raw).as_slice())) == 0)) {
        return Vec::<RequiredLiteral>::new();
    };
    raw.clone()
}

// pkg/regex/parse/analyze.blood:398
pub fn small_ascii_set(mut s: &Set, mut max_n: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::<u8>::new();
    for i in 0..((*s).ranges).len() {
        let mut r: Chars = ((*s).ranges)[i];
        if (r.lo >= r.hi) {
            continue;
        };
        if (r.hi > 128usize) {
            return Vec::<u8>::new();
        };
        if (((out).len() + (r.hi - r.lo)) > max_n) {
            return Vec::<u8>::new();
        };
        for v in r.lo..r.hi {
            if (v == 10usize) {
                return Vec::<u8>::new();
            };
            (out).push((v as u8));
        }
    }
    out.clone()
}

// pkg/regex/parse/analyze.blood:413
pub fn str_push_unique(mut dst: &mut Vec<String>, mut s: String, mut max_n: usize) -> bool {
    for i in 0..(*dst).len() {
        if ((*dst)[i] == s) {
            return true;
        };
    }
    if ((*dst).len() >= max_n) {
        return false;
    };
    (*dst).push(s.to_owned());
    true
}

// pkg/regex/parse/analyze.blood:422
pub fn arms_product(mut a: &[String], mut b: &[String], mut max_n: usize) -> Vec<String> {
    if ((((a.len() == 0usize) || (b.len() == 0usize)) || (a.len() > max_n))
        || (b.len() > (max_n / a.len())))
    {
        return Vec::<String>::new();
    };
    let mut out: Vec<String> = Vec::<String>::with_capacity((a.len() * b.len()));
    for i in 0..a.len() {
        for j in 0..b.len() {
            if ((((a)[i]).len() + ((b)[j]).len()) > LITERAL_LIMIT) {
                return Vec::<String>::new();
            };
            let mut joined: String = format!("{}{}", (a)[i], (b)[j]);
            if !(str_push_unique(&mut (out), joined.to_owned(), max_n)) {
                return Vec::<String>::new();
            };
        }
    }
    out.clone()
}

// pkg/regex/parse/analyze.blood:435
pub fn exact_ascii_arms(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut max_n: usize,
    mut depth: usize,
) -> Vec<String> {
    if ((depth > PAT_DEPTH) || (max_n == 0usize)) {
        return Vec::<String>::new();
    };
    match (*parts)[id].clone() {
        Part::Capture { body: body, .. } => {
            exact_ascii_arms(&(*parts), &(*sets), body, max_n, (depth + 1))
        }
        Part::Sym { set: set } => {
            let mut bs: Vec<u8> = small_ascii_set(&((*sets)[set]), max_n);
            let mut out: Vec<String> = Vec::<String>::with_capacity((bs).len());
            for i in 0..(bs).len() {
                (out).push(std_text_from_scalar(((bs)[i] as u32)));
            }
            out.clone()
        }
        Part::Series { kids: kids } => {
            if ((kids).len() == 0usize) {
                return Vec::<String>::new();
            };
            let mut acc: Vec<String> = vec!["".to_owned()];
            for k in 0..(kids).len() {
                let mut arms: Vec<String> =
                    exact_ascii_arms(&(*parts), &(*sets), (kids)[k], max_n, (depth + 1));
                if ((arms).len() == 0usize) {
                    return Vec::<String>::new();
                };
                acc = arms_product(&((acc).as_slice()), &((arms).as_slice()), max_n);
                if ((acc).len() == 0usize) {
                    return Vec::<String>::new();
                };
            }
            for i in 0..(acc).len() {
                if (((acc)[i]).len() == 0usize) {
                    return Vec::<String>::new();
                };
            }
            acc.clone()
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0usize) {
                return Vec::<String>::new();
            };
            let mut out: Vec<String> = Vec::<String>::new();
            for k in 0..(kids).len() {
                let mut arms: Vec<String> =
                    exact_ascii_arms(&(*parts), &(*sets), (kids)[k], max_n, (depth + 1));
                if (((arms).len() == 0usize) || ((arms).len() > max_n)) {
                    return Vec::<String>::new();
                };
                for item in (arms).iter_mut() {
                    if !(str_push_unique(&mut (out), std::mem::take(item), max_n)) {
                        return Vec::<String>::new();
                    };
                }
            }
            out.clone()
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (((min == 0usize) || (min != max)) || (min > 8usize)) {
                return Vec::<String>::new();
            };
            let mut unit: Vec<String> =
                exact_ascii_arms(&(*parts), &(*sets), body, max_n, (depth + 1));
            if ((unit).len() == 0usize) {
                return Vec::<String>::new();
            };
            if (min == 1usize) {
                return unit.clone();
            };
            let mut acc: Vec<String> =
                arms_product(&((unit).as_slice()), &((unit).as_slice()), max_n);
            if ((acc).len() == 0usize) {
                return Vec::<String>::new();
            };
            for _r in 2..min {
                acc = arms_product(&((acc).as_slice()), &((unit).as_slice()), max_n);
                if ((acc).len() == 0usize) {
                    return Vec::<String>::new();
                };
            }
            acc.clone()
        }
        _ => Vec::<String>::new(),
    }
}

// pkg/regex/parse/analyze.blood:488
pub fn flush_alt_run(mut run: &mut Vec<String>, mut out: &mut Vec<Vec<String>>) -> () {
    if ((*out).len() < 64usize) && ((*run).len() >= 2usize) && ((*run).len() <= REQ_MAX_ARMS) {
        let mut mn: usize = ((*run)[0]).len();
        for i in 1..(*run).len() {
            if (((*run)[i]).len() < mn) {
                mn = ((*run)[i]).len();
            };
        }
        if (mn >= 3usize) {
            (*out).push(std::mem::take(run));
        };
    };
    (*run) = vec!["".to_owned()];
}

// pkg/regex/parse/analyze.blood:503
pub fn collect_repeat_body_fallback(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut body: usize,
    mut depth: usize,
    mut run: &mut Vec<String>,
    mut out: &mut Vec<Vec<String>>,
) -> () {
    let mut arms: Vec<String> =
        exact_ascii_arms(&(*parts), &(*sets), body, REQ_MAX_ARMS, (depth + 1));
    let mut prod: Vec<String> =
        arms_product(&((*run).as_slice()), &((arms).as_slice()), REQ_MAX_ARMS);
    if ((prod).len() > 0usize) {
        (*run) = prod.clone();
        flush_alt_run(&mut (*run), &mut (*out));
    } else {
        flush_alt_run(&mut (*run), &mut (*out));
        if ((arms).len() > 0usize) {
            let mut tmp_run: Vec<String> = arms.clone();
            flush_alt_run(&mut (tmp_run), &mut (*out));
        } else {
            collect_required_alt_sets(&(*parts), &(*sets), body, (depth + 1), &mut (*out));
        };
    };
}

// pkg/regex/parse/analyze.blood:524
pub fn collect_repeat_node(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut node: usize,
    mut body: usize,
    mut min: usize,
    mut max: usize,
    mut depth: usize,
    mut run: &mut Vec<String>,
    mut out: &mut Vec<Vec<String>>,
) -> () {
    if ((min == 0usize) || (max < min)) {
        flush_alt_run(&mut (*run), &mut (*out));
    } else if (min == max) {
        let mut arms: Vec<String> =
            exact_ascii_arms(&(*parts), &(*sets), node, REQ_MAX_ARMS, (depth + 1));
        let mut prod: Vec<String> =
            arms_product(&((*run).as_slice()), &((arms).as_slice()), REQ_MAX_ARMS);
        if ((prod).len() > 0usize) {
            (*run) = prod.clone();
        } else if ((arms).len() > 0usize) {
            flush_alt_run(&mut (*run), &mut (*out));
            (*run) = arms.clone();
        } else {
            collect_repeat_body_fallback(
                &(*parts),
                &(*sets),
                body,
                depth,
                &mut (*run),
                &mut (*out),
            );
        };
    } else {
        collect_repeat_body_fallback(&(*parts), &(*sets), body, depth, &mut (*run), &mut (*out));
    };
}

// pkg/regex/parse/analyze.blood:546
pub fn collect_required_alt_sets(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
    mut out: &mut Vec<Vec<String>>,
) -> () {
    if ((depth > PAT_DEPTH) || ((*out).len() >= 64usize)) {
        return ();
    };
    match (*parts)[id].clone() {
        Part::Capture { body: body, .. } => {
            collect_required_alt_sets(&(*parts), &(*sets), body, (depth + 1), &mut (*out))
        }
        Part::Choice { .. } => {
            let mut arms: Vec<String> =
                exact_ascii_arms(&(*parts), &(*sets), id, REQ_MAX_ARMS, depth);
            if ((arms).len() >= 2usize) {
                flush_alt_run(&mut (arms), &mut (*out));
            };
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            let mut run: Vec<String> = vec!["".to_owned()];
            collect_repeat_node(
                &(*parts),
                &(*sets),
                id,
                body,
                min,
                max,
                depth,
                &mut (run),
                &mut (*out),
            );
            flush_alt_run(&mut (run), &mut (*out));
        }
        Part::Series { kids: kids } => {
            let mut run: Vec<String> = vec!["".to_owned()];
            for k in 0..(kids).len() {
                let mut kid: usize = (kids)[k];
                let mut bare: usize = pat_bare_root(&(*parts), kid);
                match (*parts)[bare].clone() {
                    Part::Nothing => (),
                    Part::Repeat {
                        body: body,
                        min: min,
                        max: max,
                        possessive: _,
                        lazy: _,
                    } => {
                        collect_repeat_node(
                            &(*parts),
                            &(*sets),
                            bare,
                            body,
                            min,
                            max,
                            depth,
                            &mut (run),
                            &mut (*out),
                        );
                    }
                    _ => {
                        let mut arms: Vec<String> =
                            exact_ascii_arms(&(*parts), &(*sets), bare, REQ_MAX_ARMS, (depth + 1));
                        if ((arms).len() > 0usize) {
                            let mut prod: Vec<String> = arms_product(
                                &((run).as_slice()),
                                &((arms).as_slice()),
                                REQ_MAX_ARMS,
                            );
                            if ((prod).len() > 0usize) {
                                run = prod.clone();
                            } else {
                                flush_alt_run(&mut (run), &mut (*out));
                                run = arms.clone();
                            };
                        } else {
                            flush_alt_run(&mut (run), &mut (*out));
                            collect_required_alt_sets(
                                &(*parts),
                                &(*sets),
                                bare,
                                (depth + 1),
                                &mut (*out),
                            );
                        };
                    }
                };
            }
            flush_alt_run(&mut (run), &mut (*out));
        }
        _ => (),
    };
}

// pkg/regex/parse/analyze.blood:592
pub fn extract_required_literal_sets(mut parsed: &Parsed) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = vec![];
    let mut whole: Vec<String> = exact_ascii_arms(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        REQ_MAX_ARMS,
        0,
    );
    if ((whole).len() >= 2usize) {
        flush_alt_run(&mut (whole), &mut (out));
        if ((out).len() > 0usize) {
            return out.clone();
        };
    };
    collect_required_alt_sets(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        0,
        &mut (out),
    );
    out.clone()
}

// pkg/regex/parse/analyze.blood:605
pub fn pat_always_zero(mut parts: &Vec<Part>, mut i: usize) -> bool {
    match (*parts)[i].clone() {
        Part::Sym { .. } => false,
        Part::Capture { body: body, .. } => pat_always_zero(&(*parts), body),
        Part::Series { kids: kids } | Part::Choice { kids: kids } => {
            for k in 0..(kids).len() {
                if !(pat_always_zero(&(*parts), (kids)[k])) {
                    return false;
                };
            }
            true
        }
        Part::Repeat {
            body: body,
            min: _,
            max: max,
            possessive: _,
            lazy: _,
        } => ((max == 0) || pat_always_zero(&(*parts), body)),
        _ => true,
    }
}

// pkg/regex/parse/analyze.blood:623
pub fn pat_front(mut parts: &Vec<Part>, mut i: usize, mut front: bool) -> bool {
    match (*parts)[i].clone() {
        Part::AtStart => front,
        Part::Series { kids: kids } => {
            let mut at_front: bool = front;
            for k in 0..(kids).len() {
                let mut kid: usize = (kids)[k];
                if !(pat_front(&(*parts), kid, at_front)) {
                    return false;
                };
                if at_front && !(pat_always_zero(&(*parts), kid)) {
                    at_front = false;
                };
            }
            true
        }
        Part::Choice { kids: kids } => {
            for k in 0..(kids).len() {
                if !(pat_front(&(*parts), (kids)[k], front)) {
                    return false;
                };
            }
            true
        }
        Part::Capture { body: body, .. } => pat_front(&(*parts), body, front),
        Part::Repeat {
            body: body,
            min: _,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (max == 0) {
                true
            } else if front && pat_always_zero(&(*parts), body) {
                pat_front(&(*parts), body, true)
            } else {
                pat_front(&(*parts), body, false)
            }
        }
        _ => true,
    }
}

// pkg/regex/parse/analyze.blood:657
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Front {
    None,
    All,
    Some,
}

// pkg/regex/parse/analyze.blood:667
pub fn pat_starting(mut parts: &Vec<Part>, mut i: usize) -> Front {
    match (*parts)[i].clone() {
        Part::AtStart => Front::All,
        Part::Capture { body: body, .. } => pat_starting(&(*parts), body),
        Part::Series { kids: kids } => {
            let mut saw_some: bool = false;
            for k in 0..(kids).len() {
                let mut kid: usize = (kids)[k];
                match pat_starting(&(*parts), kid) {
                    Front::All => return Front::All,
                    Front::Some => saw_some = true,
                    Front::None => (),
                };
                if !(pat_always_zero(&(*parts), kid)) {
                    break;
                };
            }
            if saw_some { Front::Some } else { Front::None }
        }
        Part::Choice { kids: kids } => {
            let mut all: bool = true;
            let mut any: bool = false;
            for k in 0..(kids).len() {
                match pat_starting(&(*parts), (kids)[k]) {
                    Front::All => any = true,
                    Front::Some => {
                        all = false;
                        any = true;
                    }
                    Front::None => all = false,
                };
            }
            if !(all) && any {
                Front::Some
            } else if ((kids).len() > 0) && all {
                Front::All
            } else {
                Front::None
            }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (max == 0) {
                Front::None
            } else {
                match pat_starting(&(*parts), body) {
                    Front::All => {
                        if (min > 0) {
                            Front::All
                        } else {
                            Front::Some
                        }
                    }
                    Front::Some => Front::Some,
                    Front::None => Front::None,
                }
            }
        }
        _ => Front::None,
    }
}
