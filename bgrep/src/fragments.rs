// Ported from apps/bgrep/fragments.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/fragments.blood:23
pub const FRAG_MAX_SLOTS: usize = 8;

// apps/bgrep/fragments.blood:24
pub const FRAG_DESC_FOLD: u32 = 0x0001_0000u32;

// apps/bgrep/fragments.blood:27
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct TrigramReq {
    pub desc: u32,
    pub bit: u32,
    pub slot: u8,
}

// apps/bgrep/fragments.blood:34
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FragmentPlan {
    pub is_and: bool,
    pub count: u8,
    pub reqs: [TrigramReq; 8],
}

// apps/bgrep/fragments.blood:41
#[inline]
pub fn lower_ascii_u8(mut b: u8) -> u8 {
    if (b >= b'A') && (b <= b'Z') {
        (b + 32u8)
    } else {
        b
    }
}

// apps/bgrep/fragments.blood:46
#[inline]
pub fn is_uni_fold_risk_byte(mut b: u8) -> bool {
    (((((b == b's') || (b == b'S')) || (b == b'k')) || (b == b'K')) || (b >= 128u8))
}

// apps/bgrep/fragments.blood:51
#[inline]
pub fn follower_bit32(mut last: u8) -> u32 {
    (1u32 << (((((last as usize).wrapping_mul(2654435761usize)) >> 27) & 31usize) as u32))
}

// apps/bgrep/fragments.blood:56
#[inline]
pub fn trigram_desc(mut b0: u8, mut b1: u8, mut fold: bool) -> u32 {
    if fold {
        (((lower_ascii_u8(b0) as u32) | ((lower_ascii_u8(b1) as u32) << 8)) | FRAG_DESC_FOLD)
    } else {
        ((b0 as u32) | ((b1 as u32) << 8))
    }
}

// apps/bgrep/fragments.blood:65
#[inline]
pub fn byte_freq_cost(mut b: u8, mut fold: bool) -> usize {
    if fold && std_text_is_ascii_alpha(b) {
        let mut lo: usize = (lower_ascii_u8(b) as usize);
        (((rx_BYTE_FREQ)[lo] as usize) + ((rx_BYTE_FREQ)[(lo - 32usize)] as usize))
    } else {
        ((rx_BYTE_FREQ)[(b as usize)] as usize)
    }
}

// apps/bgrep/fragments.blood:75
#[inline]
pub fn trigram_cost(mut lit: &[u8], mut pos: usize, mut fold: bool) -> usize {
    let mut c0: usize = byte_freq_cost((lit)[pos], fold);
    let mut c1: usize = byte_freq_cost((lit)[(pos + 1)], fold);
    let mut c2: usize = byte_freq_cost((lit)[(pos + 2)], fold);
    (((c0 + c1) * 2) + c2)
}

// apps/bgrep/fragments.blood:82
pub fn make_trigram_req(mut lit: &[u8], mut pos: usize, mut fold: bool) -> TrigramReq {
    let mut desc: u32 = trigram_desc((lit)[pos], (lit)[(pos + 1)], fold);
    let mut last: u8 = if fold {
        lower_ascii_u8((lit)[(pos + 2)])
    } else {
        (lit)[(pos + 2)]
    };
    TrigramReq {
        desc: desc,
        bit: follower_bit32(last),
        slot: 255u8,
    }
}

// apps/bgrep/fragments.blood:88
pub fn best_trigram_pos(mut lit: &[u8], mut fold: bool) -> usize {
    let mut best: usize = 0;
    let mut best_cost: usize = trigram_cost(lit, 0, fold);
    for pos in 1..(lit.len() - 2) {
        let mut cost: usize = trigram_cost(lit, pos, fold);
        if (cost < best_cost) {
            best = pos;
            best_cost = cost;
        };
    }
    best
}

// apps/bgrep/fragments.blood:102
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum FragFold {
    Exact,
    AsciiFold,
    UniFold,
}

// apps/bgrep/fragments.blood:110
pub fn safe_lit_span(mut lit: &[u8], mut mode: FragFold) -> (usize, usize) {
    let mut best_s: usize = 0;
    let mut best_e: usize = 0;
    let mut cur_s: usize = 0;
    for i in 0..lit.len() {
        let mut b: u8 = (lit)[i];
        let mut bad: bool = match mode {
            FragFold::Exact => (b == b'\n'),
            FragFold::AsciiFold => ((b == b'\n') || (b >= 128u8)),
            FragFold::UniFold => ((b == b'\n') || is_uni_fold_risk_byte(b)),
        };
        if bad {
            if ((i - cur_s) > (best_e - best_s)) {
                best_s = cur_s;
                best_e = i;
            };
            cur_s = (i + 1);
        };
    }
    if ((lit.len() - cur_s) > (best_e - best_s)) {
        best_s = cur_s;
        best_e = lit.len();
    };
    (best_s, best_e)
}

// apps/bgrep/fragments.blood:130
pub fn empty_req() -> TrigramReq {
    TrigramReq {
        desc: 0u32,
        bit: 0u32,
        slot: 255u8,
    }
}

// apps/bgrep/fragments.blood:132
pub fn plan_single_literal(mut lit: &[u8], mut mode: FragFold) -> Option<FragmentPlan> {
    let mut fold: bool = !(matches!(mode, FragFold::Exact));
    let (s, e) = safe_lit_span(lit, mode);
    if ((e - s) < 3) {
        return None;
    };
    let mut sub: &[u8] = (&(lit)[s..e]);
    let mut p1: usize = best_trigram_pos(sub, fold);
    let mut r1: TrigramReq = make_trigram_req(sub, p1, fold);
    let mut reqs: [TrigramReq; 8] = [empty_req(); 8];
    (reqs)[0] = r1;
    let mut count: u8 = 1u8;
    if ((sub.len() >= 5) || (fold && (sub.len() >= 4))) {
        let mut p2: usize = sub.len();
        let mut p2_cost: usize = usize::MAX;
        for pos in 0..(sub.len() - 2) {
            if (pos == p1) {
                continue;
            };
            let mut d: u32 = trigram_desc((sub)[pos], (sub)[(pos + 1)], fold);
            if (d == r1.desc) {
                continue;
            };
            let mut overlap_pen: usize =
                if (((pos > p1) && ((pos - p1) < 2)) || ((p1 > pos) && ((p1 - pos) < 2))) {
                    500
                } else {
                    0
                };
            let mut cost: usize = (trigram_cost(sub, pos, fold) + overlap_pen);
            if (cost < p2_cost) {
                p2 = pos;
                p2_cost = cost;
            };
        }
        if (p2 < sub.len()) {
            (reqs)[1] = make_trigram_req(sub, p2, fold);
            count = 2u8;
        };
    };
    Some(FragmentPlan {
        is_and: true,
        count: count,
        reqs: reqs,
    })
}

// apps/bgrep/fragments.blood:164
pub fn plan_choices(mut arms: &Vec<Vec<u8>>, mut mode: FragFold) -> Option<FragmentPlan> {
    let mut fold: bool = !(matches!(mode, FragFold::Exact));
    let mut n: usize = (*arms).len();
    if ((n == 0) || (n > FRAG_MAX_SLOTS)) {
        return None;
    };
    if (n == 1) {
        return plan_single_literal(&(((*arms)[0]).as_slice()), mode);
    };
    let mut reqs: [TrigramReq; 8] = [empty_req(); 8];
    let mut count: usize = 0;
    for i in 0..n {
        let mut arm: &[u8] = ((*arms)[i]).as_slice();
        let (s, e) = safe_lit_span(arm, mode);
        if ((e - s) < 3) {
            return None;
        };
        let mut sub: &[u8] = (&(arm)[s..e]);
        let mut pos: usize = best_trigram_pos(sub, fold);
        let mut r: TrigramReq = make_trigram_req(sub, pos, fold);
        let mut merged: bool = 'done: {
            for j in 0..count {
                if (((reqs)[j]).desc == r.desc) {
                    ((reqs)[j]).bit = (((reqs)[j]).bit | r.bit);
                    break 'done true;
                };
            }
            { false }
        };
        if !(merged) {
            (reqs)[count] = r;
            count += 1;
        };
    }
    if (count == 0) {
        return None;
    };
    Some(FragmentPlan {
        is_and: (count == 1),
        count: (count as u8),
        reqs: reqs,
    })
}

// apps/bgrep/fragments.blood:193
pub fn fragment_plan_opts(mut e: &Engine, mut no_unicode: bool) -> Option<FragmentPlan> {
    match *e {
        Engine::Literal {
            needle: ref needle,
            fold: fold,
            ..
        } => {
            let mut mode: FragFold = if !(fold) {
                FragFold::Exact
            } else if no_unicode {
                FragFold::AsciiFold
            } else {
                FragFold::UniFold
            };
            plan_single_literal(&((needle).as_slice()), mode)
        }
        Engine::Literals {
            plan: ref plan,
            has_empty: has_empty,
            ..
        } => {
            if has_empty {
                None
            } else {
                let mut mode: FragFold = if !(plan.fold) {
                    FragFold::Exact
                } else if no_unicode {
                    FragFold::AsciiFold
                } else {
                    FragFold::UniFold
                };
                plan_choices(&(plan.needles), mode)
            }
        }
        Engine::Regex {
            req_lits: ref req_lits,
            req_fold: req_fold,
            ..
        } => plan_choices(
            &(req_lits),
            if req_fold {
                FragFold::AsciiFold
            } else {
                FragFold::Exact
            },
        ),
        Engine::Pcre { .. } => None,
    }
}

// apps/bgrep/fragments.blood:208
pub fn partition_bits32(mut data: &[u8], mut desc: u32) -> u32 {
    if (data.len() < 3) {
        return 0u32;
    };
    let mut fold: bool = ((desc & FRAG_DESC_FOLD) != 0u32);
    let mut a: u8 = ((desc & 255u32) as u8);
    let mut b: u8 = (((desc >> 8) & 255u32) as u8);
    let mut bits: u32 = 0u32;
    let mut i: usize = 0;
    if !(fold) {
        while ((i + 66) <= data.len()) {
            let mut starts: usize =
                (std_bytes_mask64(&(data), i, a) & std_bytes_mask64(&(data), (i + 1), b));
            while (starts != 0) {
                bits |= follower_bit32((data)[((i + 2) + ((starts).trailing_zeros() as usize))]);
                starts &= (starts - 1);
            }
            i += 64;
        }
        while ((i + 2) < data.len()) {
            let mut at: usize = std_bytes_find_byte(&(data), i, (data.len() - 2), a);
            if ((at + 2) >= data.len()) {
                break;
            };
            if ((data)[(at + 1)] == b) {
                bits |= follower_bit32((data)[(at + 2)]);
            };
            i = (at + 1);
        }
    } else {
        let mut ma: u8 = if (a >= 97u8) && (a <= 122u8) {
            32u8
        } else {
            0u8
        };
        let mut mb: u8 = if (b >= b'a') && (b <= b'z') {
            32u8
        } else {
            0u8
        };
        while ((i + 66) <= data.len()) {
            let mut starts: usize =
                (mask64_fold(data, i, a, ma) & mask64_fold(data, (i + 1), b, mb));
            while (starts != 0) {
                bits |= follower_bit32(lower_ascii_u8(
                    (data)[((i + 2) + ((starts).trailing_zeros() as usize))],
                ));
                starts &= (starts - 1);
            }
            i += 64;
        }
        while ((i + 2) < data.len()) {
            if (((data)[i] | ma) == a) && (((data)[(i + 1)] | mb) == b) {
                bits |= follower_bit32(lower_ascii_u8((data)[(i + 2)]));
            };
            i += 1;
        }
    };
    bits
}

// apps/bgrep/fragments.blood:257
pub const HEADER_V2: usize = 96;

// apps/bgrep/fragments.blood:258
pub const ROW_V2: usize = 64;

// apps/bgrep/fragments.blood:259
pub const FOOTER_V2: usize = 8;

// apps/bgrep/fragments.blood:260
pub const MAX_ROWS_V2: usize = 1_000_000;

// apps/bgrep/fragments.blood:261
pub const BINARY_ROW: u32 = 0x8000_0000u32;

// apps/bgrep/fragments.blood:262
pub const MAGIC_V2: usize = 0x3243474247524654usize;

// apps/bgrep/fragments.blood:263
pub const FIB_HASH: usize = 0x9e3779b97f4a7c15usize;

// apps/bgrep/fragments.blood:265
pub const DIR_MAGIC: u32 = 0x334E5344u32;

// apps/bgrep/fragments.blood:266
pub const DIR_HEADER: usize = 32;

// apps/bgrep/fragments.blood:267
pub const DIR_REC_HDR: usize = 48;

// apps/bgrep/fragments.blood:268
pub const MAX_DIRS_V2: usize = 250_000;

// apps/bgrep/fragments.blood:269
pub const MAX_DIR_BLOB_V2: usize = 32_000_000;

// apps/bgrep/fragments.blood:272
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FragmentKey {
    pub ino: usize,
    pub modified: usize,
    pub changed: usize,
    pub size: u32,
}

// apps/bgrep/fragments.blood:274
#[derive(Clone, Debug, PartialEq)]
pub struct FragmentCache {
    pub path: String,
    pub root: DevIno,
    pub plan: FragmentPlan,
    pub before: usize,
    pub written: usize,
    pub header_before: usize,
    pub row_count: usize,
    pub table_len: usize,
    pub table_mask: usize,
    pub rows_off: usize,
    pub dir_section_off: usize,
    pub dir_snap_ok: bool,
    pub dir_filter_sig: usize,
    pub dir_has_loaded: bool,
    pub dir_count: usize,
    pub dir_table_len: usize,
    pub dir_table_mask: usize,
    pub dir_blob_off: usize,
    pub dir_blob_end: usize,
    pub active_slot_count: u32,
    pub active_descs: [u32; 8],
    pub evicted_mask: u16,
    pub has_loaded: bool,
}

// apps/bgrep/fragments.blood:300
#[derive(Clone, Debug, PartialEq)]
pub struct FragmentLog {
    pub rows: Bytes,
    pub dir_rows: Bytes,
    pub dirty: bool,
}

// apps/bgrep/fragments.blood:308
pub fn stamp(mut ts: &std_os_Timespec) -> Option<usize> {
    if (((((*ts).sec < 0) || ((*ts).sec > 18_446_744_072)) || ((*ts).nsec < 0))
        || ((*ts).nsec >= 1_000_000_000))
    {
        return None;
    };
    Some(((((*ts).sec as usize) * 1_000_000_000) + ((*ts).nsec as usize)))
}

// apps/bgrep/fragments.blood:313
pub fn fragment_key(mut c: &FragmentCache, mut st: std_sys_CStat) -> Option<FragmentKey> {
    let mut size = std_sys_stat_size(st);
    let mut ino = std_sys_stat_ino(st);
    if (((((size <= 0) || (size >= (BINARY_ROW as i64))) || (ino == 0))
        || (std_sys_stat_dev(st) != (*c).root.dev))
        || ((std_sys_stat_mode(st) & 0xf000u16) != 0x8000u16))
    {
        return None;
    };
    let mut modified = (stamp(&(std_sys_stat_mtime(st))))?;
    let mut changed = (stamp(&(std_sys_stat_ctime(st))))?;
    if ((modified >= (*c).before) || (changed >= (*c).before)) {
        return None;
    };
    Some(FragmentKey {
        ino: ino,
        modified: modified,
        changed: changed,
        size: (size as u32),
    })
}

// apps/bgrep/fragments.blood:324
pub fn cache_dir() -> Option<String> {
    let mut flavor = std_path_host_flavor();
    let mut custom = (std_sys_Env_var("BGREP_CACHE_DIR")).unwrap_or_else(|| "".to_owned());
    if std_path_is_abs_in(flavor, &custom) {
        return Some(custom);
    };
    let mut xdg = (std_sys_Env_var("XDG_CACHE_HOME")).unwrap_or_else(|| "".to_owned());
    if std_path_is_abs_in(flavor, &xdg) {
        return Some(format!("{}/bgrep", xdg));
    };
    let mut home = (std_sys_Env_var("HOME"))?;
    if !(std_path_is_abs_in(flavor, &home)) {
        return None;
    };
    Some(format!("{}/.cache/bgrep", home))
}

// apps/bgrep/fragments.blood:336
#[inline]
pub fn slot_idx(mut ino: usize, mut mask: usize) -> usize {
    (((ino).wrapping_mul(FIB_HASH) >> 16) & mask)
}

// apps/bgrep/fragments.blood:341
#[inline]
pub fn compute_row_tag(
    mut ino: usize,
    mut modified: usize,
    mut changed: usize,
    mut size_flags: u32,
    mut valid_slots: u16,
    mut b0: u32,
    mut b1: u32,
    mut b2: u32,
    mut b3: u32,
    mut b4: u32,
    mut b5: u32,
    mut b6: u32,
    mut b7: u32,
) -> u16 {
    let mut h: usize = (MAGIC_V2 ^ ino);
    h = (h ^ modified).wrapping_mul(FIB_HASH);
    h = (h ^ changed).wrapping_mul(FIB_HASH);
    let mut f1: usize = ((size_flags as usize) | ((valid_slots as usize) << 32));
    h = (h ^ f1).wrapping_mul(FIB_HASH);
    let mut w0: usize = ((b0 as usize) | ((b1 as usize) << 32));
    let mut w1: usize = ((b2 as usize) | ((b3 as usize) << 32));
    let mut w2: usize = ((b4 as usize) | ((b5 as usize) << 32));
    let mut w3: usize = ((b6 as usize) | ((b7 as usize) << 32));
    h = (h ^ w0).wrapping_mul(FIB_HASH);
    h = (h ^ w1).wrapping_mul(FIB_HASH);
    h = (h ^ w2).wrapping_mul(FIB_HASH);
    h = (h ^ w3).wrapping_mul(FIB_HASH);
    (((h >> 48) ^ (h >> 32)) as u16)
}

// apps/bgrep/fragments.blood:362
#[inline]
pub fn row_tag_ok(mut bytes: &[u8], mut p: usize) -> bool {
    let mut ino: usize = std_bytes_load_u64_le(bytes, p);
    let mut m: usize = std_bytes_load_u64_le(bytes, (p + 8));
    let mut c: usize = std_bytes_load_u64_le(bytes, (p + 16));
    let mut sf: u32 = std_bytes_load_u32_le(bytes, (p + 24));
    let mut vt: u32 = std_bytes_load_u32_le(bytes, (p + 28));
    let mut vs: u16 = ((vt & 0xFFFFu32) as u16);
    let mut tag: u16 = ((vt >> 16u32) as u16);
    let mut expected: u16 = compute_row_tag(
        ino,
        m,
        c,
        sf,
        vs,
        std_bytes_load_u32_le(bytes, (p + 32)),
        std_bytes_load_u32_le(bytes, (p + 36)),
        std_bytes_load_u32_le(bytes, (p + 40)),
        std_bytes_load_u32_le(bytes, (p + 44)),
        std_bytes_load_u32_le(bytes, (p + 48)),
        std_bytes_load_u32_le(bytes, (p + 52)),
        std_bytes_load_u32_le(bytes, (p + 56)),
        std_bytes_load_u32_le(bytes, (p + 60)),
    );
    (tag == expected)
}

// apps/bgrep/fragments.blood:381
#[inline]
pub fn compute_dir_tag(
    mut ino: usize,
    mut mtime: usize,
    mut ctime: usize,
    mut dig_sig: usize,
    mut n_subs: u32,
    mut n_files: u32,
    mut names_len: u32,
    mut payload: &[u8],
) -> u32 {
    let mut h: usize = (MAGIC_V2 ^ ino).wrapping_mul(FIB_HASH);
    h = (h ^ mtime).wrapping_mul(FIB_HASH);
    h = (h ^ ctime).wrapping_mul(FIB_HASH);
    h = (h ^ dig_sig).wrapping_mul(FIB_HASH);
    let mut meta: usize =
        (((n_subs as usize) | ((n_files as usize) << 24)) | ((names_len as usize) << 48));
    h = (h ^ meta).wrapping_mul(FIB_HASH);
    let mut ph: usize = std_hash_xxh64(payload, h);
    (((ph >> 32) ^ ph) as u32)
}

// apps/bgrep/fragments.blood:398
pub fn mix_dir_local_ignores_sig(
    mut c: &FragmentCache,
    mut parent_sig: usize,
    mut dir_path: &[u8],
    mut dots: walk_DirMeta,
) -> (bool, usize) {
    if !((*c).dir_snap_ok) {
        return (false, 0usize);
    };
    if let Some(_) = (dots.local_git) {
        return (false, 0usize);
    };
    let mut sig: usize = (parent_sig ^ 0x9e3779b97f4a7c15usize).wrapping_mul(FIB_HASH);
    if dots.has_gitignore {
        if !(mix_ignore_in_dir(&mut (sig), dir_path, b".gitignore", (*c).before)) {
            return (false, 0usize);
        };
    };
    if dots.has_ignore {
        if !(mix_ignore_in_dir(&mut (sig), dir_path, b".ignore", (*c).before)) {
            return (false, 0usize);
        };
    };
    if dots.has_rgignore {
        if !(mix_ignore_in_dir(&mut (sig), dir_path, b".rgignore", (*c).before)) {
            return (false, 0usize);
        };
    };
    (true, sig)
}

// apps/bgrep/fragments.blood:419
pub fn mix_ignore_file_stat(mut sig: &mut usize, mut path: &[u8], mut before: usize) -> bool {
    (*sig) = ((*sig) ^ 0x517cc1b727220a95usize).wrapping_mul(FIB_HASH);
    match (stat_at_bytes(path, 0)) {
        Err(err) => ((err.code == sys::ENOENT) || (err.code == sys::ENOTDIR)),
        Ok(st) => {
            let Some(m) = (stamp(&(std_sys_stat_mtime(st)))) else {
                return false;
            };
            let Some(ch) = (stamp(&(std_sys_stat_ctime(st)))) else {
                return false;
            };
            if ((m >= before) || (ch >= before)) {
                return false;
            };
            (*sig) = ((*sig) ^ std_sys_stat_dev(st)).wrapping_mul(FIB_HASH);
            (*sig) = ((*sig) ^ std_sys_stat_ino(st)).wrapping_mul(FIB_HASH);
            (*sig) = ((*sig) ^ m).wrapping_mul(FIB_HASH);
            (*sig) = ((*sig) ^ ch).wrapping_mul(FIB_HASH);
            (*sig) = ((*sig) ^ (std_sys_stat_size(st) as usize)).wrapping_mul(FIB_HASH);
            true
        }
    }
}

// apps/bgrep/fragments.blood:437
pub fn mix_ignore_in_dir(
    mut sig: &mut usize,
    mut dir_path: &[u8],
    mut name: &[u8],
    mut before: usize,
) -> bool {
    let mut p = Vec::<u8>::with_capacity(((dir_path.len() + 1) + name.len()));
    (p).extend_from_slice(dir_path);
    if (dir_path.len() > 0) && ((dir_path)[(dir_path.len() - 1)] != b'/') {
        (p).push(b'/');
    };
    (p).extend_from_slice(name);
    mix_ignore_file_stat(&mut (*sig), &((p).as_slice()), before)
}

// apps/bgrep/fragments.blood:449
pub fn mix_git_dir(mut sig: &mut usize, mut dir: &[u8], mut before: usize) -> bool {
    let mut git: Bytes = walk_join_path_bytes(dir, b".git");
    let mut kind: std_sys_FileKind = match (stat_at_bytes(&((git).as_slice()), 0)) {
        Err(err) => {
            if (err.code != sys::ENOENT) && (err.code != sys::ENOTDIR) {
                return false;
            };
            (*sig) = ((*sig) ^ 0x6a09e667f3bcc908usize).wrapping_mul(FIB_HASH);
            return true;
        }
        Ok(st) => {
            let mut fmt: u16 = (std_sys_stat_mode(st) & 0xf000u16);
            if (fmt == 0x4000u16) {
                std_sys_FileKind::Dir
            } else if (fmt == 0x8000u16) {
                std_sys_FileKind::File
            } else {
                std_sys_FileKind::Other
            }
        }
    };
    let mut tag: usize = if let std_sys_FileKind::Dir = (kind) {
        1usize
    } else if let std_sys_FileKind::File = (kind) {
        2usize
    } else {
        3usize
    };
    (*sig) = (((*sig) ^ 0xbb67ae8584caa73busize) ^ tag).wrapping_mul(FIB_HASH);
    if let std_sys_FileKind::File = (kind) {
        if !(mix_ignore_file_stat(&mut (*sig), &((git).as_slice()), before)) {
            return false;
        };
    };
    match walk_git_exclude_path(dir, kind) {
        Some(excl) => {
            (*sig) = std_hash_xxh64((excl).as_slice(), (*sig));
            mix_ignore_file_stat(&mut (*sig), &((excl).as_slice()), before)
        }
        None => true,
    }
}

// apps/bgrep/fragments.blood:477
pub fn mix_dir_ignore_files(mut sig: &mut usize, mut dir: &[u8], mut before: usize) -> bool {
    (((mix_ignore_in_dir(&mut (*sig), dir, b".gitignore", before)
        && mix_ignore_in_dir(&mut (*sig), dir, b".ignore", before))
        && mix_ignore_in_dir(&mut (*sig), dir, b".rgignore", before))
        && mix_git_dir(&mut (*sig), dir, before))
}

// apps/bgrep/fragments.blood:489
pub fn dir_sig_anchor(mut root_path: &[u8], mut cwd: &[u8]) -> Option<Bytes> {
    let mut joined: Bytes = if path_is_abs_bytes(root_path) {
        path_bytes(root_path)
    } else {
        if !(path_is_abs_bytes(cwd)) {
            return None;
        };
        let mut j: Bytes = Vec::<u8>::with_capacity(((cwd.len() + 1) + root_path.len()));
        (j).extend_from_slice(cwd);
        if ((cwd)[(cwd.len() - 1)] != b'/') {
            (j).push(b'/');
        };
        (j).extend_from_slice(root_path);
        j.clone()
    };
    if !(((joined).as_slice()).is_valid_utf8()) {
        return None;
    };
    match (|| -> Result<_, IoError> {
        Ok({
            Some(path_bytes(
                &((std_sys_Fs_resolve(&(path_lossy(&((joined).as_slice())))))?.as_bytes()),
            ))
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => None,
    }
}

// apps/bgrep/fragments.blood:510
pub fn compute_dir_filter_sig(
    mut opts: &Options,
    mut root_path: &[u8],
    mut before: usize,
) -> (bool, usize) {
    let mut cwd: Bytes = if path_is_abs_bytes(root_path) {
        Vec::<u8>::new()
    } else {
        match cwd_path_bytes() {
            Some(c) => c.clone(),
            None => return (false, 0usize),
        }
    };
    compute_dir_filter_sig_at(&(*opts), root_path, &((cwd).as_slice()), before)
}

// apps/bgrep/fragments.blood:521
pub fn compute_dir_filter_sig_at(
    mut opts: &Options,
    mut root_path: &[u8],
    mut cwd: &[u8],
    mut before: usize,
) -> (bool, usize) {
    if (((((((((*opts).follow || (*opts).one_file_system)
        || (((*opts).ignore_files).len() > 0))
        || (((*opts).raw_ignore_files).len() > 0))
        || (((*opts).globs).len() > 0))
        || (*opts).types.has_inc)
        || (*opts).types.has_exc)
        || (matches!((*opts).max_depth, Some(_))))
        || (matches!((*opts).max_filesize, Some(_))))
    {
        return (false, 0usize);
    };
    let mut flags: usize = ((((((((((if (*opts).hidden { 1usize } else { 0usize })
        | (if (*opts).no_ignore { 2usize } else { 0usize }))
        | (if (*opts).no_ignore_vcs {
            4usize
        } else {
            0usize
        }))
        | (if (*opts).no_ignore_dot {
            8usize
        } else {
            0usize
        }))
        | (if (*opts).no_ignore_global {
            16usize
        } else {
            0usize
        }))
        | (if (*opts).no_ignore_exclude {
            32usize
        } else {
            0usize
        }))
        | (if (*opts).no_ignore_files {
            64usize
        } else {
            0usize
        }))
        | (if (*opts).no_ignore_parent {
            128usize
        } else {
            0usize
        }))
        | (if (*opts).no_require_git {
            256usize
        } else {
            0usize
        }))
        | (if (*opts).ignore_file_case_insensitive {
            512usize
        } else {
            0usize
        }));
    let mut sig: usize = (MAGIC_V2 ^ flags).wrapping_mul(FIB_HASH);
    if (*opts).no_ignore {
        return (true, sig);
    };
    let Some(anchor) = (dir_sig_anchor(root_path, cwd)) else {
        return (false, 0usize);
    };
    if !(mix_dir_ignore_files(&mut (sig), &((anchor).as_slice()), before)) {
        return (false, 0usize);
    };
    let mut cur: Bytes = anchor.clone();
    for _step in 0..256 {
        match parent_path_bytes(&((cur).as_slice())) {
            None => break,
            Some(p) => {
                if (((p).len() == 0) || std_bytes_eq(&((p).as_slice()), &((cur).as_slice()))) {
                    break;
                };
                cur = p.clone();
                let mut ok: bool = if (*opts).no_ignore_parent {
                    mix_git_dir(&mut (sig), &((cur).as_slice()), before)
                } else {
                    mix_dir_ignore_files(&mut (sig), &((cur).as_slice()), before)
                };
                if !(ok) {
                    return (false, 0usize);
                };
            }
        };
    }
    if !((*opts).no_ignore_global) {
        let mut home = (std_sys_Env_var("HOME")).unwrap_or_else(|| "".to_owned());
        if (home.len() > 0) {
            if !(mix_ignore_in_dir(&mut (sig), home.as_bytes(), b".gitconfig", before)) {
                return (false, 0usize);
            };
        };
        if let Some(g) = (walk_resolve_global_ignore_env()) {
            sig = std_hash_xxh64(g.as_bytes(), sig);
            if !(mix_ignore_file_stat(&mut (sig), (g).as_bytes(), before)) {
                return (false, 0usize);
            };
        };
    };
    (true, sig)
}

// apps/bgrep/fragments.blood:576
pub fn resolve_plan_slots(mut c: &mut FragmentCache) -> () {
    let mut n: usize = ((*c).plan.count as usize);
    let mut pinned_mask: u16 = 0u16;
    for i in 0..n {
        let mut d: u32 = (((*c).plan.reqs)[i]).desc;
        let mut found: u8 = 255u8;
        for s in 0..((*c).active_slot_count as usize) {
            if (((*c).active_descs)[s] == d) {
                found = (s as u8);
                pinned_mask |= (1u16 << (s as u16));
                break;
            };
        }
        (((*c).plan.reqs)[i]).slot = found;
    }
    let mut next_victim: usize = 0;
    for i in 0..n {
        if ((((*c).plan.reqs)[i]).slot != 255u8) {
            continue;
        };
        let mut d: u32 = (((*c).plan.reqs)[i]).desc;
        let mut dup: u8 = 255u8;
        for s in 0..((*c).active_slot_count as usize) {
            if (((*c).active_descs)[s] == d) {
                dup = (s as u8);
                break;
            };
        }
        if (dup != 255u8) {
            (((*c).plan.reqs)[i]).slot = dup;
            continue;
        };
        if ((*c).active_slot_count < (FRAG_MAX_SLOTS as u32)) {
            let mut s: usize = ((*c).active_slot_count as usize);
            ((*c).active_descs)[s] = d;
            (*c).active_slot_count += 1u32;
            pinned_mask |= (1u16 << (s as u16));
            (((*c).plan.reqs)[i]).slot = (s as u8);
        } else {
            while (next_victim < FRAG_MAX_SLOTS)
                && ((pinned_mask & (1u16 << (next_victim as u16))) != 0u16)
            {
                next_victim += 1;
            }
            let mut s: usize = if (next_victim < FRAG_MAX_SLOTS) {
                next_victim
            } else {
                0
            };
            ((*c).active_descs)[s] = d;
            (*c).evicted_mask |= (1u16 << (s as u16));
            pinned_mask |= (1u16 << (s as u16));
            (((*c).plan.reqs)[i]).slot = (s as u8);
            next_victim = (s + 1);
        };
    }
}

// apps/bgrep/fragments.blood:625
pub fn load_generation_mmap(mut c: &mut FragmentCache) -> Result<std_ReadMap, Errno> {
    Ok({
        let mut fd = (std_os_open(
            (*c).path.to_owned(),
            ((sys::O_RDONLY | sys::O_NONBLOCK) | std_os_o_nofollow()),
            0,
        ))?;

        let mut st = ((fd).fstat())?;
        let mut len = std_sys_stat_size(st);
        let mut max_len: i64 = ((((((HEADER_V2 + (MAX_ROWS_V2 * 8)) + (MAX_ROWS_V2 * ROW_V2))
            + MAX_DIR_BLOB_V2)
            + (MAX_DIRS_V2 * 8))
            + FOOTER_V2) as i64);
        if ((((std_sys_stat_mode(st) & 0xf000u16) != 0x8000u16)
            || (len < ((HEADER_V2 + FOOTER_V2) as i64)))
            || (len > max_len))
        {
            return Ok(std_ReadMap_empty());
        };
        let mut n: usize = (len as usize);
        let mut map: std_ReadMap = (std_os_mmap_ro_fd((fd).borrow(), n))?;
        let mut ok: bool = false;
        {
            let mut bytes: &[u8] = std_ReadMap_view_of(&map);
            if (bytes.len() == n)
                && (std_bytes_load_u64_le(bytes, 0) == MAGIC_V2)
                && (std_bytes_load_u64_le(bytes, 8) == (*c).root.dev)
                && (std_bytes_load_u64_le(bytes, 16) == (*c).root.ino)
                && (std_bytes_load_u64_le(bytes, 88) == std_hash_xxh64((&(bytes)[0..88]), MAGIC_V2))
            {
                let mut header_before: usize = std_bytes_load_u64_le(bytes, 24);
                let mut row_count: usize = (std_bytes_load_u32_le(bytes, 32) as usize);
                let mut table_len: usize = (std_bytes_load_u32_le(bytes, 36) as usize);
                let mut slot_count: u32 = std_bytes_load_u32_le(bytes, 40);
                let mut dir_off: usize = std_bytes_load_u64_le(bytes, 80);
                let mut rows_off: usize = (HEADER_V2 + (table_len * 4));
                let mut rows_end: usize = (rows_off + (row_count * ROW_V2));
                if (row_count <= MAX_ROWS_V2)
                    && (slot_count <= (FRAG_MAX_SLOTS as u32))
                    && (table_len > 0)
                    && ((table_len & (table_len - 1)) == 0)
                    && (rows_end <= (n - FOOTER_V2))
                    && (dir_off >= rows_end)
                    && (dir_off <= (n - FOOTER_V2))
                    && (std_bytes_load_u64_le(bytes, (n - FOOTER_V2))
                        == ((MAGIC_V2 ^ row_count) ^ dir_off))
                {
                    if let Some(written) = (stamp(&(std_sys_stat_mtime(st)))) {
                        (*c).written = written;
                        (*c).header_before = header_before;
                        (*c).row_count = row_count;
                        (*c).table_len = table_len;
                        (*c).table_mask = (table_len - 1);
                        (*c).rows_off = rows_off;
                        (*c).dir_section_off = dir_off;
                        (*c).active_slot_count = slot_count;
                        for s in 0..(slot_count as usize) {
                            ((*c).active_descs)[s] = std_bytes_load_u32_le(bytes, (48 + (s * 4)));
                        }
                        (*c).has_loaded = true;
                        ok = true;
                        let mut dir_avail: usize = ((n - FOOTER_V2) - dir_off);
                        if (*c).dir_snap_ok && (dir_avail >= DIR_HEADER) {
                            if (std_bytes_load_u32_le(bytes, dir_off) == DIR_MAGIC)
                                && (std_bytes_load_u64_le(bytes, (dir_off + 16))
                                    == (*c).dir_filter_sig)
                                && (std_bytes_load_u64_le(bytes, (dir_off + 24))
                                    == std_hash_xxh64(
                                        (&(bytes)[dir_off..(dir_off + 24)]),
                                        MAGIC_V2,
                                    ))
                            {
                                let mut dc: usize =
                                    (std_bytes_load_u32_le(bytes, (dir_off + 4)) as usize);
                                let mut dtl: usize =
                                    (std_bytes_load_u32_le(bytes, (dir_off + 8)) as usize);
                                let mut dblob: usize = ((dir_off + DIR_HEADER) + (dtl * 4));
                                if (dc <= MAX_DIRS_V2)
                                    && (dtl > 0)
                                    && ((dtl & (dtl - 1)) == 0)
                                    && (dblob <= (n - FOOTER_V2))
                                {
                                    (*c).dir_count = dc;
                                    (*c).dir_table_len = dtl;
                                    (*c).dir_table_mask = (dtl - 1);
                                    (*c).dir_blob_off = dblob;
                                    (*c).dir_blob_end = (n - FOOTER_V2);
                                    (*c).dir_has_loaded = true;
                                };
                            };
                        };
                    };
                };
            };
        };
        if !(ok) {
            let mut _closed: bool = match (|| -> Result<_, Errno> {
                Ok({
                    (std_ReadMap_close(map.clone()))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => false,
            };
            return Ok(std_ReadMap_empty());
        };
        map.clone()
    })
}

// apps/bgrep/fragments.blood:702
pub fn open_fragments(mut opts: &Options, mut e: &Engine) -> (Option<FragmentCache>, std_ReadMap) {
    if (std_sys_Env_var("BGREP_NO_CACHE") == Some("1".to_owned())) {
        return (None, std_ReadMap_empty());
    };
    let mut enabled: bool =
        ((*opts).cache).unwrap_or_else(|| (std_sys_Env_var("BGREP_CACHE") == Some("1".to_owned())));
    if (((((((((((((((((((!(enabled) || (std_os_target_os() >= 2))
        || (((*opts).roots).len() != 1))
        || (*opts).search_zip)
        || (*opts).text)
        || (*opts).binary)
        || (*opts).invert)
        || (*opts).passthru)
        || (*opts).include_zero)
        || (*opts).null_data)
        || (*opts).multiline)
        || (*opts).json)
        || (*opts).stats)
        || (*opts).crlf)
        || Options_is_sorted(&(*opts)))
        || !(matches!((*opts).encoding, Encoding::Auto)))
        || (*opts).follow)
        || (matches!((*opts).mode, Mode::Files)))
        || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
        || is_early_stream(&(*opts), file_shape(&(*opts))))
    {
        return (None, std_ReadMap_empty());
    };
    let Some(plan) = (fragment_plan_opts(&(*e), query_no_unicode(&(*opts)))) else {
        return (None, std_ReadMap_empty());
    };
    let Some(dir) = (cache_dir()) else {
        return (None, std_ReadMap_empty());
    };
    let mut root_path: &[u8] = (((*opts).roots)[0]).as_slice();
    let Some(st) = ((stat_at_bytes(root_path, 0)).ok()) else {
        return (None, std_ReadMap_empty());
    };
    if ((std_sys_stat_mode(st) & 0xf000u16) != 0x4000u16) {
        return (None, std_ReadMap_empty());
    };
    let mut root = DevIno {
        dev: std_sys_stat_dev(st),
        ino: std_sys_stat_ino(st),
    };
    let mut path = format!("{}/fragments-{}-{}.v2.bin", dir, root.dev, root.ino);
    let mut now = std_time_wall_ns();
    if (now <= 0) {
        return (None, std_ReadMap_empty());
    };
    let mut before = (((now as usize) / 1_000_000_000) * 1_000_000_000);
    let (dir_snap_ok, dir_filter_sig) = compute_dir_filter_sig(&(*opts), root_path, before);
    let mut cache = FragmentCache {
        path: path.to_owned(),
        root: root,
        plan: plan,
        before: before,
        written: 0,
        header_before: 0,
        row_count: 0,
        table_len: 0,
        table_mask: 0,
        rows_off: 0,
        dir_section_off: 0,
        dir_snap_ok: dir_snap_ok,
        dir_filter_sig: dir_filter_sig,
        dir_has_loaded: false,
        dir_count: 0,
        dir_table_len: 0,
        dir_table_mask: 0,
        dir_blob_off: 0,
        dir_blob_end: 0,
        active_slot_count: 0u32,
        active_descs: [0u32; 8],
        evicted_mask: 0u16,
        has_loaded: false,
    };
    let mut map: std_ReadMap =
        match (|| -> Result<_, Errno> { Ok({ (load_generation_mmap(&mut (cache)))? }) })() {
            Ok(value) => value,
            Err(Errno { .. }) => std_ReadMap_empty(),
        };
    if !(cache.has_loaded) {
        prune_cache_dir(&(dir), &(cache.path));
    };
    resolve_plan_slots(&mut (cache));
    (Some(cache.clone()), map.clone())
}
