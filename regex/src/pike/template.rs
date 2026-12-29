// Ported from pkg/regex/pike/template.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pike/template.blood:6
#[inline]
pub fn tpl_is_ident(mut b: u8) -> bool {
    (((((b >= b'0') && (b <= b'9')) || ((b >= b'A') && (b <= b'Z')))
        || ((b >= b'a') && (b <= b'z')))
        || (b == b'_'))
}

// pkg/regex/pike/template.blood:12
pub fn tpl_braced_end(mut d: &[u8], mut start: usize) -> usize {
    let mut end = start;
    while (end < (d).len()) {
        let mut b = (d)[end];
        if (b < 128) && !(tpl_is_ident(b)) && (b != b'.') && (b != b'[') && (b != b']') {
            break;
        };
        end += 1;
    }
    end
}

// pkg/regex/pike/template.blood:23
pub fn tpl_parse_index(mut s: &str) -> Option<usize> {
    if ((*s).len() == 0) {
        return None;
    };
    let mut val: usize = 0;
    for i in 0..(*s).len() {
        let mut b: u8 = (s).as_bytes()[i];
        if ((b < b'0') || (b > b'9')) {
            return None;
        };
        let mut d: usize = ((b - 48u8) as usize);
        if (val > ((usize::MAX - d) / 10)) {
            return None;
        };
        val = ((val * 10) + d);
    }
    Some(val)
}

// pkg/regex/pike/template.blood:36
pub fn tpl_push_ref(
    mut out: &mut Bytes,
    mut key: &str,
    mut hay: &[u8],
    mut caps: &Captures,
    mut name_map: &mut HashMap<String, usize>,
    mut name_map_ready: &mut bool,
) -> () {
    let mut hit: Option<Span> = match tpl_parse_index(&(key)) {
        Some(idx) => Captures_get(&(*caps), idx),
        None => {
            if (((*caps).names).len() > 16usize) {
                if !(*name_map_ready) {
                    for i in 0..((*caps).names).len() {
                        let mut nm: String = ((*caps).names)[i].clone();
                        if (nm.len() > 0usize)
                            && let None = ((*name_map).get::<str>(&(nm)).cloned())
                        {
                            (*name_map).insert((nm).to_owned(), (i + 1usize));
                        };
                    }
                    (*name_map_ready) = true;
                };
                match (*name_map).get::<str>(&(key)).cloned() {
                    Some(idx) => Captures_get(&(*caps), idx),
                    None => None,
                }
            } else {
                Captures_name(&(*caps), &(key))
            }
        }
    };
    if let Some(sp) = (hit) {
        if (sp.hi <= hay.len()) {
            (*out).extend_from_slice(&(&(hay)[sp.lo..sp.hi]));
        };
    };
}

// pkg/regex/pike/template.blood:71
pub fn expand_template(mut tpl: &str, mut hay: &[u8], mut caps: &Captures) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity((*tpl).len());
    expand_template_into(&(tpl), hay, &(*caps), &mut (out));
    out.clone()
}

// pkg/regex/pike/template.blood:79
pub fn expand_template_into(
    mut tpl: &str,
    mut hay: &[u8],
    mut caps: &Captures,
    mut out: &mut Bytes,
) -> () {
    let mut tb: &[u8] = (tpl).as_bytes();
    let mut name_map: HashMap<String, usize> = HashMap::new();
    let mut name_map_ready: bool = false;
    let mut at: usize = 0;
    while (at < tb.len()) {
        let mut dollar: usize = if ((tb.len() - at) >= 64usize) {
            std_bytes_find_byte(&(tb), at, tb.len(), 36u8)
        } else {
            let mut p: usize = at;
            while (p < tb.len()) && ((tb)[p] != 36u8) {
                p = (p + 1);
            }
            p
        };
        if (dollar > at) {
            (*out).extend_from_slice(&(&(tb)[at..dollar]));
            at = dollar;
            if (at >= tb.len()) {
                break;
            };
        };
        if ((at + 1) >= tb.len()) {
            (*out).push(36u8);
            break;
        };
        let mut nb: u8 = (tb)[(at + 1)];
        if (nb >= 48u8)
            && (nb <= 57u8)
            && (((at + 2) >= tb.len()) || !(tpl_is_ident((tb)[(at + 2)])))
        {
            if let Some(sp) = (Captures_get(&(*caps), ((nb - 48u8) as usize))) {
                if (sp.hi <= hay.len()) {
                    (*out).extend_from_slice(&(&(hay)[sp.lo..sp.hi]));
                };
            };
            at = (at + 2);
        } else if (nb == 36u8) {
            (*out).push(36u8);
            at = (at + 2);
        } else if (nb == b'{') {
            let mut end = tpl_braced_end(tb, (at + 2));
            if (end > (at + 2)) && (end < tb.len()) && ((tb)[end] == b'}') {
                tpl_push_ref(
                    &mut (*out),
                    &(&(tpl)[(at + 2)..end]),
                    hay,
                    &(*caps),
                    &mut (name_map),
                    &mut (name_map_ready),
                );
                at = (end + 1);
            } else {
                (*out).push(b'$');
                at += 1;
            };
        } else if tpl_is_ident(nb) {
            let mut end: usize = (at + 2);
            while (end < tb.len()) && tpl_is_ident((tb)[end]) {
                end = (end + 1);
            }
            tpl_push_ref(
                &mut (*out),
                &(&(tpl)[(at + 1)..end]),
                hay,
                &(*caps),
                &mut (name_map),
                &mut (name_map_ready),
            );
            at = end;
        } else {
            (*out).push(36u8);
            at = (at + 1);
        };
    }
}

// pkg/regex/pike/template.blood:132
pub fn template_needs_captures(mut tpl: &str) -> bool {
    let mut tb: &[u8] = (tpl).as_bytes();
    let mut at: usize = 0;
    while (at < tb.len()) {
        let mut dollar: usize = std_bytes_find_byte(&(tb), at, tb.len(), b'$');
        if ((dollar + 1) >= tb.len()) {
            break;
        };
        at = dollar;
        let mut nb: u8 = (tb)[(at + 1)];
        if (nb == b'$') {
            at += 2;
        } else if (nb == b'{') {
            let mut end = tpl_braced_end(tb, (at + 2));
            if (end > (at + 2)) && (end < tb.len()) && ((tb)[end] == b'}') {
                match tpl_parse_index(&(&(tpl)[(at + 2)..end])) {
                    Some(idx) => {
                        if (idx > 0) {
                            return true;
                        }
                    }
                    None => return true,
                };
                at = (end + 1);
            } else {
                at += 1;
            };
        } else if tpl_is_ident(nb) {
            let mut end: usize = (at + 2);
            while (end < tb.len()) && tpl_is_ident((tb)[end]) {
                end += 1;
            }
            match tpl_parse_index(&(&(tpl)[(at + 1)..end])) {
                Some(idx) => {
                    if (idx > 0) {
                        return true;
                    }
                }
                None => return true,
            };
            at = end;
        } else {
            at += 1;
        };
    }
    false
}

// pkg/regex/pike/template.blood:170
pub fn validate_template(
    mut tpl: &str,
    mut names: &[String],
    mut captures: usize,
) -> Result<(), Refused> {
    Ok({
        let mut name_set: HashSet<String> = HashSet::new();
        let mut name_set_ready: bool = false;
        let mut at: usize = 0;
        while (at < (*tpl).len()) {
            if (((tpl).as_bytes()[at] != 36u8) || ((at + 1) >= (*tpl).len())) {
                at = (at + 1);
                continue;
            };
            let mut nb: u8 = (tpl).as_bytes()[(at + 1)];
            if (nb == 36u8) {
                at = (at + 2);
                continue;
            };
            let mut key_lo: usize = (at + 1);
            let mut key_hi: usize = (at + 1);
            let mut next_at: usize = (at + 1);
            if (nb == 123u8) {
                let mut tb: &[u8] = (tpl).as_bytes();
                let mut end: usize = tpl_braced_end(tb, (at + 2));
                if ((end >= (*tpl).len()) || ((tpl).as_bytes()[end] != b'}')) {
                    return Err(Refused {
                        from: at,
                        to: (*tpl).len(),
                        why: "unclosed `${` capture reference in replacement template".to_owned(),
                    });
                };
                if (end == (at + 2)) {
                    return Err(Refused {
                        from: at,
                        to: (end + 1),
                        why: "empty `${}` capture reference in replacement template".to_owned(),
                    });
                };
                key_lo = (at + 2);
                key_hi = end;
                next_at = (end + 1);
            } else if tpl_is_ident(nb) {
                let mut end: usize = (at + 2);
                while (end < (*tpl).len()) && tpl_is_ident((tpl).as_bytes()[end]) {
                    end = (end + 1);
                }
                key_lo = (at + 1);
                key_hi = end;
                next_at = end;
            } else {
                at = (at + 1);
                continue;
            };
            let mut key: String = (tpl)[key_lo..key_hi].to_owned();
            match tpl_parse_index(&(key)) {
                Some(idx) => {
                    if (idx > captures) {
                        return Err(Refused {
                            from: at,
                            to: next_at,
                            why: "capture group index out of range in replacement template"
                                .to_owned(),
                        });
                    };
                }
                None => {
                    let mut found: bool = if (names.len() > 16usize) {
                        if !(name_set_ready) {
                            for i in 0..names.len() {
                                if (((names)[i]).len() > 0usize) {
                                    let _ = (name_set).insert(((names)[i]).to_owned());
                                };
                            }
                            name_set_ready = true;
                        };
                        (name_set).contains(&(key))
                    } else {
                        let mut hit: bool = 'done: {
                            for i in 0..names.len() {
                                if ((names)[i] == key) {
                                    break 'done true;
                                };
                            }
                            { false }
                        };
                        hit
                    };
                    if !(found) {
                        return Err(Refused {
                            from: at,
                            to: next_at,
                            why: "unknown capture group name in replacement template".to_owned(),
                        });
                    };
                }
            };
            at = next_at;
        }
    })
}
