// Ported from pkg/regex/parse/escapes.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse/escapes.blood:6
pub fn pat_property_name(mut p: &mut Parser, mut from: usize) -> Result<String, Refused> {
    Ok({
        pat_token_gap(&mut (*p));
        let mut b = pat_peek(&mut (*p));
        if (b < 128) && std_text_is_ascii_alpha(b) {
            (*p).at += 1;
            return Ok(((*p).text)[((*p).at - 1)..(*p).at].to_owned());
        };
        if (b != b'{') {
            return Err(Refused {
                from: from,
                to: (*p).at,
                why: "a property is a single letter or `{name}`".to_owned(),
            });
        };
        (*p).at += 1;
        let mut start = (*p).at;
        let mut name = "".to_owned();
        while ((*p).at < ((*p).text).len()) {
            let mut before = (*p).at;
            pat_token_gap(&mut (*p));
            if ((*p).at > before) {
                (name).push_str(&(&((*p).text)[start..before]));
                start = (*p).at;
                continue;
            };
            if (((*p).text).as_bytes()[(*p).at] == b'}') {
                (*p).at += 1;
                if ((name).len() == 0) {
                    return Ok(((*p).text)[start..((*p).at - 1)].to_owned());
                };
                (name).push_str(&(&((*p).text)[start..((*p).at - 1)]));
                return Ok(name.to_owned());
            };
            (*p).at += std_text_scalar_len(((*p).text).as_bytes()[(*p).at]);
        }
        return Err(Refused {
            from: from,
            to: (*p).at,
            why: "a property needs `}`".to_owned(),
        });
    })
}

// pkg/regex/parse/escapes.blood:44
pub fn pat_escape(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut fold_scalar: bool,
) -> Result<ClassItem, Refused> {
    Ok({
        let mut from: usize = (*p).at;
        (*p).at = ((*p).at + 1);
        let mut b: u8 = pat_peek(&mut (*p));
        if (b == PAT_END) {
            return Err(Refused {
                from: from,
                to: (*p).text.len(),
                why: "an unknown escape".to_owned(),
            });
        };
        (*p).at = ((*p).at + 1);
        if ((b == 112) || (b == 80)) {
            let mut pcre_mode: bool = (*p).pcre_mode;
            let mut raw_name = (pat_property_name(&mut (*p), from))?;
            let mut inner_neg: bool = ((raw_name.len() > 0) && ((raw_name).as_bytes()[0] == 94u8));
            let mut trimmed: String = if inner_neg {
                (raw_name)[1..raw_name.len()].to_owned()
            } else {
                raw_name.to_owned()
            };
            let mut neq_at: usize = trimmed.len();
            if (trimmed.len() >= 2) {
                for i in 0..(trimmed.len() - 1) {
                    if ((trimmed).as_bytes()[i] == b'!') && ((trimmed).as_bytes()[(i + 1)] == b'=')
                    {
                        neq_at = i;
                        break;
                    };
                }
            };
            let mut name: String = if (neq_at < trimmed.len()) {
                let mut fixed: String = (&(trimmed)[0..neq_at]).to_owned();
                (fixed).push((61u8) as char);
                (fixed).push_str(&(&(trimmed)[(neq_at + 2)..trimmed.len()]));
                fixed.to_owned()
            } else {
                trimmed.to_owned()
            };
            let mut is_at: usize = if pcre_mode { 0 } else { is_prefix_len(&(name)) };
            let mut prop: String = if (is_at > 0) {
                (&(name)[is_at..name.len()]).to_owned()
            } else {
                (name).to_owned()
            };
            let mut neg: bool = (((b == 80) != inner_neg) != (neq_at < trimmed.len()));
            if !((*p).flags.unicode) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "Unicode property escape is not allowed under `(?-u)`".to_owned(),
                });
            };
            if !((*p).pcre_mode) && (pat_gc_mask(&(*p), &(prop)) == GC_CS) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "no Unicode property or script is called that".to_owned(),
                });
            };
            let mut s: Set = (pat_general(&mut (*p), &(prop), &(*u)))?;
            let mut from_script: bool = false;
            if ((s.ranges).len() == 0) {
                if (*p).builtin {
                    let (found, scripted) = pat_builtin_prop(&(prop), (*p).pcre_mode);
                    s = found;
                    from_script = scripted;
                } else {
                    s = (pat_property(&mut (*p), &(prop), &(*u)))?;
                    if ((s.ranges).len() == 0) {
                        let (found, scripted) = pat_builtin_prop(&(prop), (*p).pcre_mode);
                        s = found;
                        from_script = scripted;
                    };
                };
            };
            if ((s.ranges).len() == 0) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "no Unicode property or script is called that".to_owned(),
                });
            };
            (*p).ascii_fast = false;
            if !((*p).flags.icase) {
                let mut gc: usize = pat_gc_mask(&(*p), &(prop));
                if ((gc == GC_LU) || (gc == GC_LT)) {
                    (*p).has_upper = true;
                } else if from_script {
                    let mut norm: String = normalize_prop_name(&(prop));
                    if ((norm == "uppercase") || (norm == "upper")) {
                        (*p).has_upper = true;
                    };
                };
            };
            let mut folded: Set = (pat_folded(&mut (*p), &(s), &(*u)))?;
            ClassItem {
                set: if neg {
                    pat_complement(&(folded))
                } else {
                    folded
                },
                is_scalar: false,
            }
        } else if (*p).pcre_mode && ((((b == 104) || (b == 72)) || (b == 118)) || (b == 86)) {
            if (*p).flags.unicode {
                (*p).ascii_fast = false;
            };
            let mut s: Set = if ((b == 104) || (b == 72)) {
                pat_pcre_hspace((*p).flags.unicode)
            } else {
                pat_pcre_vspace((*p).flags.unicode)
            };
            let mut out: Set = if ((b == 72) || (b == 86)) {
                if pat_runtime_bytes(&(*p)) {
                    pat_byte_complement(&(s))
                } else {
                    pat_complement(&(s))
                }
            } else {
                s
            };
            ClassItem {
                set: out,
                is_scalar: false,
            }
        } else if ((((b == 115) || (b == 83)) || (b == 100)) || (b == 68)) {
            let mut s: Set = if ((b == 115) || (b == 83)) {
                (pat_space(&mut (*p), &(*u)))?
            } else {
                (pat_digit(&mut (*p), &(*u)))?
            };
            if ((s.ranges).len() == 0) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "the pinned Unicode rows name no scalar for this class".to_owned(),
                });
            };
            let mut out_s: Set = if ((b == 83) || (b == 68)) {
                if pat_runtime_bytes(&(*p)) {
                    pat_byte_complement(&(s))
                } else {
                    pat_complement(&(s))
                }
            } else {
                s
            };
            ClassItem {
                set: out_s,
                is_scalar: false,
            }
        } else if ((b == 119) || (b == 87)) {
            let mut s: Set = (pat_word(&mut (*p), &(*u)))?;
            if ((s.ranges).len() == 0) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "the pinned Unicode rows name no scalar for this class".to_owned(),
                });
            };
            let mut out_w: Set = if (b == 87) {
                if pat_runtime_bytes(&(*p)) {
                    pat_byte_complement(&(s))
                } else {
                    pat_complement(&(s))
                }
            } else {
                s
            };
            ClassItem {
                set: out_w,
                is_scalar: false,
            }
        } else if ((((((((b == 98) || (b == 66)) || (b == 65)) || (b == 122)) || (b == 90))
            || (b == 121))
            || (b == 89))
            || (!((*p).pcre_mode) && ((b == 60) || (b == 62))))
        {
            return Err(Refused {
                from: from,
                to: (*p).at,
                why: "this escape is refused; only classes, `$` and `(?!X)` are read".to_owned(),
            });
        } else if (*p).pcre_mode && !(fold_scalar) && (b >= 48) && (b <= 57) {
            let mut v = (b as usize);
            if (b <= b'7') {
                let (next, octal) = pcre_octal(&((*p).text), (from + 1));
                (*p).at = next;
                v = octal;
            };
            if !((*p).flags.unicode) && (v > 255) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "octal escape value is greater than 0xFF".to_owned(),
                });
            };
            let mut c: usize = if pat_runtime_bytes(&(*p)) {
                pat_byte_to_raw_code(v)
            } else {
                v
            };
            pat_note_scalar(&mut (*p), c);
            if !((*p).in_neg_class) {
                pat_note_nl(&mut (*p), from, v);
                pat_note_cr(&mut (*p), from, v);
                pat_note_nul(&mut (*p), from, v);
            };
            ClassItem {
                set: pat_one(c),
                is_scalar: true,
            }
        } else {
            let mut c: usize = (pat_escape_scalar(&mut (*p), b))?;
            pat_note_scalar(&mut (*p), c);
            if !((*p).in_neg_class) {
                pat_note_nl(&mut (*p), from, c);
                pat_note_cr(&mut (*p), from, c);
                pat_note_nul(&mut (*p), from, c);
            };
            ClassItem {
                set: if fold_scalar {
                    (pat_folded(&mut (*p), &(pat_one(c)), &(*u)))?
                } else {
                    pat_one(c)
                },
                is_scalar: true,
            }
        }
    })
}

// pkg/regex/parse/escapes.blood:189
pub fn pat_check_scalar(
    mut from: usize,
    mut to: usize,
    mut value: usize,
) -> Result<usize, Refused> {
    Ok({
        if (value > 1114111) {
            return Err(Refused {
                from: from,
                to: to,
                why: "hex escape names a scalar past U+10FFFF".to_owned(),
            });
        };
        if (value >= 55296) && (value <= 57343) {
            return Err(Refused {
                from: from,
                to: to,
                why: "hex escape names a UTF-16 surrogate".to_owned(),
            });
        };
        value
    })
}

// pkg/regex/parse/escapes.blood:202
pub fn pat_hex(mut p: &mut Parser, mut kind: u8) -> Result<usize, Refused> {
    Ok({
        pat_token_gap(&mut (*p));
        let mut braced = ((pat_peek(&mut (*p)) == b'{') && ((kind != b'U') || !((*p).pcre_mode)));
        let mut width: usize = if (kind == b'x') {
            2
        } else if (kind == b'u') {
            4
        } else {
            8
        };
        if braced {
            (*p).at += 1;
        };
        let mut start = (*p).at;
        let mut n: usize = 0;
        let mut value: usize = 0;
        while (braced || (n < width)) {
            pat_token_gap(&mut (*p));
            let mut digit = pat_peek(&mut (*p));
            let Some(hv) = (std_enc_hex_nibble(digit)) else {
                break;
            };
            if (value > (0x10ffff / 16)) {
                return Err(Refused {
                    from: start,
                    to: ((*p).at + 1),
                    why: "hex escape names a scalar past U+10FFFF".to_owned(),
                });
            };
            value = ((value * 16) + (hv as usize));
            n += 1;
            (*p).at += 1;
        }
        if braced {
            if ((n == 0) || (pat_peek(&mut (*p)) != b'}')) {
                return Err(Refused {
                    from: start,
                    to: ((*p).at + 1),
                    why: "braced hex escape needs one or more hexadecimal digits".to_owned(),
                });
            };
            (*p).at += 1;
        } else if (n != width) {
            return Err(Refused {
                from: start,
                to: ((*p).at + 1),
                why: format!("hex escape needs {} hexadecimal digits", width),
            });
        };
        if (kind == b'x') && pat_runtime_bytes(&(*p)) && ((*p).pcre_mode || !(braced)) {
            if (value >= 256) {
                return Err(Refused {
                    from: start,
                    to: (*p).at,
                    why: "a byte-mode `\\x` escape names a value past 0xFF".to_owned(),
                });
            };
            return Ok(pat_byte_to_raw_code(value));
        };
        if (*p).raw_ill && (value >= 0xdc80) && (value <= 0xdcff) {
            return Ok(value);
        };
        (pat_check_scalar(start, (*p).at, value))?
    })
}

// pkg/regex/parse/escapes.blood:243
pub fn pat_escape_scalar(mut p: &mut Parser, mut b: u8) -> Result<usize, Refused> {
    Ok({
        if (b == 97) {
            7
        } else if (b == 110) {
            10
        } else if (b == 114) {
            13
        } else if (b == 116) {
            9
        } else if (b == 102) {
            12
        } else if (b == 118) {
            11
        } else if (b == 48) {
            0
        } else if (((b == b'x') || (b == b'u')) || (b == b'U')) {
            (pat_hex(&mut (*p), b))?
        } else if (b < 128) && !(std_text_is_ascii_alpha(b)) && !(std_text_is_ascii_digit(b)) {
            (b as usize)
        } else {
            return Err(Refused {
                from: ((*p).at - 2),
                to: (*p).at,
                why: "an unknown escape".to_owned(),
            });
        }
    })
}
