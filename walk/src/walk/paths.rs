// Ported from pkg/walk/walk/paths.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/walk/paths.blood:4
pub fn raw_bytes_from_str(mut s: &str) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity((*s).len());
    (b).extend_from_slice((s).as_bytes());
    b.clone()
}

// pkg/walk/walk/paths.blood:10
pub fn raw_bytes_from_slice(mut s: &[u8]) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(s.len());
    (b).extend_from_slice(s);
    b.clone()
}

// pkg/walk/walk/paths.blood:16
pub fn raw_bytes_from_slice_p1(mut s: &[u8]) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity((s.len() + 1usize));
    (b).extend_from_slice(s);
    b.clone()
}

// pkg/walk/walk/paths.blood:20
#[inline]
pub fn eq_ascii_ci_byte(mut a: u8, mut b: u8) -> bool {
    let mut la: u8 = if (a >= 65u8) && (a <= 90u8) {
        (a + 32u8)
    } else {
        a
    };
    let mut lb: u8 = if (b >= 65u8) && (b <= 90u8) {
        (b + 32u8)
    } else {
        b
    };
    (la == lb)
}

// pkg/walk/walk/paths.blood:27
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum WinRootKind {
    None,
    DriveAbs,
    DriveRel,
    UncShare,
    Verbatim,
}

// pkg/walk/walk/paths.blood:36
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct WinRoot {
    pub kind: WinRootKind,
    pub root_len: usize,
}

// pkg/walk/walk/paths.blood:44
pub fn win_unc_share_end(mut p: &[u8], mut start: usize, mut allow_fwd: bool) -> usize {
    let mut i: usize = start;
    let mut s_start: usize = i;
    while (i < p.len()) && ((p)[i] != 92u8) && !(allow_fwd && ((p)[i] == 47u8)) {
        i = (i + 1usize);
    }
    if ((i == s_start) || (i >= p.len())) {
        return p.len();
    };
    i = (i + 1usize);
    let mut sh_start: usize = i;
    while (i < p.len()) && ((p)[i] != 92u8) && !(allow_fwd && ((p)[i] == 47u8)) {
        i = (i + 1usize);
    }
    if (i == sh_start) {
        return p.len();
    };
    i
}

// pkg/walk/walk/paths.blood:58
pub fn win_root_prefix(mut p: &[u8], mut flavor: std_path_PathFlavor) -> WinRoot {
    if let std_path_PathFlavor::Posix = (flavor) {
        return WinRoot {
            kind: WinRootKind::None,
            root_len: 0usize,
        };
    };
    if (p.len() >= 4usize)
        && ((p)[0usize] == 92u8)
        && ((p)[1usize] == 92u8)
        && (((p)[2usize] == 63u8) || ((p)[2usize] == 46u8))
        && ((p)[3usize] == 92u8)
    {
        if (p.len() >= 8usize)
            && eq_ascii_ci_byte((p)[4usize], 85u8)
            && eq_ascii_ci_byte((p)[5usize], 78u8)
            && eq_ascii_ci_byte((p)[6usize], 67u8)
            && ((p)[7usize] == 92u8)
        {
            let mut sh_end: usize = win_unc_share_end(p, 8usize, false);
            return WinRoot {
                kind: WinRootKind::Verbatim,
                root_len: sh_end,
            };
        };
        if (p.len() >= 7usize)
            && std_text_is_ascii_alpha((p)[4usize])
            && ((p)[5usize] == 58u8)
            && ((p)[6usize] == 92u8)
        {
            return WinRoot {
                kind: WinRootKind::Verbatim,
                root_len: 7usize,
            };
        };
        return WinRoot {
            kind: WinRootKind::Verbatim,
            root_len: 4usize,
        };
    };
    if (p.len() >= 2usize)
        && std_path_is_sep_in(std_path_PathFlavor::Windows, (p)[0usize])
        && std_path_is_sep_in(std_path_PathFlavor::Windows, (p)[1usize])
    {
        let mut sh_end: usize = win_unc_share_end(p, 2usize, true);
        return WinRoot {
            kind: WinRootKind::UncShare,
            root_len: sh_end,
        };
    };
    if (p.len() >= 2usize) && std_text_is_ascii_alpha((p)[0usize]) && ((p)[1usize] == 58u8) {
        if (p.len() >= 3usize) && std_path_is_sep_in(std_path_PathFlavor::Windows, (p)[2usize]) {
            return WinRoot {
                kind: WinRootKind::DriveAbs,
                root_len: 3usize,
            };
        };
        return WinRoot {
            kind: WinRootKind::DriveRel,
            root_len: 2usize,
        };
    };
    WinRoot {
        kind: WinRootKind::None,
        root_len: 0usize,
    }
}

// pkg/walk/walk/paths.blood:94
pub fn join_sep_for_bytes_in(mut dir: &[u8], mut flavor: std_path_PathFlavor) -> u8 {
    match flavor {
        std_path_PathFlavor::Posix => 47u8,
        std_path_PathFlavor::Windows => {
            let mut dr: WinRoot = win_root_prefix(dir, std_path_PathFlavor::Windows);
            if let WinRootKind::None = (dr.kind) {
                let mut has_fwd: bool = false;
                let mut has_back: bool = false;
                for i in 0usize..dir.len() {
                    if ((dir)[i] == 47u8) {
                        has_fwd = true;
                    } else if ((dir)[i] == 92u8) {
                        has_back = true;
                        break;
                    };
                }
                if has_fwd && !(has_back) {
                    return 47u8;
                };
            };
            92u8
        }
    }
}

// pkg/walk/walk/paths.blood:113
pub fn join_path_bytes_in(
    mut dir: &[u8],
    mut name: &[u8],
    mut flavor: std_path_PathFlavor,
) -> Bytes {
    let mut nr: WinRoot = win_root_prefix(name, flavor);
    if (name.len() > 0usize)
        && (std_path_is_sep_in(flavor, (name)[0usize]) || !(matches!(nr.kind, WinRootKind::None)))
    {
        return raw_bytes_from_slice(name);
    };
    if (dir.len() == 0usize) {
        return raw_bytes_from_slice(name);
    };
    let mut sep: u8 = join_sep_for_bytes_in(dir, flavor);
    let mut bare_drive: bool = ((((matches!(flavor, std_path_PathFlavor::Windows))
        && (dir.len() == 2usize))
        && std_text_is_ascii_alpha((dir)[0usize]))
        && ((dir)[1usize] == 58u8));
    let mut need_sep: bool = ((!(bare_drive)
        && !(std_path_is_sep_in(flavor, (dir)[(dir.len() - 1usize)])))
        && (name.len() > 0usize));
    let mut out: Bytes = Vec::<u8>::with_capacity(
        ((dir.len() + name.len()) + (if need_sep { 1usize } else { 0usize })),
    );
    (out).extend_from_slice(dir);
    if need_sep {
        (out).push(sep);
    };
    (out).extend_from_slice(name);
    out.clone()
}

// pkg/walk/walk/paths.blood:130
pub fn join_path_bytes(mut dir: &[u8], mut name: &[u8]) -> Bytes {
    join_path_bytes_in(dir, name, std_path_host_flavor())
}

// pkg/walk/walk/paths.blood:135
#[inline]
pub fn join_prefixed_bytes(mut prefix: &[u8], mut name: &[u8]) -> Bytes {
    if (prefix.len() == 0usize) {
        return raw_bytes_from_slice(name);
    };
    let mut out: Bytes = Vec::<u8>::with_capacity((prefix.len() + name.len()));
    (out).extend_from_slice(prefix);
    (out).extend_from_slice(name);
    out.clone()
}

// pkg/walk/walk/paths.blood:141
pub fn append_trailing_slash_bytes(mut out: &mut Bytes) -> () {
    let mut s: &[u8] = (*out).as_slice();
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    if ((s.len() == 0usize) || std_path_is_sep_in(flavor, (s)[(s.len() - 1usize)])) {
        return ();
    };
    if (matches!(flavor, std_path_PathFlavor::Windows))
        && (s.len() == 2usize)
        && std_text_is_ascii_alpha((s)[0usize])
        && ((s)[1usize] == 58u8)
    {
        return ();
    };
    let mut sep: u8 = join_sep_for_bytes_in(s, flavor);
    (*out).push(sep);
}

// pkg/walk/walk/paths.blood:150
pub fn leaf_of_bytes_in(mut path: &[u8], mut flavor: std_path_PathFlavor) -> &[u8] {
    let mut wr: WinRoot = win_root_prefix(path, flavor);
    let mut floor: usize = match wr.kind {
        WinRootKind::DriveAbs
        | WinRootKind::DriveRel
        | WinRootKind::UncShare
        | WinRootKind::Verbatim => {
            if (wr.root_len > 0usize) {
                wr.root_len
            } else {
                1usize
            }
        }
        WinRootKind::None => 1usize,
    };
    let mut end: usize = path.len();
    while (end > floor) && std_path_is_sep_in(flavor, (path)[(end - 1usize)]) {
        end = (end - 1usize);
    }
    if !(matches!(wr.kind, WinRootKind::None)) && (end <= wr.root_len) {
        return (&(path)[0..end]);
    };
    let mut i: usize = end;
    while (i > wr.root_len) {
        i = (i - 1usize);
        if std_path_is_sep_in(flavor, (path)[i]) {
            return if ((i + 1usize) < end) {
                (&(path)[(i + 1usize)..end])
            } else {
                (&(path)[0..end])
            };
        };
    }
    (&(path)[wr.root_len..end])
}

// pkg/walk/walk/paths.blood:172
pub fn leaf_of_bytes(mut path: &[u8]) -> &[u8] {
    leaf_of_bytes_in(path, std_path_host_flavor())
}

// pkg/walk/walk/paths.blood:177
pub fn lossy_path_bytes(mut raw: &[u8]) -> String {
    String::from_utf8_lossy(raw).into_owned()
}

// pkg/walk/walk/paths.blood:179
pub fn raw_to_entry(mut e: RawEntry) -> Entry {
    let RawEntry {
        path: path,
        rel: rel,
        name: name,
        kind: kind,
        depth: depth,
    } = e.clone();
    Entry {
        path: (path).into_str_lossy(),
        rel: (rel).into_str_lossy(),
        name: (name).into_str_lossy(),
        kind: kind,
        depth: depth,
    }
}

// pkg/walk/walk/paths.blood:194
pub fn normalize_raw_path_in(mut raw: &[u8], mut flavor: std_path_PathFlavor) -> Bytes {
    let mut wr: WinRoot = win_root_prefix(raw, flavor);
    if let WinRootKind::Verbatim = (wr.kind) {
        return raw_bytes_from_slice(raw);
    };
    let mut abs: bool = match wr.kind {
        WinRootKind::DriveAbs | WinRootKind::UncShare => true,
        WinRootKind::DriveRel => false,
        WinRootKind::Verbatim => true,
        WinRootKind::None => ((raw.len() > 0usize) && std_path_is_sep_in(flavor, (raw)[0usize])),
    };
    let mut segs: Vec<(usize, usize)> = Vec::<(usize, usize)>::new();
    let mut i: usize = match wr.kind {
        WinRootKind::None => 0usize,
        _ => wr.root_len,
    };
    while (i < raw.len()) {
        while (i < raw.len()) && std_path_is_sep_in(flavor, (raw)[i]) {
            i = (i + 1usize);
        }
        if (i >= raw.len()) {
            break;
        };
        let mut st: usize = i;
        while (i < raw.len()) && !(std_path_is_sep_in(flavor, (raw)[i])) {
            i = (i + 1usize);
        }
        let mut slen: usize = (i - st);
        if (slen == 1usize) && ((raw)[st] == 46u8) {
            continue;
        };
        if (slen == 2usize) && ((raw)[st] == 46u8) && ((raw)[(st + 1usize)] == 46u8) {
            if ((segs).len() > 0usize) {
                let mut last: (usize, usize) = (segs)[((segs).len() - 1usize)];
                if !((((last.1 - last.0) == 2usize) && ((raw)[last.0] == 46u8))
                    && ((raw)[(last.0 + 1usize)] == 46u8))
                {
                    (segs).truncate(((segs).len() - 1usize));
                    continue;
                };
            };
            if abs {
                continue;
            };
        };
        (segs).push((st, i));
    }
    let mut out: Bytes = Vec::<u8>::with_capacity((raw.len() + 2usize));
    match wr.kind {
        WinRootKind::DriveAbs => {
            (out).extend_from_slice(&(&(raw)[0..2]));
            (out).push(47u8);
        }
        WinRootKind::DriveRel => {
            (out).extend_from_slice(&(&(raw)[0..2]));
        }
        WinRootKind::UncShare => {
            (out).push(47u8);
            (out).push(47u8);
            for p in 2usize..wr.root_len {
                let mut b: u8 = (raw)[p];
                (out).push(if (b == 92u8) { 47u8 } else { b });
            }
            if ((segs).len() > 0usize) {
                (out).push(47u8);
            };
        }
        WinRootKind::Verbatim => (),
        WinRootKind::None => {
            if abs {
                (out).push(47u8);
            }
        }
    };
    for k in 0..(segs).len() {
        if (k > 0usize) {
            (out).push(47u8);
        };
        (out).extend_from_slice(&(&(raw)[((segs)[k]).0..((segs)[k]).1]));
    }
    if ((out).len() == 0usize) {
        (out).push(if abs { 47u8 } else { 46u8 });
    };
    out.clone()
}

// pkg/walk/walk/paths.blood:257
pub fn normalize_raw_path(mut raw: &[u8]) -> Bytes {
    normalize_raw_path_in(raw, std_path_host_flavor())
}

// pkg/walk/walk/paths.blood:265
pub fn collect_ancestors_bytes_in(
    mut canon: &[u8],
    mut flavor: std_path_PathFlavor,
) -> Vec<RawAncestor> {
    let mut out: Vec<RawAncestor> = Vec::<RawAncestor>::new();
    let mut wr: WinRoot = win_root_prefix(canon, flavor);
    let mut floor: usize = match wr.kind {
        WinRootKind::DriveAbs | WinRootKind::UncShare | WinRootKind::Verbatim => {
            if (wr.root_len > 0usize) {
                wr.root_len
            } else {
                1usize
            }
        }
        WinRootKind::DriveRel | WinRootKind::None => 1usize,
    };
    let mut pend_stop: usize = match wr.kind {
        WinRootKind::DriveAbs => 2usize,
        WinRootKind::UncShare | WinRootKind::Verbatim => {
            if (wr.root_len > 0usize) {
                (wr.root_len - 1usize)
            } else {
                0usize
            }
        }
        WinRootKind::DriveRel => 2usize,
        WinRootKind::None => 0usize,
    };
    let mut end: usize = canon.len();
    while (end > floor) && std_path_is_sep_in(flavor, (canon)[(end - 1usize)]) {
        end = (end - 1usize);
    }
    let mut prefix: Bytes = Vec::<u8>::new();
    while (end > floor) {
        let mut slash: usize = end;
        while (slash > 0usize) && !(std_path_is_sep_in(flavor, (canon)[(slash - 1usize)])) {
            slash = (slash - 1usize);
        }
        if (slash == 0usize) {
            break;
        };
        let mut leaf: &[u8] = (&(canon)[slash..end]);
        let mut pend: usize = (slash - 1usize);
        while (pend > pend_stop) && std_path_is_sep_in(flavor, (canon)[(pend - 1usize)]) {
            pend = (pend - 1usize);
        }
        if (pend <= pend_stop) {
            break;
        };
        let mut next_pfx: Bytes = if ((prefix).len() == 0usize) {
            raw_bytes_from_slice(leaf)
        } else {
            join_path_bytes_in(leaf, &((prefix).as_slice()), std_path_PathFlavor::Posix)
        };
        (out).push(RawAncestor {
            dir: raw_bytes_from_slice(&(&(canon)[0..pend])),
            prefix: (next_pfx).clone(),
        });
        prefix = next_pfx.clone();
        end = pend;
    }
    out.clone()
}

// pkg/walk/walk/paths.blood:296
pub fn collect_ancestors_bytes(mut canon: &[u8]) -> Vec<RawAncestor> {
    collect_ancestors_bytes_in(canon, std_path_host_flavor())
}

// pkg/walk/walk/paths.blood:302
#[inline]
pub fn record_dot_entry(mut leaf: &[u8], mut kind: std_sys_FileKind, mut dm: &mut DirMeta) -> () {
    if (leaf.len() == 4usize) && std_bytes_eq(leaf, b".git") {
        (*dm).local_git = Some(kind);
    } else if (leaf.len() == 10usize) && std_bytes_eq(leaf, b".gitignore") {
        (*dm).has_gitignore = true;
    } else if (leaf.len() == 7usize) && std_bytes_eq(leaf, b".ignore") {
        (*dm).has_ignore = true;
    } else if (leaf.len() == 9usize) && std_bytes_eq(leaf, b".rgignore") {
        (*dm).has_rgignore = true;
    } else if (leaf.len() == 9usize) && std_bytes_eq(leaf, b".fdignore") {
        (*dm).has_fdignore = true;
    };
}

// pkg/walk/walk/paths.blood:312
#[inline]
pub fn cmp_raw_item(mut slab: &[u8], mut a: RawDirItem, mut b: RawDirItem) -> Ordering {
    let mut as_: usize = (a.off as usize);
    let mut al: usize = (a.len as usize);
    let mut bs: usize = (b.off as usize);
    let mut bl: usize = (b.len as usize);
    if (al > 0usize) && (bl > 0usize) {
        let mut x0: u8 = (slab)[as_];
        let mut y0: u8 = (slab)[bs];
        if (x0 != y0) {
            return if (x0 < y0) {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        };
    };
    std_bytes_cmp(&(&(slab)[as_..(as_ + al)]), (&(slab)[bs..(bs + bl)]))
}

// pkg/walk/walk/paths.blood:323
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SortKey {
    pub prefix: usize,
    pub idx: u32,
}

// pkg/walk/walk/paths.blood:327
#[inline]
pub fn prefix_be8(mut slab: &[u8], mut off: usize, mut len: usize) -> usize {
    if (len >= 8usize) {
        return std_bytes_load_u64_be(&(slab), off);
    };
    let mut v: usize = 0usize;
    for i in 0usize..len {
        v = ((v << 8usize) | ((slab)[(off + i)] as usize));
    }
    (v << ((8usize - len) * 8usize))
}

// pkg/walk/walk/paths.blood:335
pub fn key_tail_lt(
    mut slab: &[u8],
    mut items: &[RawDirItem],
    mut a: SortKey,
    mut b: SortKey,
) -> bool {
    let mut ia: RawDirItem = (items)[(a.idx as usize)];
    let mut ib: RawDirItem = (items)[(b.idx as usize)];
    let mut al: usize = (ia.len as usize);
    let mut bl: usize = (ib.len as usize);
    if (al > 8usize) && (bl > 8usize) {
        let mut as_: usize = (ia.off as usize);
        let mut bs: usize = (ib.off as usize);
        let mut o: Ordering = std_bytes_cmp(
            &(&(slab)[(as_ + 8usize)..(as_ + al)]),
            (&(slab)[(bs + 8usize)..(bs + bl)]),
        );
        if !(matches!(o, Ordering::Equal)) {
            return matches!(o, Ordering::Less);
        };
    };
    if (al != bl) {
        (al < bl)
    } else {
        (a.idx < b.idx)
    }
}

// pkg/walk/walk/paths.blood:347
#[inline]
pub fn key_lt(mut slab: &[u8], mut items: &[RawDirItem], mut a: SortKey, mut b: SortKey) -> bool {
    ((a.prefix < b.prefix) || ((a.prefix == b.prefix) && key_tail_lt(slab, &(items), a, b)))
}

// pkg/walk/walk/paths.blood:352
#[inline]
pub fn swap_key(mut keys: &mut [SortKey], mut a: usize, mut b: usize) -> () {
    let mut t: SortKey = (keys)[a];
    (keys)[a] = (keys)[b];
    (keys)[b] = t;
}

// pkg/walk/walk/paths.blood:355
pub fn qsort_keys(
    mut slab: &[u8],
    mut items: &[RawDirItem],
    mut keys: &mut [SortKey],
    mut lo_in: usize,
    mut hi_in: usize,
    mut depth_in: usize,
) -> bool {
    let mut lo: usize = lo_in;
    let mut hi: usize = hi_in;
    let mut depth: usize = depth_in;
    while ((hi - lo) > 20usize) {
        if (depth == 0usize) {
            return false;
        };
        depth = (depth - 1usize);
        let mut mid: usize = (lo + ((hi - lo) >> 1usize));
        let mut last: usize = (hi - 1usize);
        if key_lt(slab, &(items), (keys)[mid], (keys)[lo]) {
            swap_key(&mut (keys), lo, mid);
        };
        if key_lt(slab, &(items), (keys)[last], (keys)[lo]) {
            swap_key(&mut (keys), lo, last);
        };
        if key_lt(slab, &(items), (keys)[last], (keys)[mid]) {
            swap_key(&mut (keys), mid, last);
        };
        let mut pivot: SortKey = (keys)[mid];
        let mut i: usize = lo;
        let mut j: usize = last;
        {
            loop {
                while key_lt(slab, &(items), (keys)[i], pivot) {
                    i = (i + 1usize);
                }
                while key_lt(slab, &(items), pivot, (keys)[j]) {
                    j = (j - 1usize);
                }
                if (i >= j) {
                    break;
                };
                swap_key(&mut (keys), i, j);
                i = (i + 1usize);
                j = (j - 1usize);
            }
        };
        let mut sp: usize = (j + 1usize);
        if ((sp - lo) < (hi - sp)) {
            if !(qsort_keys(slab, &(items), &mut (keys), lo, sp, depth)) {
                return false;
            };
            lo = sp;
        } else {
            if !(qsort_keys(slab, &(items), &mut (keys), sp, hi, depth)) {
                return false;
            };
            hi = sp;
        };
    }
    for i in (lo + 1usize)..hi {
        let mut cur: SortKey = (keys)[i];
        let mut j: usize = i;
        while (j > lo) && key_lt(slab, &(items), cur, (keys)[(j - 1usize)]) {
            (keys)[j] = (keys)[(j - 1usize)];
            j = (j - 1usize);
        }
        (keys)[j] = cur;
    }
    true
}

// pkg/walk/walk/paths.blood:384
pub fn sift_down_keys(
    mut slab: &[u8],
    mut items: &[RawDirItem],
    mut kv: &mut [SortKey],
    mut start: usize,
    mut end: usize,
) -> () {
    let mut root: usize = start;
    {
        loop {
            let mut ch: usize = ((root * 2usize) + 1usize);
            if (ch >= end) {
                break;
            };
            let mut big: usize =
                if ((ch + 1usize) < end) && key_lt(slab, &(items), (kv)[ch], (kv)[(ch + 1usize)]) {
                    (ch + 1usize)
                } else {
                    ch
                };
            if !(key_lt(slab, &(items), (kv)[root], (kv)[big])) {
                break;
            };
            swap_key(&mut (kv), root, big);
            root = big;
        }
    };
}

// pkg/walk/walk/paths.blood:397
pub fn sort_raw_items(mut slab: &[u8], mut items: &mut Vec<RawDirItem>) -> () {
    let mut n: usize = (*items).len();
    if (n <= 16usize) {
        let mut iv: &mut [RawDirItem] = {
            let end = n;
            &mut (*items)[0usize..end]
        };
        for i in 1usize..n {
            let mut cur: RawDirItem = (iv)[i];
            let mut j: usize = i;
            while (j > 0usize)
                && (matches!(cmp_raw_item(slab, cur, (iv)[(j - 1usize)]), Ordering::Less))
            {
                (iv)[j] = (iv)[(j - 1usize)];
                j = (j - 1usize);
            }
            (iv)[j] = cur;
        }
        return ();
    };
    let mut keys: Vec<SortKey> = Vec::<SortKey>::with_capacity(n);
    for i in 0usize..n {
        let mut it: RawDirItem = (*items)[i];
        (keys).push(SortKey {
            prefix: prefix_be8(slab, (it.off as usize), (it.len as usize)),
            idx: (i as u32),
        });
    }
    let mut kv: &mut [SortKey] = {
        let end = n;
        &mut (keys)[0usize..end]
    };
    let mut iv_ro: &[RawDirItem] = (*items).as_slice();
    if !(qsort_keys(slab, &(iv_ro), &mut (kv), 0usize, n, 128usize)) {
        let mut s: usize = (n >> 1usize);
        while (s > 0usize) {
            s -= 1usize;
            sift_down_keys(slab, &(iv_ro), &mut (kv), s, n);
        }
        let mut e: usize = n;
        while (e > 1usize) {
            e -= 1usize;
            swap_key(&mut (kv), 0usize, e);
            sift_down_keys(slab, &(iv_ro), &mut (kv), 0usize, e);
        }
    };
    let mut out: Vec<RawDirItem> = Vec::<RawDirItem>::with_capacity(n);
    for i in 0usize..n {
        (out).push((*items)[(((kv)[i]).idx as usize)]);
    }
    (*items) = out.clone();
}
