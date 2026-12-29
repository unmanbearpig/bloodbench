// Ported from apps/bgrep/fragments/write.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/fragments/write.blood:4
pub fn push_row_v2(
    mut dst: &mut Bytes,
    mut ino: usize,
    mut modified: usize,
    mut changed: usize,
    mut size_flags: u32,
    mut valid_slots: u16,
    mut bits: [u32; 8],
) -> () {
    let mut tag: u16 = compute_row_tag(
        ino,
        modified,
        changed,
        size_flags,
        valid_slots,
        (bits)[0],
        (bits)[1],
        (bits)[2],
        (bits)[3],
        (bits)[4],
        (bits)[5],
        (bits)[6],
        (bits)[7],
    );
    (*dst).push_u64_le(ino);
    (*dst).push_u64_le(modified);
    (*dst).push_u64_le(changed);
    (*dst).push_u32_le(size_flags);
    (*dst).push_u16_le(valid_slots);
    (*dst).push_u16_le(tag);
    for s in 0..FRAG_MAX_SLOTS {
        (*dst).push_u32_le((bits)[s]);
    }
}

// apps/bgrep/fragments/write.blood:24
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FragmentAccum {
    pub active: bool,
    pub valid: u16,
    pub need_mask: u16,
    pub bits: [u32; 8],
}

// apps/bgrep/fragments/write.blood:31
pub fn FragmentAccum_begin(
    mut c: &FragmentCache,
    mut frag_bytes: &[u8],
    mut existing_pos: usize,
) -> FragmentAccum {
    let mut valid: u16 = 0u16;
    let mut bits: [u32; 8] = [0u32; 8];
    if (existing_pos > 0) && ((existing_pos + ROW_V2) <= frag_bytes.len()) {
        valid = (((std_bytes_load_u32_le(frag_bytes, (existing_pos + 28)) & 0xFFFFu32) as u16)
            & (0xFFFFu16 ^ (*c).evicted_mask));
        for s in 0..FRAG_MAX_SLOTS {
            if ((valid & (1u16 << (s as u16))) != 0u16) {
                (bits)[s] = std_bytes_load_u32_le(frag_bytes, ((existing_pos + 32) + (s * 4)));
            };
        }
    };
    let mut need_mask: u16 = 0u16;
    let mut n: usize = ((*c).plan.count as usize);
    for i in 0..n {
        let mut s: u16 = ((((*c).plan.reqs)[i]).slot as u16);
        let mut bit: u16 = (1u16 << s);
        if ((valid & bit) == 0u16) {
            need_mask |= bit;
        };
    }
    FragmentAccum {
        active: true,
        valid: valid,
        need_mask: need_mask,
        bits: bits,
    }
}

// apps/bgrep/fragments/write.blood:52
pub fn FragmentAccum_feed(
    mut acc: &mut FragmentAccum,
    mut c: &FragmentCache,
    mut chunk: &[u8],
) -> () {
    if ((!((*acc).active) || ((*acc).need_mask == 0u16)) || (chunk.len() < 3)) {
        return ();
    };
    let mut n: usize = ((*c).plan.count as usize);
    for i in 0..n {
        let mut s: usize = ((((*c).plan.reqs)[i]).slot as usize);
        let mut bit: u16 = (1u16 << (s as u16));
        if (((*acc).need_mask & bit) != 0u16) {
            ((*acc).bits)[s] =
                (((*acc).bits)[s] | partition_bits32(chunk, (((*c).plan.reqs)[i]).desc));
        };
    }
}

// apps/bgrep/fragments/write.blood:64
pub fn FragmentAccum_commit(
    mut acc: FragmentAccum,
    mut log: &mut FragmentLog,
    mut k: FragmentKey,
) -> () {
    if (!(acc.active) || (((*log).rows).len() >= (ROW_V2 * MAX_ROWS_V2))) {
        return ();
    };
    let mut valid: u16 = (acc.valid | acc.need_mask);
    push_row_v2(
        &mut ((*log).rows),
        k.ino,
        k.modified,
        k.changed,
        k.size,
        valid,
        acc.bits,
    );
    (*log).dirty = true;
}

// apps/bgrep/fragments/write.blood:71
pub fn learn_fragment_row(
    mut c: &FragmentCache,
    mut frag_bytes: &[u8],
    mut log: &mut FragmentLog,
    mut k: FragmentKey,
    mut existing_pos: usize,
    mut data: &[u8],
    mut binary: bool,
) -> () {
    if (((*log).rows).len() >= (ROW_V2 * MAX_ROWS_V2)) {
        return ();
    };
    let mut size_flags: u32 = if binary {
        (k.size | BINARY_ROW)
    } else {
        k.size
    };
    let mut valid: u16 = 0u16;
    let mut bits: [u32; 8] = [0u32; 8];
    if !(binary) {
        if (existing_pos > 0) && ((existing_pos + ROW_V2) <= frag_bytes.len()) {
            valid = (((std_bytes_load_u32_le(frag_bytes, (existing_pos + 28)) & 0xFFFFu32) as u16)
                & (0xFFFFu16 ^ (*c).evicted_mask));
            for s in 0..FRAG_MAX_SLOTS {
                if ((valid & (1u16 << (s as u16))) != 0u16) {
                    (bits)[s] = std_bytes_load_u32_le(frag_bytes, ((existing_pos + 32) + (s * 4)));
                };
            }
        };
        let mut n: usize = ((*c).plan.count as usize);
        for i in 0..n {
            let mut s: usize = ((((*c).plan.reqs)[i]).slot as usize);
            let mut bit: u16 = (1u16 << (s as u16));
            if ((valid & bit) == 0u16) {
                (bits)[s] = partition_bits32(data, (((*c).plan.reqs)[i]).desc);
                valid |= bit;
            };
        }
    };
    push_row_v2(
        &mut ((*log).rows),
        k.ino,
        k.modified,
        k.changed,
        size_flags,
        valid,
        bits,
    );
    (*log).dirty = true;
}

// apps/bgrep/fragments/write.blood:103
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum FragmentProbe {
    Skip,
    Search,
    Learn { existing_pos: usize },
}

// apps/bgrep/fragments/write.blood:109
pub fn probe_fragments(
    mut c: &FragmentCache,
    mut frag_bytes: &[u8],
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
) -> FragmentProbe {
    if ((!((*c).has_loaded) || ((*c).table_len == 0)) || (frag_bytes.len() == 0)) {
        return FragmentProbe::Learn { existing_pos: 0 };
    };
    let mut st = std_sys_zero_stat();
    if let Err(_) = ((*dir).fstatat_in(&(*names), off, len, &mut (st), sys::AT_SYMLINK_NOFOLLOW)) {
        return FragmentProbe::Search;
    };
    let Some(k) = (fragment_key(&(*c), st)) else {
        return FragmentProbe::Search;
    };
    if ((((k.modified >= (*c).written) || (k.changed >= (*c).written))
        || (k.modified >= (*c).header_before))
        || (k.changed >= (*c).header_before))
    {
        return FragmentProbe::Learn { existing_pos: 0 };
    };
    let mut mask: usize = (*c).table_mask;
    let mut i: usize = slot_idx(k.ino, mask);
    for _probe in 0..32 {
        let mut entry: u32 = std_bytes_load_u32_le(frag_bytes, (HEADER_V2 + (i * 4)));
        if (entry == 0u32) {
            break;
        };
        if ((entry as usize) > (*c).row_count) {
            return FragmentProbe::Learn { existing_pos: 0 };
        };
        let mut p: usize = ((*c).rows_off + (((entry as usize) - 1) * ROW_V2));
        if ((p + ROW_V2) > frag_bytes.len()) {
            return FragmentProbe::Learn { existing_pos: 0 };
        };
        if (std_bytes_load_u64_le(frag_bytes, p) == k.ino) {
            if (std_bytes_load_u64_le(frag_bytes, (p + 8)) == k.modified)
                && (std_bytes_load_u64_le(frag_bytes, (p + 16)) == k.changed)
                && ((std_bytes_load_u32_le(frag_bytes, (p + 24)) & (BINARY_ROW - 1)) == k.size)
                && row_tag_ok(frag_bytes, p)
            {
                if ((std_bytes_load_u32_le(frag_bytes, (p + 24)) & BINARY_ROW) != 0u32) {
                    return FragmentProbe::Skip;
                };
                let mut valid: u16 = (((std_bytes_load_u32_le(frag_bytes, (p + 28)) & 0xFFFFu32)
                    as u16)
                    & (0xFFFFu16 ^ (*c).evicted_mask));
                let mut n: usize = ((*c).plan.count as usize);
                if (*c).plan.is_and {
                    let mut missing: bool = false;
                    for r in 0..n {
                        let mut req: TrigramReq = ((*c).plan.reqs)[r];
                        let mut s: usize = (req.slot as usize);
                        if ((valid & (1u16 << (s as u16))) != 0u16) {
                            if ((std_bytes_load_u32_le(frag_bytes, ((p + 32) + (s * 4))) & req.bit)
                                == 0u32)
                            {
                                return FragmentProbe::Skip;
                            };
                        } else {
                            missing = true;
                        };
                    }
                    return if missing {
                        FragmentProbe::Learn { existing_pos: p }
                    } else {
                        FragmentProbe::Search
                    };
                } else {
                    let mut missing: bool = false;
                    let mut any_hit: bool = false;
                    for r in 0..n {
                        let mut req: TrigramReq = ((*c).plan.reqs)[r];
                        let mut s: usize = (req.slot as usize);
                        if ((valid & (1u16 << (s as u16))) != 0u16) {
                            if ((std_bytes_load_u32_le(frag_bytes, ((p + 32) + (s * 4))) & req.bit)
                                != 0u32)
                            {
                                any_hit = true;
                            };
                        } else {
                            missing = true;
                        };
                    }
                    if missing {
                        return FragmentProbe::Learn { existing_pos: p };
                    };
                    return if any_hit {
                        FragmentProbe::Search
                    } else {
                        FragmentProbe::Skip
                    };
                };
            };
            return FragmentProbe::Learn { existing_pos: 0 };
        };
        i = ((i + 1) & mask);
    }
    FragmentProbe::Learn { existing_pos: 0 }
}

// apps/bgrep/fragments/write.blood:184
pub fn probe_dir_snap(
    mut c: &FragmentCache,
    mut frag_bytes: &[u8],
    mut dir: &std_os_DirFd,
    mut dig_sig: usize,
    mut names: &mut Bytes,
    mut subs: &mut Vec<walk_RawDirItem>,
    mut kept_files: &mut Vec<walk_RawDirItem>,
) -> bool {
    (*subs).clear();
    (*kept_files).clear();
    if (((!((*c).dir_has_loaded) || !((*c).dir_snap_ok)) || ((*c).dir_table_len == 0))
        || (frag_bytes.len() == 0))
    {
        return false;
    };
    let Some(st) = ((((*dir).borrow()).fstat()).ok()) else {
        return false;
    };
    if ((std_sys_stat_dev(st) != (*c).root.dev)
        || ((std_sys_stat_mode(st) & 0xf000u16) != 0x4000u16))
    {
        return false;
    };
    let mut ino: usize = std_sys_stat_ino(st);
    if (ino == 0) {
        return false;
    };
    let Some(mtime) = (stamp(&(std_sys_stat_mtime(st)))) else {
        return false;
    };
    let Some(ctime) = (stamp(&(std_sys_stat_ctime(st)))) else {
        return false;
    };
    if ((((((mtime >= (*c).before) || (ctime >= (*c).before)) || (mtime >= (*c).written))
        || (ctime >= (*c).written))
        || (mtime >= (*c).header_before))
        || (ctime >= (*c).header_before))
    {
        return false;
    };
    let mut tab_off: usize = ((*c).dir_section_off + DIR_HEADER);
    let mut mask: usize = (*c).dir_table_mask;
    let mut i: usize = slot_idx(ino, mask);
    for _probe in 0..32 {
        let mut entry: u32 = std_bytes_load_u32_le(frag_bytes, (tab_off + (i * 4)));
        if (entry == 0u32) {
            return false;
        };
        let mut p: usize = ((*c).dir_blob_off + ((entry as usize) - 1));
        if ((p + DIR_REC_HDR) > (*c).dir_blob_end) {
            return false;
        };
        if (std_bytes_load_u64_le(frag_bytes, p) == ino) {
            if (((std_bytes_load_u64_le(frag_bytes, (p + 8)) != mtime)
                || (std_bytes_load_u64_le(frag_bytes, (p + 16)) != ctime))
                || (std_bytes_load_u64_le(frag_bytes, (p + 24)) != dig_sig))
            {
                return false;
            };
            let mut n_subs: u32 = std_bytes_load_u32_le(frag_bytes, (p + 32));
            let mut n_files: u32 = std_bytes_load_u32_le(frag_bytes, (p + 36));
            let mut names_len: u32 = std_bytes_load_u32_le(frag_bytes, (p + 40));
            let mut tag: u32 = std_bytes_load_u32_le(frag_bytes, (p + 44));
            let mut pay_start: usize = (p + DIR_REC_HDR);
            let mut pay_end: usize = (pay_start + (names_len as usize));
            if (pay_end > (*c).dir_blob_end) {
                return false;
            };
            let mut payload: &[u8] = (&(frag_bytes)[pay_start..pay_end]);
            if (compute_dir_tag(
                ino, mtime, ctime, dig_sig, n_subs, n_files, names_len, payload,
            ) != tag)
            {
                return false;
            };
            let mut cur: usize = 0;
            for _s in 0..(n_subs as usize) {
                if (cur >= payload.len()) {
                    (*subs).clear();
                    (*kept_files).clear();
                    return false;
                };
                let mut z: usize = std_bytes_find_byte(&(payload), cur, payload.len(), 0u8);
                if ((z >= payload.len()) || (z == cur)) {
                    (*subs).clear();
                    (*kept_files).clear();
                    return false;
                };
                (*subs).push(walk_RawDirItem {
                    off: (cur as u32),
                    len: ((z - cur) as u32),
                    kind: std_sys_FileKind::Dir,
                    hidden: false,
                    ino: 0usize,
                    meta: BulkMeta {
                        present: false,
                        size: 0,
                        disk: 0,
                        mtime_ns: 0,
                        mode: 0,
                    },
                });
                cur = (z + 1);
            }
            for _f in 0..(n_files as usize) {
                if (cur >= payload.len()) {
                    (*subs).clear();
                    (*kept_files).clear();
                    return false;
                };
                let mut z: usize = std_bytes_find_byte(&(payload), cur, payload.len(), 0u8);
                if ((z >= payload.len()) || (z == cur)) {
                    (*subs).clear();
                    (*kept_files).clear();
                    return false;
                };
                (*kept_files).push(walk_RawDirItem {
                    off: (cur as u32),
                    len: ((z - cur) as u32),
                    kind: std_sys_FileKind::File,
                    hidden: false,
                    ino: 0usize,
                    meta: BulkMeta {
                        present: false,
                        size: 0,
                        disk: 0,
                        mtime_ns: 0,
                        mode: 0,
                    },
                });
                cur = (z + 1);
            }
            if (cur != payload.len()) {
                (*subs).clear();
                (*kept_files).clear();
                return false;
            };
            (*names).clear();
            (*names).extend_from_slice(payload);
            return true;
        };
        i = ((i + 1) & mask);
    }
    false
}

// apps/bgrep/fragments/write.blood:249
pub fn record_dir_snap(
    mut c: &FragmentCache,
    mut log: &mut FragmentLog,
    mut dir: &std_os_DirFd,
    mut dig_sig: usize,
    mut names: &Bytes,
    mut subs: &[walk_RawDirItem],
    mut kept_files: &[walk_RawDirItem],
) -> () {
    if (!((*c).dir_snap_ok) || (((*log).dir_rows).len() >= MAX_DIR_BLOB_V2)) {
        return ();
    };
    let Some(st) = ((((*dir).borrow()).fstat()).ok()) else {
        return ();
    };
    if ((std_sys_stat_dev(st) != (*c).root.dev)
        || ((std_sys_stat_mode(st) & 0xf000u16) != 0x4000u16))
    {
        return ();
    };
    let mut ino: usize = std_sys_stat_ino(st);
    if (ino == 0) {
        return ();
    };
    let Some(mtime) = (stamp(&(std_sys_stat_mtime(st)))) else {
        return ();
    };
    let Some(ctime) = (stamp(&(std_sys_stat_ctime(st)))) else {
        return ();
    };
    if ((mtime >= (*c).before) || (ctime >= (*c).before)) {
        return ();
    };
    for sp in (kept_files).iter().cloned() {
        if !(matches!(sp.kind, std_sys_FileKind::File)) {
            return ();
        };
    }
    let mut nv: &[u8] = (*names).as_slice();
    let mut pay_len: usize = 0;
    for sp in (subs).iter().cloned() {
        pay_len += ((sp.len as usize) + 1);
    }
    for sp in (kept_files).iter().cloned() {
        pay_len += ((sp.len as usize) + 1);
    }
    if (pay_len > 0x00FF_FFFFusize) {
        return ();
    };
    let mut payload = Vec::<u8>::with_capacity(pay_len);
    for sp in (subs).iter().cloned() {
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        (payload).extend_from_slice(&(&(nv)[off..(off + len)]));
        (payload).push(0u8);
    }
    for sp in (kept_files).iter().cloned() {
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        (payload).extend_from_slice(&(&(nv)[off..(off + len)]));
        (payload).push(0u8);
    }
    let mut n_subs: u32 = (subs.len() as u32);
    let mut n_files: u32 = (kept_files.len() as u32);
    let mut names_len: u32 = ((payload).len() as u32);
    let mut tag: u32 = compute_dir_tag(
        ino,
        mtime,
        ctime,
        dig_sig,
        n_subs,
        n_files,
        names_len,
        &((payload).as_slice()),
    );
    ((*log).dir_rows).push_u64_le(ino);
    ((*log).dir_rows).push_u64_le(mtime);
    ((*log).dir_rows).push_u64_le(ctime);
    ((*log).dir_rows).push_u64_le(dig_sig);
    ((*log).dir_rows).push_u32_le(n_subs);
    ((*log).dir_rows).push_u32_le(n_files);
    ((*log).dir_rows).push_u32_le(names_len);
    ((*log).dir_rows).push_u32_le(tag);
    ((*log).dir_rows).extend_from_slice(&((payload).as_slice()));
    (*log).dirty = true;
}

// apps/bgrep/fragments/write.blood:302
pub fn next_pow2_min(mut n: usize) -> usize {
    let mut cap: usize = 16;
    while (cap < n) {
        cap = (cap * 2);
    }
    cap
}

// apps/bgrep/fragments/write.blood:310
pub const CACHE_MAX_FILES: usize = 32;

// apps/bgrep/fragments/write.blood:316
pub fn prune_cache_dir(mut dir: &str, mut keep: &str) -> () {
    if !(cache_dir_is_safe_dir(dir)) {
        return ();
    };
    let mut entries: Vec<std_sys_DirEntry> =
        match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_list(dir))? }) })() {
            Ok(value) => value,
            Err(IoError { .. }) => return (),
        };
    let mut paths: Vec<String> = vec![];
    let mut written: Vec<usize> = vec![];
    for ent in (entries).iter().cloned() {
        if ((!(matches!(ent.kind, std_sys_FileKind::File))
            || !((ent.name).starts_with("fragments-")))
            || !((ent.name).ends_with(".bin")))
        {
            continue;
        };
        let mut p: String = format!("{}/{}", dir, ent.name);
        if (p == keep) {
            continue;
        };
        if !((ent.name).ends_with(".v2.bin")) {
            let mut _removed: bool = match (|| -> Result<_, IoError> {
                Ok({
                    (std_sys_Fs_remove(&(p)))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(IoError { .. }) => false,
            };
            continue;
        };
        let Some(st) = ((stat_at_bytes((p).as_bytes(), sys::AT_SYMLINK_NOFOLLOW)).ok()) else {
            continue;
        };
        (paths).push(p.to_owned());
        (written).push((stamp(&(std_sys_stat_mtime(st)))).unwrap_or_else(|| 0usize));
    }
    let mut n: usize = (paths).len();
    if (n < CACHE_MAX_FILES) {
        return ();
    };
    let mut gone: Vec<bool> = vec![false; n];
    for _k in 0..(n - (CACHE_MAX_FILES - 1)) {
        let mut oldest: usize = n;
        for i in 0..n {
            if !((gone)[i]) && ((oldest == n) || ((written)[i] < (written)[oldest])) {
                oldest = i;
            };
        }
        if (oldest == n) {
            break;
        };
        (gone)[oldest] = true;
        let mut _removed: bool = match (|| -> Result<_, IoError> {
            Ok({
                (std_sys_Fs_remove(&((paths)[oldest])))?;
                true
            })
        })() {
            Ok(value) => value,
            Err(IoError { .. }) => false,
        };
    }
}

// apps/bgrep/fragments/write.blood:348
pub fn cache_dir_is_safe_dir(mut dir: &str) -> bool {
    if ((*dir).len() == 0) {
        return false;
    };
    let mut st = (stat_at_bytes((dir).as_bytes(), sys::AT_SYMLINK_NOFOLLOW)).ok();
    match st {
        Some(s) => ((std_sys_stat_mode(s) & 0xf000u16) == 0x4000u16),
        None => false,
    }
}

// apps/bgrep/fragments/write.blood:358
pub fn merge_dir_records(
    mut src: &[u8],
    mut dir_blob: &mut Bytes,
    mut dir_slots: &mut Vec<u32>,
    mut dir_mask: usize,
    mut dir_count: &mut usize,
) -> () {
    let mut pos: usize = 0;
    while ((pos + DIR_REC_HDR) <= src.len()) && ((*dir_count) < MAX_DIRS_V2) {
        let mut ino: usize = std_bytes_load_u64_le(src, pos);
        let mut names_len: usize = (std_bytes_load_u32_le(src, (pos + 40)) as usize);
        let mut rec_len: usize = (DIR_REC_HDR + names_len);
        if ((pos + rec_len) > src.len()) {
            break;
        };
        if (((*dir_blob).len() + rec_len) <= MAX_DIR_BLOB_V2) {
            let mut si: usize = slot_idx(ino, dir_mask);
            for _probe in 0..32 {
                let mut cur: u32 = (*dir_slots)[si];
                if (cur == 0u32) {
                    let mut boff: usize = (*dir_blob).len();
                    if ((boff + 1) <= 0xFFFF_FFFFusize) {
                        (*dir_blob).extend_from_slice(&(&(src)[pos..(pos + rec_len)]));
                        (*dir_slots)[si] = ((boff + 1) as u32);
                        (*dir_count) += 1;
                    };
                    break;
                };
                let mut existing_off: usize = ((cur as usize) - 1);
                if (std_bytes_load_u64_le(&((*dir_blob).as_slice()), existing_off) == ino) {
                    break;
                };
                si = ((si + 1) & dir_mask);
            }
        };
        pos += rec_len;
    }
}

// apps/bgrep/fragments/write.blood:390
pub fn save_fragments(mut c: &FragmentCache, mut frag_bytes: &[u8], mut log: &FragmentLog) -> () {
    if !((*log).dirty) {
        return ();
    };
    let mut upd_bytes: &[u8] = ((*log).rows).as_slice();
    if ((upd_bytes.len() % ROW_V2) != 0) {
        return ();
    };
    let mut upd_count: usize = (upd_bytes.len() / ROW_V2);
    let mut old_count: usize = if (*c).has_loaded && (frag_bytes.len() > 0) {
        (*c).row_count
    } else {
        0
    };
    let mut est_rows: usize = (if (upd_count > old_count) {
        upd_count
    } else {
        old_count
    } + (if (old_count > 0) && (upd_count > 0) {
        ((old_count / 4) + (upd_count / 4))
    } else {
        0
    }));
    if (est_rows < upd_count) {
        est_rows = upd_count;
    };
    if (est_rows > MAX_ROWS_V2) {
        est_rows = MAX_ROWS_V2;
    };
    if (est_rows == 0) {
        return ();
    };
    let mut table_len: usize = next_pow2_min((est_rows * 2));
    let mut table_mask: usize = (table_len - 1);
    let mut slots: Vec<u32> = vec![0u32; table_len];
    let mut merged = Vec::<u8>::with_capacity((est_rows * ROW_V2));
    let mut row_count: usize = 0;
    for idx in 0..upd_count {
        if (row_count >= MAX_ROWS_V2) {
            break;
        };
        let mut p: usize = (idx * ROW_V2);
        let mut ino: usize = std_bytes_load_u64_le(upd_bytes, p);
        let mut si: usize = slot_idx(ino, table_mask);
        for _probe in 0..32 {
            let mut cur: u32 = (slots)[si];
            if (cur == 0u32) {
                (merged).extend_from_slice(&(&(upd_bytes)[p..(p + ROW_V2)]));
                row_count += 1;
                (slots)[si] = (row_count as u32);
                break;
            };
            let mut mp: usize = (((cur as usize) - 1) * ROW_V2);
            if (std_bytes_load_u64_le(&((merged).as_slice()), mp) == ino) {
                break;
            };
            si = ((si + 1) & table_mask);
        }
    }
    if (*c).has_loaded
        && (old_count > 0)
        && (frag_bytes.len() >= ((*c).rows_off + (old_count * ROW_V2)))
    {
        let mut keep_mask: u16 = (0xFFFFu16 ^ (*c).evicted_mask);
        for idx in 0..old_count {
            if (row_count >= MAX_ROWS_V2) {
                break;
            };
            let mut p: usize = ((*c).rows_off + (idx * ROW_V2));
            if !(row_tag_ok(frag_bytes, p)) {
                continue;
            };
            let mut ino: usize = std_bytes_load_u64_le(frag_bytes, p);
            let mut si: usize = slot_idx(ino, table_mask);
            for _probe in 0..32 {
                let mut cur: u32 = (slots)[si];
                if (cur == 0u32) {
                    if ((*c).evicted_mask == 0u16) {
                        (merged).extend_from_slice(&(&(frag_bytes)[p..(p + ROW_V2)]));
                    } else {
                        let mut m: usize = std_bytes_load_u64_le(frag_bytes, (p + 8));
                        let mut ch: usize = std_bytes_load_u64_le(frag_bytes, (p + 16));
                        let mut sf: u32 = std_bytes_load_u32_le(frag_bytes, (p + 24));
                        let mut vs: u16 = (((std_bytes_load_u32_le(frag_bytes, (p + 28))
                            & 0xFFFFu32) as u16)
                            & keep_mask);
                        let mut bits: [u32; 8] = [0u32; 8];
                        for s in 0..FRAG_MAX_SLOTS {
                            if ((vs & (1u16 << (s as u16))) != 0u16) {
                                (bits)[s] = std_bytes_load_u32_le(frag_bytes, ((p + 32) + (s * 4)));
                            };
                        }
                        push_row_v2(&mut (merged), ino, m, ch, sf, vs, bits);
                    };
                    row_count += 1;
                    (slots)[si] = (row_count as u32);
                    break;
                };
                let mut mp: usize = (((cur as usize) - 1) * ROW_V2);
                if (std_bytes_load_u64_le(&((merged).as_slice()), mp) == ino) {
                    break;
                };
                si = ((si + 1) & table_mask);
            }
        }
    };
    if (row_count == 0) {
        return ();
    };
    let mut final_tlen: usize = next_pow2_min((row_count * 2));
    if (final_tlen < table_len) {
        let mut fmask: usize = (final_tlen - 1);
        let mut fslots: Vec<u32> = vec![0u32; final_tlen];
        let mut mv: &[u8] = (merged).as_slice();
        for r in 0..row_count {
            let mut ino: usize = std_bytes_load_u64_le(mv, (r * ROW_V2));
            let mut si: usize = slot_idx(ino, fmask);
            for _probe in 0..32 {
                if ((fslots)[si] == 0u32) {
                    (fslots)[si] = ((r + 1) as u32);
                    break;
                };
                si = ((si + 1) & fmask);
            }
        }
        table_len = final_tlen;
        slots = fslots.clone();
    };
    let mut dir_blob = Vec::<u8>::new();
    let mut dir_slots: Vec<u32> = vec![];
    let mut dir_count: usize = 0;
    let mut dir_tlen: usize = 0;
    if (*c).dir_snap_ok && ((((*log).dir_rows).len() > 0) || (*c).dir_has_loaded) {
        let mut est_dirs: usize = (((if (*c).dir_has_loaded {
            (*c).dir_count
        } else {
            0
        }) + (((*log).dir_rows).len() / 64))
            + 16);
        if (est_dirs > MAX_DIRS_V2) {
            est_dirs = MAX_DIRS_V2;
        };
        dir_tlen = next_pow2_min((est_dirs * 2));
        let mut dir_mask: usize = (dir_tlen - 1);
        dir_slots = vec![0u32; dir_tlen];
        if (((*log).dir_rows).len() > 0) {
            merge_dir_records(
                &(((*log).dir_rows).as_slice()),
                &mut (dir_blob),
                &mut (dir_slots),
                dir_mask,
                &mut (dir_count),
            );
        };
        if (*c).dir_has_loaded
            && ((*c).dir_blob_end > (*c).dir_blob_off)
            && ((*c).dir_blob_end <= frag_bytes.len())
        {
            merge_dir_records(
                &(&(frag_bytes)[(*c).dir_blob_off..(*c).dir_blob_end]),
                &mut (dir_blob),
                &mut (dir_slots),
                dir_mask,
                &mut (dir_count),
            );
        };
        if (dir_count > 0) {
            let mut compact_dtlen: usize = next_pow2_min((dir_count * 2));
            if (compact_dtlen < dir_tlen) {
                let mut cmask: usize = (compact_dtlen - 1);
                let mut cslots: Vec<u32> = vec![0u32; compact_dtlen];
                let mut dbv: &[u8] = (dir_blob).as_slice();
                let mut pos: usize = 0;
                while ((pos + DIR_REC_HDR) <= dbv.len()) {
                    let mut ino: usize = std_bytes_load_u64_le(dbv, pos);
                    let mut nlen: usize = (std_bytes_load_u32_le(dbv, (pos + 40)) as usize);
                    let mut rlen: usize = (DIR_REC_HDR + nlen);
                    if ((pos + rlen) > dbv.len()) {
                        break;
                    };
                    let mut si: usize = slot_idx(ino, cmask);
                    for _probe in 0..32 {
                        if ((cslots)[si] == 0u32) {
                            (cslots)[si] = ((pos + 1) as u32);
                            break;
                        };
                        si = ((si + 1) & cmask);
                    }
                    pos += rlen;
                }
                dir_tlen = compact_dtlen;
                dir_slots = cslots.clone();
            };
        };
    };
    let mut dir_off: usize = ((HEADER_V2 + (table_len * 4)) + (row_count * ROW_V2));
    let mut dir_sec_len: usize = if (dir_count > 0) {
        ((DIR_HEADER + (dir_tlen * 4)) + (dir_blob).len())
    } else {
        0
    };
    let mut total_len: usize = ((dir_off + dir_sec_len) + FOOTER_V2);
    let mut out = Vec::<u8>::with_capacity(total_len);
    (out).push_u64_le(MAGIC_V2);
    (out).push_u64_le((*c).root.dev);
    (out).push_u64_le((*c).root.ino);
    (out).push_u64_le((*c).before);
    (out).push_u32_le((row_count as u32));
    (out).push_u32_le((table_len as u32));
    (out).push_u32_le((*c).active_slot_count);
    (out).push_u32_le(1u32);
    for s in 0..FRAG_MAX_SLOTS {
        (out).push_u32_le(((*c).active_descs)[s]);
    }
    (out).push_u64_le(dir_off);
    let mut hdr_crc: usize = std_hash_xxh64((&((out).as_slice())[0..88]), MAGIC_V2);
    (out).push_u64_le(hdr_crc);
    for i in 0..table_len {
        (out).push_u32_le((slots)[i]);
    }
    (out).extend_from_slice(&((merged).as_slice()));
    if (dir_count > 0) {
        let mut dh_start: usize = (out).len();
        (out).push_u32_le(DIR_MAGIC);
        (out).push_u32_le((dir_count as u32));
        (out).push_u32_le((dir_tlen as u32));
        (out).push_u32_le(0u32);
        (out).push_u64_le((*c).dir_filter_sig);
        let mut dh_crc: usize =
            std_hash_xxh64((&((out).as_slice())[dh_start..(dh_start + 24)]), MAGIC_V2);
        (out).push_u64_le(dh_crc);
        for i in 0..dir_tlen {
            (out).push_u32_le((dir_slots)[i]);
        }
        (out).extend_from_slice(&((dir_blob).as_slice()));
    };
    (out).push_u64_le(((MAGIC_V2 ^ row_count) ^ dir_off));
    let mut dir = (std_path_parent_in(std_path_host_flavor(), (*c).path.to_owned()))
        .unwrap_or_else(|| "".to_owned());
    let mut _created: bool = match (|| -> Result<_, Errno> {
        Ok({
            (std_os_mkdir_all(dir.clone()))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => false,
    };
    if !(cache_dir_is_safe_dir(&(dir))) {
        return ();
    };
    let mut _saved: bool = match (|| -> Result<_, Errno> {
        Ok({
            (std_os_replace_file((*c).path.to_owned(), (out).as_slice(), ()))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => false,
    };
}
