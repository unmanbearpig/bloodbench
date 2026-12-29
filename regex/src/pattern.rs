// Ported from pkg/regex/pattern.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pattern.blood:24
#[derive(Clone, Debug, PartialEq)]
pub struct Compiled {
    pub table: Table,
    pub alphabet: Alphabet,
}

// pkg/regex/pattern.blood:31
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Piece {
    pub lo: usize,
    pub hi: usize,
    pub class: usize,
}

// pkg/regex/pattern.blood:39
pub fn pat_representatives(mut pieces: &Vec<Piece>, mut count: usize) -> String {
    let mut first: Vec<usize> = vec![0; count];
    let mut seen: Vec<usize> = vec![0; count];
    for i in 0..(*pieces).len() {
        let mut x: Piece = (*pieces)[i];
        if ((seen)[x.class] == 0) {
            (seen)[x.class] = 1;
            (first)[x.class] = if (x.lo >= 55296) && (x.lo < 57344) {
                57344
            } else {
                x.lo
            };
        };
    }
    let mut out: String = "".to_owned();
    for k in 0..count {
        (out).push_str(&(std_text_from_scalar(((first)[k] as u32))));
    }
    out.to_owned()
}

// pkg/regex/pattern.blood:55
pub fn pat_sig_words(mut atoms: usize) -> usize {
    if (atoms == 0) { 1 } else { ((atoms + 63) >> 6) }
}

// pkg/regex/pattern.blood:61
pub fn pat_partition(
    mut sets: &Vec<Set>,
    mut sig: &mut Vec<usize>,
    mut words: usize,
) -> Vec<Piece> {
    pat_partition_mode(&(*sets), &mut (*sig), words, false)
}

// pkg/regex/pattern.blood:66
pub fn pat_partition_mode(
    mut sets: &Vec<Set>,
    mut sig: &mut Vec<usize>,
    mut words: usize,
    mut keep_surrogates: bool,
) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::<Piece>::new();
    let mut out: Vec<Piece> = Vec::<Piece>::new();
    let mut split_stk: [usize; 64] = [usize::MAX; 64];
    let mut split_gen: [u32; 64] = [0u32; 64];
    let mut _gen: u32 = 0u32;
    (pieces).push(Piece {
        lo: 0,
        hi: PAT_SCALARS,
        class: 0,
    });
    for a in 0..(*sets).len() {
        let mut s: Set = (*sets)[a].clone();
        let mut word_idx: usize = (a >> 6);
        let mut bit: usize = (1usize << (a & 63));
        let mut n_classes: usize = ((*sig).len() / words);
        let mut use_stk: bool = (n_classes <= 64usize);
        _gen = (_gen).wrapping_add(1u32);
        if (_gen == 0u32) {
            split_gen = [0u32; 64];
            _gen = 1u32;
        };
        let mut split: Vec<usize> = if use_stk {
            Vec::<usize>::new()
        } else {
            vec![usize::MAX; n_classes]
        };
        (out).clear();
        {
            let mut ps: &[Piece] = (&(pieces)[0..(pieces).len()]);
            let mut rs: &[Chars] = (&(s.ranges)[0..(s.ranges).len()]);
            let mut r: usize = 0;
            for q in 0..ps.len() {
                let mut pc: Piece = (ps)[q];
                while (r < rs.len()) && (((rs)[r]).hi <= pc.lo) {
                    r = (r + 1);
                }
                let mut at: usize = pc.lo;
                {
                    loop {
                        if (at >= pc.hi) {
                            break;
                        };
                        if ((r >= rs.len()) || (((rs)[r]).lo >= pc.hi)) {
                            (out).push(Piece {
                                lo: at,
                                hi: pc.hi,
                                class: pc.class,
                            });
                            break;
                        };
                        let mut x: Chars = (rs)[r];
                        if (x.lo > at) {
                            let mut stop: usize = if (x.lo < pc.hi) { x.lo } else { pc.hi };
                            (out).push(Piece {
                                lo: at,
                                hi: stop,
                                class: pc.class,
                            });
                            at = stop;
                            if (at >= pc.hi) {
                                break;
                            };
                        };
                        let mut to: usize = if (x.hi < pc.hi) { x.hi } else { pc.hi };
                        let mut k: usize = if use_stk {
                            if ((split_gen)[pc.class] == _gen) {
                                (split_stk)[pc.class]
                            } else {
                                usize::MAX
                            }
                        } else {
                            (split)[pc.class]
                        };
                        if (k == usize::MAX) {
                            let mut base: usize = (pc.class * words);
                            let mut old: usize = (*sig)[(base + word_idx)];
                            if ((old & bit) != 0) {
                                k = pc.class;
                            } else {
                                k = n_classes;
                                for w in 0..words {
                                    let mut v: usize = (*sig)[(base + w)];
                                    (*sig).push(if (w == word_idx) { (v | bit) } else { v });
                                }
                                n_classes = (n_classes + 1);
                            };
                            if use_stk {
                                (split_gen)[pc.class] = _gen;
                                (split_stk)[pc.class] = k;
                            } else {
                                (split)[pc.class] = k;
                            };
                        };
                        (out).push(Piece {
                            lo: at,
                            hi: to,
                            class: k,
                        });
                        at = to;
                        if (at >= pc.hi) {
                            break;
                        };
                        if (x.hi <= at) {
                            r = (r + 1);
                        };
                        continue;
                    }
                };
            }
        };
        let mut tmp_p: Vec<Piece> = pieces.clone();
        pieces = out.clone();
        out = tmp_p.clone();
        if (n_classes >= PAT_CLASSES) {
            let mut joined: Vec<Piece> = if keep_surrogates {
                pieces.clone()
            } else {
                pat_coalesce_surrogates(pieces.clone())
            };
            pieces = pat_compact(&(joined), &mut (*sig), words);
            if (((*sig).len() / words) >= PAT_CLASSES) {
                break;
            };
        };
    }
    pieces.clone()
}

// pkg/regex/pattern.blood:149
pub fn pat_coalesce_surrogates(mut pieces: Vec<Piece>) -> Vec<Piece> {
    let mut sur_lo: usize = 55296;
    let mut sur_hi: usize = 57344;
    let mut sur_class: usize = 0;
    let mut found: bool = 'done: {
        for i in 0..(pieces).len() {
            let mut p: Piece = (pieces)[i];
            if (p.lo <= sur_hi) && (p.hi > sur_hi) {
                sur_class = p.class;
                break 'done true;
            };
        }
        { false }
    };
    if !(found) {
        return pieces.clone();
    };
    let mut out: Vec<Piece> = Vec::<Piece>::new();
    for i in 0..(pieces).len() {
        let mut p: Piece = (pieces)[i];
        if ((p.hi <= sur_lo) || (p.lo >= sur_hi)) {
            pat_push_piece(&mut (out), p.lo, p.hi, p.class);
            continue;
        };
        if (p.lo < sur_lo) {
            pat_push_piece(&mut (out), p.lo, sur_lo, p.class);
        };
        let mut mid_lo: usize = if (p.lo > sur_lo) { p.lo } else { sur_lo };
        let mut mid_hi: usize = if (p.hi < sur_hi) { p.hi } else { sur_hi };
        pat_push_piece(&mut (out), mid_lo, mid_hi, sur_class);
        if (p.hi > sur_hi) {
            pat_push_piece(&mut (out), sur_hi, p.hi, p.class);
        };
    }
    out.clone()
}

// pkg/regex/pattern.blood:175
pub fn pat_push_piece(
    mut out: &mut Vec<Piece>,
    mut lo: usize,
    mut hi: usize,
    mut class: usize,
) -> () {
    if (lo >= hi) {
        return ();
    };
    let mut n: usize = (*out).len();
    if (n > 0) && (((*out)[(n - 1)]).class == class) && (((*out)[(n - 1)]).hi == lo) {
        let mut last: Piece = (*out)[(n - 1)];
        (*out)[(n - 1)] = Piece {
            lo: last.lo,
            hi: hi,
            class: class,
        };
    } else {
        (*out).push(Piece {
            lo: lo,
            hi: hi,
            class: class,
        });
    };
}

// pkg/regex/pattern.blood:189
pub fn pat_compact(
    mut pieces: &Vec<Piece>,
    mut sig: &mut Vec<usize>,
    mut words: usize,
) -> Vec<Piece> {
    let mut map: Vec<usize> = vec![usize::MAX; ((*sig).len() / words)];
    let mut order: Vec<usize> = Vec::<usize>::new();
    let mut out: Vec<Piece> = Vec::<Piece>::new();
    for i in 0..(*pieces).len() {
        let mut x: Piece = (*pieces)[i];
        let mut k: usize = (map)[x.class];
        let mut id: usize = if (k == usize::MAX) {
            let mut fresh: usize = (order).len();
            (map)[x.class] = fresh;
            (order).push(x.class);
            fresh
        } else {
            k
        };
        (out).push(Piece {
            lo: x.lo,
            hi: x.hi,
            class: id,
        });
    }
    let mut next: Vec<usize> = Vec::<usize>::new();
    for i in 0..(order).len() {
        let mut base: usize = ((order)[i] * words);
        for w in 0..words {
            (next).push((*sig)[(base + w)]);
        }
    }
    (*sig) = next.clone();
    out.clone()
}

// pkg/regex/pattern.blood:218
pub fn pat_masks(mut sig: &Vec<usize>, mut words: usize, mut atoms: usize) -> Vec<usize> {
    let mut count: usize = ((*sig).len() / words);
    let mut masks: Vec<usize> = Vec::<usize>::new();
    for a in 0..atoms {
        let mut w: usize = (a >> 6);
        let mut bit: usize = (1usize << (a & 63));
        let mut mask: usize = 0;
        for k in 0..count {
            if (((*sig)[((k * words) + w)] & bit) != 0) {
                mask = (mask | (1usize << k));
            };
        }
        (masks).push(mask);
    }
    masks.clone()
}

// pkg/regex/pattern.blood:241
pub fn pat_alphabet_mode(mut pieces: &Vec<Piece>, mut raw_ill: bool) -> Alphabet {
    let mut a: Alphabet = pat_alphabet(&(*pieces));
    a.raw_ill = raw_ill;
    a.clone()
}

// pkg/regex/pattern.blood:247
pub fn pat_alphabet(mut pieces: &Vec<Piece>) -> Alphabet {
    let mut ascii: [u8; 128] = [0u8; 128];
    let mut q: usize = 0;
    for b in 0..128 {
        while ((q + 1) < (*pieces).len()) && (((*pieces)[q]).hi <= b) {
            q = (q + 1);
        }
        (ascii)[b] = (((*pieces)[q]).class as u8);
    }
    let mut wide: Option<u8> = pat_ascii_wide(&(*pieces));
    if let Some(k) = (wide) {
        return Alphabet {
            ascii: ascii,
            pages: Vec::<u16>::new(),
            cells: vec![k],
            raw_ill: false,
        };
    };
    pat_alphabet_pages(&(*pieces), ascii)
}

// pkg/regex/pattern.blood:262
pub fn pat_ascii_wide(mut pieces: &Vec<Piece>) -> Option<u8> {
    let mut wide: usize = usize::MAX;
    let mut same: bool = 'done: {
        for i in 0..(*pieces).len() {
            let mut x: Piece = (*pieces)[i];
            if (x.hi > 128) {
                if (wide == usize::MAX) {
                    wide = x.class;
                } else if (x.class != wide) {
                    break 'done false;
                };
            };
        }
        { true }
    };
    if !(same) {
        None
    } else if (wide == usize::MAX) {
        Some(0u8)
    } else {
        Some((wide as u8))
    }
}

// pkg/regex/pattern.blood:275
pub fn pat_alphabet_pages(mut pieces: &Vec<Piece>, mut ascii: [u8; 128]) -> Alphabet {
    let mut pages: Vec<u16> = Vec::<u16>::new();
    (pages).reserve(PAT_PAGES);
    let mut cells: Vec<u8> = Vec::<u8>::new();
    let mut keys: Vec<usize> = Vec::<usize>::new();
    let mut rows: Vec<usize> = Vec::<usize>::new();
    let mut firsts: Vec<usize> = Vec::<usize>::new();
    let mut uniform: [u16; 64] = [0xffffu16; 64];
    let mut cap: usize = 512;
    let mut index: Vec<usize> = vec![0; cap];
    let mut at: usize = 0;
    let mut plen: usize = (*pieces).len();
    let mut page: usize = 0;
    while (page < PAT_PAGES) {
        while ((at + 1) < plen) && (((*pieces)[at]).hi <= (page * PAT_PAGE)) {
            at = (at + 1);
        }
        let mut cur_p: Piece = (*pieces)[at];
        let mut page_hi: usize = ((page + 1) * PAT_PAGE);
        if (cur_p.hi >= page_hi) && (cur_p.class < 64) {
            let mut cls: usize = cur_p.class;
            let mut uid: u16 = (uniform)[cls];
            if (uid == 0xffffu16) {
                let mut fresh: usize = (keys).len();
                (keys).push(0);
                (rows).push(page);
                (firsts).push(at);
                let mut kb: u8 = (cls as u8);
                for _c in 0..PAT_PAGE {
                    (cells).push(kb);
                }
                uid = (fresh as u16);
                (uniform)[cls] = uid;
            };
            let mut end_page: usize = (cur_p.hi / PAT_PAGE);
            if (end_page > PAT_PAGES) {
                end_page = PAT_PAGES;
            };
            while (page < end_page) {
                (pages).push(uid);
                page = (page + 1);
            }
            continue;
        };
        let mut h: usize = pat_page_hash(&(*pieces), at, page);
        if (((keys).len() * 2) >= cap) {
            cap = (cap * 2);
            index = vec![0; cap];
            let mut rmask: usize = (cap - 1);
            for j in 0..(keys).len() {
                let mut rs: usize = ((keys)[j] & rmask);
                while ((index)[rs] != 0) {
                    rs = ((rs + 1) & rmask);
                }
                (index)[rs] = (j + 1);
            }
        };
        let mut mask: usize = (cap - 1);
        let mut slot: usize = (h & mask);
        let mut id: usize = {
            loop {
                let mut entry: usize = (index)[slot];
                if (entry == 0) {
                    let mut fresh: usize = (keys).len();
                    (keys).push(h);
                    (rows).push(page);
                    (firsts).push(at);
                    pat_page_out(&mut (cells), &(*pieces), at, page);
                    (index)[slot] = (fresh + 1);
                    break fresh;
                };
                let mut i: usize = (entry - 1);
                if ((keys)[i] == h) && pat_page_same(&(*pieces), (rows)[i], page, (firsts)[i], at) {
                    break i;
                };
                slot = ((slot + 1) & mask);
            }
        };
        (pages).push((id as u16));
        page = (page + 1);
    }
    Alphabet {
        ascii: ascii,
        pages: pages.clone(),
        cells: cells.clone(),
        raw_ill: false,
    }
}

// pkg/regex/pattern.blood:350
pub fn pat_page_piece(mut pieces: &Vec<Piece>, mut at: usize, mut page: usize) -> usize {
    let mut c: usize = (page * PAT_PAGE);
    let mut i: usize = at;
    while ((i + 1) < (*pieces).len()) && (((*pieces)[i]).hi <= c) {
        i = (i + 1);
    }
    i
}

// pkg/regex/pattern.blood:358
pub fn pat_page_hash(mut pieces: &Vec<Piece>, mut at: usize, mut page: usize) -> usize {
    let mut h: usize = FNV_BASIS;
    let mut hi: usize = ((page + 1) * PAT_PAGE);
    let mut c: usize = (page * PAT_PAGE);
    let mut i: usize = pat_page_piece(&(*pieces), at, page);
    {
        loop {
            if (c >= hi) {
                break h;
            };
            let mut p: Piece = (*pieces)[i];
            let mut stop: usize = if (p.hi < hi) { p.hi } else { hi };
            h = (h ^ (stop - c)).wrapping_mul(FNV_PRIME);
            h = (h ^ p.class).wrapping_mul(FNV_PRIME);
            c = stop;
            if ((i + 1) < (*pieces).len()) {
                i = (i + 1);
            };
            continue;
        }
    }
}

// pkg/regex/pattern.blood:377
pub fn pat_page_same(
    mut pieces: &Vec<Piece>,
    mut a: usize,
    mut b: usize,
    mut from_a: usize,
    mut from_b: usize,
) -> bool {
    let mut same: bool = true;
    let mut ahi: usize = ((a + 1) * PAT_PAGE);
    let mut bhi: usize = ((b + 1) * PAT_PAGE);
    let mut ca: usize = (a * PAT_PAGE);
    let mut cb: usize = (b * PAT_PAGE);
    let mut ai: usize = from_a;
    let mut bi: usize = from_b;
    {
        loop {
            if ((ca >= ahi) || (cb >= bhi)) {
                same = ((ca >= ahi) && (cb >= bhi));
                break;
            };
            let mut pa: Piece = (*pieces)[ai];
            let mut pb: Piece = (*pieces)[bi];
            let mut astop: usize = if (pa.hi < ahi) { pa.hi } else { ahi };
            let mut bstop: usize = if (pb.hi < bhi) { pb.hi } else { bhi };
            if (((astop - ca) != (bstop - cb)) || (pa.class != pb.class)) {
                same = false;
                break;
            };
            ca = astop;
            cb = bstop;
            if ((ai + 1) < (*pieces).len()) {
                ai = (ai + 1);
            };
            if ((bi + 1) < (*pieces).len()) {
                bi = (bi + 1);
            };
            continue;
        }
    };
    same
}

// pkg/regex/pattern.blood:408
pub fn pat_page_out(
    mut cells: &mut Vec<u8>,
    mut pieces: &Vec<Piece>,
    mut at: usize,
    mut page: usize,
) -> () {
    let mut hi: usize = ((page + 1) * PAT_PAGE);
    let mut c: usize = (page * PAT_PAGE);
    let mut ps: &[Piece] = (&(*pieces)[0..(*pieces).len()]);
    let mut i: usize = pat_page_piece(&(*pieces), at, page);
    (*cells).reserve(PAT_PAGE);
    while (c < hi) {
        let mut p: Piece = (ps)[i];
        let mut stop: usize = if (p.hi < hi) { p.hi } else { hi };
        let mut k: u8 = (p.class as u8);
        let mut n: usize = (stop - c);
        for _ in 0..n {
            (*cells).push(k);
        }
        c = stop;
        if ((i + 1) < ps.len()) {
            i = (i + 1);
        };
    }
}

// pkg/regex/pattern.blood:427
pub fn scanner(mut c: &Compiled) -> Scanner {
    reader(&((*c).table), &((*c).alphabet))
}

// pkg/regex/pattern.blood:431
pub fn pat_saturating_add(mut a: usize, mut b: usize) -> usize {
    std_u64_saturating_add(a, b)
}

// pkg/regex/pattern.blood:436
pub fn pat_saturating_mul(mut a: usize, mut b: usize) -> usize {
    std_u64_saturating_mul(a, b)
}

// pkg/regex/pattern.blood:443
pub fn pat_least(mut parts: &Vec<Part>, mut i: usize) -> usize {
    match (*parts)[i].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => 0,
        Part::Nothing => 0,
        Part::Sym { set: _ } => 1,
        Part::AtEnd => 0,
        Part::AtStart => 0,
        Part::LineStart { .. } => 0,
        Part::LineEnd { .. } => 0,
        Part::Capture { body: body, .. } => pat_least(&(*parts), body),
        Part::Not { set: _, unicode: _ } => 0,
        Part::WordBound { set: _, kind: _ } => 0,
        Part::Series { kids: kids } => {
            let mut total: usize = 0;
            for k in 0..(kids).len() {
                total = pat_saturating_add(total, pat_least(&(*parts), (kids)[k]));
            }
            total
        }
        Part::Choice { kids: kids } => {
            let mut least: usize = usize::MAX;
            for k in 0..(kids).len() {
                let mut n: usize = pat_least(&(*parts), (kids)[k]);
                if (n < least) {
                    least = n;
                };
            }
            least
        }
        Part::Repeat {
            body: body,
            min: min,
            max: _,
            possessive: _,
            lazy: _,
        } => pat_saturating_mul(min, pat_least(&(*parts), body)),
    }
}

// pkg/regex/pattern.blood:476
pub fn close_repeat_lazy(mut n: &mut Nfa, mut r: Repeat, mut body: usize) -> usize {
    if ((*n).over || (r.head >= ((*n).nodes).len())) {
        return r.head;
    };
    ((*n).nodes)[r.head] = Node::Fork {
        first: r.exit,
        second: body,
    };
    r.head
}

// pkg/regex/pattern.blood:491
pub fn pat_strict_not(mut parsed: &Parsed) -> bool {
    (!((*parsed).raw_bytes) && !((*parsed).raw_ill))
}

// pkg/regex/pattern.blood:495
pub fn pat_lower(
    mut n: &mut Nfa,
    mut parts: &Vec<Part>,
    mut i: usize,
    mut masks: &Vec<usize>,
    mut eof: usize,
    mut all: usize,
    mut strict_not: bool,
    mut to: usize,
) -> usize {
    if (*n).over {
        return to;
    };
    match (*parts)[i].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => {
            (*n).over = true;
            to
        }
        Part::Nothing => to,
        Part::Sym { set: set } => take(&mut (*n), (*masks)[set], to),
        Part::AtEnd => ahead(&mut (*n), eof, to),
        Part::AtStart => to,
        Part::LineStart { .. } => to,
        Part::LineEnd { .. } => to,
        Part::Capture { body: body, .. } => pat_lower(
            &mut (*n),
            &(*parts),
            body,
            &(*masks),
            eof,
            all,
            strict_not,
            to,
        ),
        Part::Not {
            set: set,
            unicode: unicode,
        } => {
            let mut nm: usize = ((*masks)[set] ^ all);
            if (!(strict_not && unicode) || (nm == all)) {
                ahead_inv(&mut (*n), nm, to)
            } else {
                ahead(&mut (*n), nm, to)
            }
        }
        Part::WordBound { set: _, kind: _ } => to,
        Part::Series { kids: kids } => {
            let mut p: usize = to;
            for k in 0..(kids).len() {
                p = pat_lower(
                    &mut (*n),
                    &(*parts),
                    (kids)[(((kids).len() - 1) - k)],
                    &(*masks),
                    eof,
                    all,
                    strict_not,
                    p,
                );
            }
            p
        }
        Part::Choice { kids: kids } => {
            let mut p: usize = pat_lower(
                &mut (*n),
                &(*parts),
                (kids)[((kids).len() - 1)],
                &(*masks),
                eof,
                all,
                strict_not,
                to,
            );
            for k in 0..((kids).len() - 1) {
                let mut j: usize = (((kids).len() - 2) - k);
                let mut first: usize = pat_lower(
                    &mut (*n),
                    &(*parts),
                    (kids)[j],
                    &(*masks),
                    eof,
                    all,
                    strict_not,
                    to,
                );
                p = alt(&mut (*n), first, p);
            }
            p
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: is_possessive,
            lazy: lazy,
        } => {
            let mut mask: usize = 0;
            if is_possessive {
                match (*parts)[body].clone() {
                    Part::Sym { set: set } => mask = (*masks)[set],
                    _ => mask = 0,
                };
            };
            if (mask != 0) {
                possessive(&mut (*n), mask, min, max, to)
            } else if (max == usize::MAX) {
                let mut q: usize = match (*parts)[body].clone() {
                    Part::Sym { set: set } => star_shared(&mut (*n), (*masks)[set], to, lazy),
                    _ => {
                        let mut r: Repeat = open_repeat(&mut (*n), to);
                        let mut inner: usize = pat_lower(
                            &mut (*n),
                            &(*parts),
                            body,
                            &(*masks),
                            eof,
                            all,
                            strict_not,
                            r.head,
                        );
                        if lazy {
                            close_repeat_lazy(&mut (*n), r, inner)
                        } else {
                            close_repeat(&mut (*n), r, inner)
                        }
                    }
                };
                for _k in 0..min {
                    q = pat_lower(
                        &mut (*n),
                        &(*parts),
                        body,
                        &(*masks),
                        eof,
                        all,
                        strict_not,
                        q,
                    );
                }
                q
            } else if (max == 0) {
                to
            } else {
                let mut p: usize = to;
                for _k in 0..(max - min) {
                    let mut step: usize = pat_lower(
                        &mut (*n),
                        &(*parts),
                        body,
                        &(*masks),
                        eof,
                        all,
                        strict_not,
                        p,
                    );
                    p = if lazy {
                        alt(&mut (*n), to, step)
                    } else {
                        alt(&mut (*n), step, to)
                    };
                }
                let mut q: usize = p;
                for _k in 0..min {
                    q = pat_lower(
                        &mut (*n),
                        &(*parts),
                        body,
                        &(*masks),
                        eof,
                        all,
                        strict_not,
                        q,
                    );
                }
                q
            }
        }
    }
}

// pkg/regex/pattern.blood:565
pub const WB_NONE: usize = usize::MAX;

// pkg/regex/pattern.blood:566
pub const WB_MIXED: usize = (usize::MAX - 1);

// pkg/regex/pattern.blood:570
pub fn wb_unicode(mut s: &Set) -> bool {
    ((((*s).ranges).len() > 0) && ((((*s).ranges)[(((*s).ranges).len() - 1)]).hi > 128))
}

// pkg/regex/pattern.blood:574
pub fn pat_start_half_unicode(mut parts: &Vec<Part>, mut sets: &Vec<Set>) -> bool {
    for i in 0..(*parts).len() {
        if let Part::WordBound {
            set: set,
            kind: kind,
        } = ((*parts)[i].clone())
        {
            if let WordBoundKind::StartHalf = (kind) {
                let mut s: Set = (*sets)[set].clone();
                if wb_unicode(&(s)) {
                    return true;
                };
            };
        };
    }
    false
}

// pkg/regex/pattern.blood:586
pub fn pat_wb_set(mut parts: &Vec<Part>) -> usize {
    let mut found: usize = WB_NONE;
    for i in 0..(*parts).len() {
        if let Part::WordBound { set: set, kind: _ } = ((*parts)[i].clone()) {
            if (found == WB_NONE) {
                found = set;
            } else if (found != set) {
                return WB_MIXED;
            };
        };
    }
    found
}

// pkg/regex/pattern.blood:598
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LanePair {
    pub nw: usize,
    pub w: usize,
}

// pkg/regex/pattern.blood:602
pub fn pat_lower_wb(
    mut n: &mut Nfa,
    mut parts: &Vec<Part>,
    mut i: usize,
    mut masks: &Vec<usize>,
    mut word_mask: usize,
    mut word_uni: bool,
    mut eof: usize,
    mut all: usize,
    mut strict_not: bool,
    mut to: LanePair,
) -> LanePair {
    if (*n).over {
        return to;
    };
    let mut nw_mask: usize = (all ^ word_mask);
    match (*parts)[i].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => {
            (*n).over = true;
            to
        }
        Part::Nothing => to,
        Part::AtStart => to,
        Part::LineStart { .. } => to,
        Part::LineEnd { .. } => to,
        Part::Capture { body: body, .. } => pat_lower_wb(
            &mut (*n),
            &(*parts),
            body,
            &(*masks),
            word_mask,
            word_uni,
            eof,
            all,
            strict_not,
            to,
        ),
        Part::AtEnd => LanePair {
            nw: ahead(&mut (*n), eof, to.nw),
            w: ahead(&mut (*n), eof, to.w),
        },
        Part::Not {
            set: set,
            unicode: unicode,
        } => {
            let mut nm: usize = ((*masks)[set] ^ all);
            if (!(strict_not && unicode) || (nm == all)) {
                LanePair {
                    nw: ahead_inv(&mut (*n), nm, to.nw),
                    w: ahead_inv(&mut (*n), nm, to.w),
                }
            } else {
                LanePair {
                    nw: ahead(&mut (*n), nm, to.nw),
                    w: ahead(&mut (*n), nm, to.w),
                }
            }
        }
        Part::WordBound { set: _, kind: kind } => match kind {
            WordBoundKind::Boundary => LanePair {
                nw: ahead(&mut (*n), word_mask, to.nw),
                w: ahead_inv(&mut (*n), nw_mask, to.w),
            },
            WordBoundKind::NotBoundary => {
                if word_uni {
                    LanePair {
                        nw: ahead(&mut (*n), nw_mask, to.nw),
                        w: ahead(&mut (*n), word_mask, to.w),
                    }
                } else {
                    LanePair {
                        nw: ahead_inv(&mut (*n), nw_mask, to.nw),
                        w: ahead(&mut (*n), word_mask, to.w),
                    }
                }
            }
            WordBoundKind::Start => LanePair {
                nw: ahead(&mut (*n), word_mask, to.nw),
                w: ahead(&mut (*n), 0, to.w),
            },
            WordBoundKind::End => LanePair {
                nw: ahead(&mut (*n), 0, to.nw),
                w: ahead_inv(&mut (*n), nw_mask, to.w),
            },
            WordBoundKind::StartHalf => LanePair {
                nw: to.nw,
                w: ahead(&mut (*n), 0, to.w),
            },
            WordBoundKind::EndHalf => {
                if word_uni {
                    LanePair {
                        nw: ahead(&mut (*n), nw_mask, to.nw),
                        w: ahead(&mut (*n), nw_mask, to.w),
                    }
                } else {
                    LanePair {
                        nw: ahead_inv(&mut (*n), nw_mask, to.nw),
                        w: ahead_inv(&mut (*n), nw_mask, to.w),
                    }
                }
            }
        },
        Part::Sym { set: set } => {
            let mut sm: usize = (*masks)[set];
            let mut wm: usize = (sm & word_mask);
            let mut nm: usize = (sm & nw_mask);
            let mut p: usize = if (wm != 0) && (nm != 0) {
                let mut tw: usize = take(&mut (*n), wm, to.w);
                let mut tn: usize = take(&mut (*n), nm, to.nw);
                alt(&mut (*n), tw, tn)
            } else if (wm != 0) {
                take(&mut (*n), wm, to.w)
            } else {
                take(&mut (*n), nm, to.nw)
            };
            LanePair { nw: p, w: p }
        }
        Part::Series { kids: kids } => {
            let mut p: LanePair = to;
            for k in 0..(kids).len() {
                p = pat_lower_wb(
                    &mut (*n),
                    &(*parts),
                    (kids)[(((kids).len() - 1) - k)],
                    &(*masks),
                    word_mask,
                    word_uni,
                    eof,
                    all,
                    strict_not,
                    p,
                );
            }
            p
        }
        Part::Choice { kids: kids } => {
            let mut p: LanePair = pat_lower_wb(
                &mut (*n),
                &(*parts),
                (kids)[((kids).len() - 1)],
                &(*masks),
                word_mask,
                word_uni,
                eof,
                all,
                strict_not,
                to,
            );
            for k in 0..((kids).len() - 1) {
                let mut f: LanePair = pat_lower_wb(
                    &mut (*n),
                    &(*parts),
                    (kids)[(((kids).len() - 2) - k)],
                    &(*masks),
                    word_mask,
                    word_uni,
                    eof,
                    all,
                    strict_not,
                    to,
                );
                p = LanePair {
                    nw: alt(&mut (*n), f.nw, p.nw),
                    w: alt(&mut (*n), f.w, p.w),
                };
            }
            p
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: is_pos,
            lazy: lazy,
        } => {
            let mut pm: usize = 0;
            if is_pos {
                if let Part::Sym { set: set } = ((*parts)[body].clone()) {
                    pm = (*masks)[set];
                };
            };
            let mut ex: LanePair = if (pm != 0) {
                LanePair {
                    nw: ahead_inv(&mut (*n), (pm ^ all), to.nw),
                    w: ahead_inv(&mut (*n), (pm ^ all), to.w),
                }
            } else {
                to
            };
            if (max == usize::MAX) {
                let mut r0: Repeat = open_repeat(&mut (*n), ex.nw);
                let mut r1: Repeat = open_repeat(&mut (*n), ex.w);
                let mut inner: LanePair = pat_lower_wb(
                    &mut (*n),
                    &(*parts),
                    body,
                    &(*masks),
                    word_mask,
                    word_uni,
                    eof,
                    all,
                    strict_not,
                    LanePair {
                        nw: r0.head,
                        w: r1.head,
                    },
                );
                let mut q: LanePair = if lazy {
                    LanePair {
                        nw: close_repeat_lazy(&mut (*n), r0, inner.nw),
                        w: close_repeat_lazy(&mut (*n), r1, inner.w),
                    }
                } else {
                    LanePair {
                        nw: close_repeat(&mut (*n), r0, inner.nw),
                        w: close_repeat(&mut (*n), r1, inner.w),
                    }
                };
                for _k in 0..min {
                    q = pat_lower_wb(
                        &mut (*n),
                        &(*parts),
                        body,
                        &(*masks),
                        word_mask,
                        word_uni,
                        eof,
                        all,
                        strict_not,
                        q,
                    );
                }
                q
            } else if (max == 0) {
                to
            } else {
                let mut p: LanePair = to;
                for _k in 0..(max - min) {
                    let mut step: LanePair = pat_lower_wb(
                        &mut (*n),
                        &(*parts),
                        body,
                        &(*masks),
                        word_mask,
                        word_uni,
                        eof,
                        all,
                        strict_not,
                        p,
                    );
                    p = if lazy {
                        LanePair {
                            nw: alt(&mut (*n), ex.nw, step.nw),
                            w: alt(&mut (*n), ex.w, step.w),
                        }
                    } else {
                        LanePair {
                            nw: alt(&mut (*n), step.nw, ex.nw),
                            w: alt(&mut (*n), step.w, ex.w),
                        }
                    };
                }
                let mut q: LanePair = p;
                for _k in 0..min {
                    q = pat_lower_wb(
                        &mut (*n),
                        &(*parts),
                        body,
                        &(*masks),
                        word_mask,
                        word_uni,
                        eof,
                        all,
                        strict_not,
                        q,
                    );
                }
                q
            }
        }
    }
}

// pkg/regex/pattern.blood:718
pub fn pattern(mut text: &str, mut u: &Unicode) -> Result<Compiled, Refused> {
    Ok({ (pattern_from_parsed(&(text), &((parse(&(text), &(*u)))?)))? })
}

// pkg/regex/pattern.blood:727
pub fn pattern_unicode(mut text: &str) -> Result<Compiled, Refused> {
    Ok({ (pattern_from_parsed(&(text), &((parse_unicode(&(text)))?)))? })
}

// pkg/regex/pattern.blood:731
pub fn pattern_from_parsed(mut text: &str, mut parsed: &Parsed) -> Result<Compiled, Refused> {
    Ok({
        if (((*parsed).anchored || (*parsed).mixed_anchor) || (*parsed).has_multiline) {
            return Err(Refused {
                from: 0,
                to: (*text).len(),
                why: "a splitter reads pieces, so `^` has no line to anchor to".to_owned(),
            });
        };
        if (pat_wb_set(&((*parsed).parts)) != WB_NONE) {
            return Err(Refused {
                from: 0,
                to: (*text).len(),
                why: "a splitter reads pieces, so `\\b`/`\\B` is not supported".to_owned(),
            });
        };
        if (pat_least(&((*parsed).parts), (*parsed).root) == 0) {
            return Err(Refused {
                from: 0,
                to: (*text).len(),
                why: "a split pattern must consume at least one symbol".to_owned(),
            });
        };
        let mut words: usize = pat_sig_words(((*parsed).sets).len());
        let mut sig: Vec<usize> = vec![0; words];
        let mut split: Vec<Piece> = pat_partition(&((*parsed).sets), &mut (sig), words);
        let mut joined: Vec<Piece> = pat_coalesce_surrogates(split.clone());
        let mut pieces: Vec<Piece> = pat_compact(&(joined), &mut (sig), words);
        let mut count: usize = ((sig).len() / words);
        if ((count + 1) > PAT_CLASSES) {
            return Err(Refused {
                from: 0,
                to: (*text).len(),
                why: "the pattern names more classes than one mask holds".to_owned(),
            });
        };
        let mut masks: Vec<usize> = pat_masks(&(sig), words, ((*parsed).sets).len());
        let mut all: usize = if ((count + 1) >= 64) {
            usize::MAX
        } else {
            ((1 << (count + 1)) - 1)
        };
        let mut eof: usize = (1 << count);
        let mut reps: String = pat_representatives(&(pieces), count);
        let mut alphabet: Alphabet = pat_alphabet(&(pieces));
        let mut n: Nfa = nfa();
        let mut end: usize = accept(&mut (n));
        let mut start: usize = pat_lower(
            &mut (n),
            &((*parsed).parts),
            (*parsed).root,
            &(masks),
            eof,
            all,
            pat_strict_not(&(*parsed)),
            end,
        );
        match compile(&(n), start, &(reps)) {
            Build::Ready { table: table } => Compiled {
                table: table.clone(),
                alphabet: alphabet.clone(),
            },
            Build::Refused { reason: reason } => {
                return Err(Refused {
                    from: 0,
                    to: (*text).len(),
                    why: reason.to_owned(),
                });
            }
        }
    })
}
