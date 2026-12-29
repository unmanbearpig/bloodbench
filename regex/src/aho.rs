// Ported from pkg/regex/aho.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/aho.blood:8
pub const AC_NONE: u32 = u32::MAX;

// pkg/regex/aho.blood:12
pub const AC_SKIP_MAX: u8 = 3u8;

// pkg/regex/aho.blood:18
pub const AC_DENSE_ROWS_MAX: usize = 4096usize;

// pkg/regex/aho.blood:23
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AcNode {
    pub head: u32,
    pub fail: u32,
    pub out: u32,
    pub out_link: u32,
}

// pkg/regex/aho.blood:27
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AcEdge {
    pub b: u8,
    pub next: u32,
    pub kid: u32,
}

// pkg/regex/aho.blood:31
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AcOut {
    pub len: u32,
    pub idx: u32,
    pub next: u32,
}

// pkg/regex/aho.blood:35
#[derive(Clone, Debug, PartialEq)]
pub struct AhoCorasick {
    pub nodes: Vec<AcNode>,
    pub depth: Vec<u32>,
    pub edges: Vec<AcEdge>,
    pub outs: Vec<AcOut>,
    pub first: Vec<u32>,
    pub min_len: usize,
    pub first_n: u8,
    pub first_bytes: [u8; 3],
    pub first_nib_ok: bool,
    pub first_nib_lo: [u8; 32],
    pub dense_row: Vec<u32>,
    pub dense: Vec<u32>,
    pub fold: bool,
}

// pkg/regex/aho.blood:61
#[inline]
pub fn ac_child(mut nodes: &Vec<AcNode>, mut edges: &Vec<AcEdge>, mut s: u32, mut b: u8) -> u32 {
    let mut e: u32 = ((*nodes)[(s as usize)]).head;
    while (e != AC_NONE) {
        let mut edge: AcEdge = (*edges)[(e as usize)];
        if (edge.b == b) {
            return edge.kid;
        };
        e = edge.next;
    }
    AC_NONE
}

// pkg/regex/aho.blood:74
#[inline]
pub fn ac_step(mut a: &AhoCorasick, mut state: u32, mut b: u8) -> u32 {
    if (state != 0) {
        let mut row: u32 = ((*a).dense_row)[(state as usize)];
        if (row != AC_NONE) {
            return ((*a).dense)[(((row as usize) * 256usize) + (b as usize))];
        };
    };
    ac_step_raw(&((*a).nodes), &((*a).edges), &((*a).first), state, b)
}

// pkg/regex/aho.blood:84
#[cold]
pub fn ac_step_raw(
    mut nodes: &Vec<AcNode>,
    mut edges: &Vec<AcEdge>,
    mut first: &Vec<u32>,
    mut state: u32,
    mut b: u8,
) -> u32 {
    let mut s: u32 = state;
    {
        loop {
            if (s == 0) {
                return (*first)[(b as usize)];
            };
            let mut kid: u32 = ac_child(&(*nodes), &(*edges), s, b);
            if (kid != AC_NONE) {
                return kid;
            };
            s = ((*nodes)[(s as usize)]).fail;
        }
    }
}

// pkg/regex/aho.blood:96
#[inline]
pub fn ac_hits(mut a: &AhoCorasick, mut s: u32) -> bool {
    let mut nd: AcNode = ((*a).nodes)[(s as usize)];
    ((nd.out != AC_NONE) || (nd.out_link != AC_NONE))
}

// pkg/regex/aho.blood:104
#[inline]
pub fn ac_first_mask(mut a: &AhoCorasick, mut d: &[u8], mut at: usize) -> usize {
    if ((*a).first_n == 1u8) {
        std_bytes_mask64(&(d), at, ((*a).first_bytes)[0])
    } else if ((*a).first_n == 2u8) {
        std_bytes_mask64_2(&(d), at, ((*a).first_bytes)[0], ((*a).first_bytes)[1])
    } else {
        std_bytes_mask64_3(
            &(d),
            at,
            ((*a).first_bytes)[0],
            ((*a).first_bytes)[1],
            ((*a).first_bytes)[2],
        )
    }
}

// pkg/regex/aho.blood:118
#[inline]
pub fn ac_first_seen(mut first_bytes: [u8; 3], mut first_n: u8, mut b: u8) -> bool {
    let mut k: u8 = 0;
    while (k < first_n) {
        if ((first_bytes)[(k as usize)] == b) {
            return true;
        };
        k = (k + 1u8);
    }
    false
}

// pkg/regex/aho.blood:129
pub fn aho_build(mut needles: &Vec<String>) -> Option<AhoCorasick> {
    aho_build_fold(&(*needles), false)
}

// pkg/regex/aho.blood:135
pub fn aho_build_fold(mut needles: &Vec<String>, mut fold: bool) -> Option<AhoCorasick> {
    let mut n: usize = (*needles).len();
    if (n < 2) {
        return None;
    };
    let mut nodes: Vec<AcNode> = Vec::<AcNode>::new();
    let mut edges: Vec<AcEdge> = Vec::<AcEdge>::new();
    let mut outs: Vec<AcOut> = Vec::<AcOut>::new();
    let mut depth: Vec<u32> = Vec::<u32>::new();
    (nodes).push(AcNode {
        head: AC_NONE,
        fail: 0u32,
        out: AC_NONE,
        out_link: AC_NONE,
    });
    (depth).push(0u32);
    let mut min_len: usize = usize::MAX;
    let mut first_bytes: [u8; 3] = [0u8; 3];
    let mut first_n: u8 = 0u8;
    for i in 0..n {
        let mut s: &[u8] = ((*needles)[i]).as_bytes();
        if (s.len() == 0) {
            return None;
        };
        if (s.len() < min_len) {
            min_len = s.len();
        };
        if !(fold) && (first_n <= AC_SKIP_MAX) && !(ac_first_seen(first_bytes, first_n, (s)[0])) {
            if (first_n == AC_SKIP_MAX) {
                first_n = (AC_SKIP_MAX + 1u8);
            } else {
                (first_bytes)[(first_n as usize)] = (s)[0];
                first_n = (first_n + 1u8);
            };
        };
        let mut st: u32 = 0;
        for k in 0..s.len() {
            let mut b: u8 = if fold {
                std_text_ascii_lower((s)[k])
            } else {
                (s)[k]
            };
            let mut kid: u32 = ac_child(&(nodes), &(edges), st, b);
            if (kid != AC_NONE) {
                st = kid;
            } else {
                let mut next: u32 = ((nodes).len() as u32);
                if (next == AC_NONE) {
                    return None;
                };
                (nodes).push(AcNode {
                    head: AC_NONE,
                    fail: 0u32,
                    out: AC_NONE,
                    out_link: AC_NONE,
                });
                (depth).push(((k + 1usize) as u32));
                (edges).push(AcEdge {
                    b: b,
                    next: ((nodes)[(st as usize)]).head,
                    kid: next,
                });
                let mut nd: AcNode = (nodes)[(st as usize)];
                (nodes)[(st as usize)] = AcNode {
                    head: (((edges).len() as u32) - 1u32),
                    fail: nd.fail,
                    out: nd.out,
                    out_link: nd.out_link,
                };
                st = next;
            };
        }
        let mut prev: AcNode = (nodes)[(st as usize)];
        (outs).push(AcOut {
            len: (s.len() as u32),
            idx: (i as u32),
            next: prev.out,
        });
        (nodes)[(st as usize)] = AcNode {
            head: prev.head,
            fail: prev.fail,
            out: (((outs).len() as u32) - 1u32),
            out_link: prev.out_link,
        };
    }
    if (first_n > AC_SKIP_MAX) {
        first_n = 0u8;
        first_bytes = [0u8; 3];
    };
    let mut first: Vec<u32> = vec![0u32; 256];
    let mut e: u32 = ((nodes)[0usize]).head;
    while (e != AC_NONE) {
        let mut edge: AcEdge = (edges)[(e as usize)];
        (first)[(edge.b as usize)] = edge.kid;
        e = edge.next;
    }
    let mut queue: Vec<u32> = Vec::<u32>::new();
    let mut q: u32 = ((nodes)[0usize]).head;
    while (q != AC_NONE) {
        let mut edge: AcEdge = (edges)[(q as usize)];
        (queue).push(edge.kid);
        q = edge.next;
    }
    let mut at: usize = 0;
    while (at < (queue).len()) {
        let mut s: u32 = (queue)[at];
        at = (at + 1);
        let mut base: AcNode = (nodes)[(s as usize)];
        let mut fail_of: AcNode = (nodes)[(base.fail as usize)];
        let mut out_link: u32 = if (fail_of.out != AC_NONE) {
            base.fail
        } else {
            fail_of.out_link
        };
        (nodes)[(s as usize)] = AcNode {
            head: base.head,
            fail: base.fail,
            out: base.out,
            out_link: out_link,
        };
        let mut cur: u32 = base.head;
        while (cur != AC_NONE) {
            let mut edge: AcEdge = (edges)[(cur as usize)];
            let mut kid: u32 = edge.kid;
            let mut f: u32 = base.fail;
            let mut target: u32 = AC_NONE;
            {
                loop {
                    let mut t: u32 = ac_child(&(nodes), &(edges), f, edge.b);
                    if (t != AC_NONE) {
                        target = t;
                        break;
                    };
                    if (f == 0) {
                        break;
                    };
                    f = ((nodes)[(f as usize)]).fail;
                }
            };
            let mut fail: u32 = if (target != AC_NONE) && (target != kid) {
                target
            } else {
                0u32
            };
            let mut kd: AcNode = (nodes)[(kid as usize)];
            (nodes)[(kid as usize)] = AcNode {
                head: kd.head,
                fail: fail,
                out: kd.out,
                out_link: kd.out_link,
            };
            (queue).push(kid);
            cur = edge.next;
        }
    }
    let mut dense_row: Vec<u32> = Vec::<u32>::new();
    let mut dense: Vec<u32> = Vec::<u32>::new();
    if ((nodes).len() <= AC_DENSE_ROWS_MAX) {
        let mut cap_rows: usize = 1usize;
        while (cap_rows < (nodes).len()) {
            cap_rows = (cap_rows << 1usize);
        }
        dense = vec![0u32; (cap_rows * 256usize)];
        for b in 0..256 {
            (dense)[b] = ac_flat_entry(&(nodes), (first)[b]);
        }
        for qi in 0..(queue).len() {
            let mut s: u32 = (queue)[qi];
            let mut f: u32 = ((nodes)[(s as usize)]).fail;
            let mut sbase: usize = ((s as usize) * 256usize);
            let mut fbase: usize = ((f as usize) * 256usize);
            for b in 0..256 {
                (dense)[(sbase + b)] = (dense)[(fbase + b)];
            }
            let mut e: u32 = ((nodes)[(s as usize)]).head;
            while (e != AC_NONE) {
                let mut edge: AcEdge = (edges)[(e as usize)];
                (dense)[(sbase + (edge.b as usize))] = ac_flat_entry(&(nodes), edge.kid);
                e = edge.next;
            }
        }
        if fold {
            for s in 0..(nodes).len() {
                let mut sbase: usize = (s * 256usize);
                for b in 65..91 {
                    (dense)[(sbase + b)] = (dense)[((sbase + b) + 32usize)];
                }
            }
        };
    } else {
        dense_row = vec![AC_NONE; (nodes).len()];
        let mut rows: usize = if ((queue).len() < AC_DENSE_ROWS_MAX) {
            (queue).len()
        } else {
            AC_DENSE_ROWS_MAX
        };
        (dense).reserve((rows * 256usize));
        let mut qi: usize = 0;
        while (qi < (queue).len()) && (qi < AC_DENSE_ROWS_MAX) {
            let mut s: u32 = (queue)[qi];
            let mut row: usize = ((dense).len() / 256usize);
            let mut f: u32 = ((nodes)[(s as usize)]).fail;
            let mut frow: u32 = if (f == 0) {
                AC_NONE
            } else {
                (dense_row)[(f as usize)]
            };
            let mut b: usize = 0;
            while (b < 256usize) {
                let mut v: u32 = if (frow != AC_NONE) {
                    (dense)[(((frow as usize) * 256usize) + b)]
                } else if (f != 0) {
                    ac_step_raw(&(nodes), &(edges), &(first), s, (b as u8))
                } else {
                    (first)[b]
                };
                (dense).push(v);
                b = (b + 1usize);
            }
            (dense_row)[(s as usize)] = (row as u32);
            let mut e: u32 = ((nodes)[(s as usize)]).head;
            while (e != AC_NONE) {
                let mut edge: AcEdge = (edges)[(e as usize)];
                (dense)[((row * 256usize) + (edge.b as usize))] = edge.kid;
                e = edge.next;
            }
            qi = (qi + 1usize);
        }
    };
    let mut first_nib_lo: [u8; 32] = [0u8; 32];
    let mut nib_cnt: usize = 0usize;
    let mut nib_freq: usize = 0usize;
    let mut nib_ok: bool = ((first_n == 0u8) || fold);
    if nib_ok {
        for b in 0..256 {
            if ((first)[b] != 0u32) {
                if (b >= 128usize) {
                    nib_ok = false;
                    break;
                };
                let mut bu: u8 = (b as u8);
                ascii_nib_add(&mut (first_nib_lo), bu);
                nib_cnt += 1usize;
                nib_freq += ((BYTE_FREQ)[b] as usize);
                if fold && (bu >= b'a') && (bu <= b'z') {
                    ascii_nib_add(&mut (first_nib_lo), (bu - 32u8));
                    nib_cnt += 1usize;
                    nib_freq += ((BYTE_FREQ)[(b - 32usize)] as usize);
                };
            };
        }
    };
    let mut first_nib_ok: bool =
        (((nib_ok && (nib_cnt >= 1usize)) && (nib_cnt <= 32usize)) && (nib_freq <= 1200usize));
    Some(AhoCorasick {
        nodes: nodes.clone(),
        depth: depth.clone(),
        edges: edges.clone(),
        outs: outs.clone(),
        first: first.clone(),
        min_len: min_len,
        first_n: first_n,
        first_bytes: first_bytes,
        first_nib_ok: first_nib_ok,
        first_nib_lo: first_nib_lo,
        fold: fold,
        dense_row: dense_row.clone(),
        dense: dense.clone(),
    })
}

// pkg/regex/aho.blood:320
pub const AC_MATCH_BIT: u32 = 0x8000_0000u32;

// pkg/regex/aho.blood:321
pub const AC_OFF_MASK: u32 = 0x7fff_ffffu32;

// pkg/regex/aho.blood:325
#[inline(always)]
pub fn ac_flat_entry(mut nodes: &Vec<AcNode>, mut target: u32) -> u32 {
    let mut nd: AcNode = (*nodes)[(target as usize)];
    let mut off: u32 = (target << 8u32);
    if ((nd.out != AC_NONE) || (nd.out_link != AC_NONE)) {
        (off | AC_MATCH_BIT)
    } else {
        off
    }
}

// pkg/regex/aho.blood:335
#[cold]
pub fn ac_record_hits_bare(
    mut a: &AhoCorasick,
    mut start_s: u32,
    mut at: usize,
    mut longest: bool,
    mut best_lo: &mut usize,
    mut best_hi: &mut usize,
    mut best_idx: &mut usize,
) -> () {
    let mut s: u32 = start_s;
    {
        loop {
            let mut nd: AcNode = ((*a).nodes)[(s as usize)];
            let mut o: u32 = nd.out;
            while (o != AC_NONE) {
                let mut out: AcOut = ((*a).outs)[(o as usize)];
                let mut lo: usize = (at - (out.len as usize));
                let mut idx: usize = (out.idx as usize);
                let mut tie_ok: bool = if longest {
                    ((at > (*best_hi)) || ((at == (*best_hi)) && (idx < (*best_idx))))
                } else {
                    (idx < (*best_idx))
                };
                if ((lo < (*best_lo)) || ((lo == (*best_lo)) && tie_ok)) {
                    (*best_lo) = lo;
                    (*best_hi) = at;
                    (*best_idx) = idx;
                };
                o = out.next;
            }
            if (nd.out_link == AC_NONE) {
                break;
            };
            s = nd.out_link;
        }
    };
}

// pkg/regex/aho.blood:361
#[cold]
pub fn ac_record_hits_mode(
    mut a: &AhoCorasick,
    mut m: &Matcher,
    mut d: &[u8],
    mut start_s: u32,
    mut at: usize,
    mut longest: bool,
    mut best_lo: &mut usize,
    mut best_hi: &mut usize,
    mut best_idx: &mut usize,
) -> () {
    if !((*m).wrap_word) {
        ac_record_hits_bare(
            &(*a),
            start_s,
            at,
            longest,
            &mut (*best_lo),
            &mut (*best_hi),
            &mut (*best_idx),
        );
        return ();
    };
    let mut s: u32 = start_s;
    {
        loop {
            let mut nd: AcNode = ((*a).nodes)[(s as usize)];
            let mut o: u32 = nd.out;
            while (o != AC_NONE) {
                let mut out: AcOut = ((*a).outs)[(o as usize)];
                let mut lo: usize = (at - (out.len as usize));
                let mut idx: usize = (out.idx as usize);
                let mut tie_ok: bool = if longest {
                    ((at > (*best_hi)) || ((at == (*best_hi)) && (idx < (*best_idx))))
                } else {
                    (idx < (*best_idx))
                };
                if ((lo < (*best_lo)) || ((lo == (*best_lo)) && tie_ok))
                    && ac_word_edges(&(*m), d, lo, at)
                {
                    (*best_lo) = lo;
                    (*best_hi) = at;
                    (*best_idx) = idx;
                };
                o = out.next;
            }
            if (nd.out_link == AC_NONE) {
                break;
            };
            s = nd.out_link;
        }
    };
}

// pkg/regex/aho.blood:391
pub fn ac_flat_find_plain(
    mut a: &AhoCorasick,
    mut d: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<Span> {
    let mut dense: &[u32] = (&((*a).dense)[0..((*a).dense).len()]);
    let mut dmask: usize = (dense.len() - 1usize);
    if ((dense.len() < 256usize) || ((dense.len() & dmask) != 0usize)) {
        return None;
    };
    let mut nib_ok: bool = (*a).first_nib_ok;
    let mut st: u32 = 0u32;
    let mut at: usize = from;
    let mut lv: Lane<32> = Lane::<32>((*a).first_nib_lo);
    let mut hv: Lane<32> = Lane::<32>(ASCII_NIB_HI);
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut z: Lane<32> = Lane::<32>::splat(0u8);
    if !(nib_ok) && (dense.len() <= 0x4000_0000usize) {
        while ((d.len() - at) >= 4usize) {
            let mut e0: u32 = (dense)[(((st as usize) + ((d)[at] as usize)) & dmask)];
            let mut e1: u32 = (dense)[(((e0 as usize) + ((d)[(at + 1usize)] as usize)) & dmask)];
            let mut e2: u32 = (dense)[(((e1 as usize) + ((d)[(at + 2usize)] as usize)) & dmask)];
            let mut e3: u32 = (dense)[(((e2 as usize) + ((d)[(at + 3usize)] as usize)) & dmask)];
            if ((((e0 | e1) | e2) | e3) >= AC_MATCH_BIT) {
                break;
            };
            st = e3;
            at += 4usize;
        }
    };
    while (at < d.len()) {
        if nib_ok && (st == 0u32) && ((d.len() - at) >= 32usize) {
            let mut v: Lane<32> = Lane::<32>::load(d, at);
            let mut pm: u32 =
                (((lv).swizzle((v & m0f)) & (hv).swizzle((v >> sh4))).nev(z)).bitmask();
            if (pm == 0u32) {
                at += 32usize;
                continue;
            };
            at += ((pm as usize).trailing_zeros() as usize);
        };
        let mut e: u32 = (dense)[(((st as usize) + ((d)[at] as usize)) & dmask)];
        at = (at + 1usize);
        if (e >= AC_MATCH_BIT) {
            st = (e & AC_OFF_MASK);
            let mut best_lo: usize = usize::MAX;
            let mut best_hi: usize = 0usize;
            let mut best_idx: usize = usize::MAX;
            ac_record_hits_bare(
                &(*a),
                (st >> 8u32),
                at,
                longest,
                &mut (best_lo),
                &mut (best_hi),
                &mut (best_idx),
            );
            while (at < d.len()) {
                if (best_lo != usize::MAX)
                    && ((at - best_lo) > (((*a).depth)[((st >> 8u32) as usize)] as usize))
                {
                    break;
                };
                let mut e2: u32 = (dense)[(((st as usize) + ((d)[at] as usize)) & dmask)];
                at = (at + 1usize);
                st = (e2 & AC_OFF_MASK);
                if (e2 >= AC_MATCH_BIT) {
                    ac_record_hits_bare(
                        &(*a),
                        (st >> 8u32),
                        at,
                        longest,
                        &mut (best_lo),
                        &mut (best_hi),
                        &mut (best_idx),
                    );
                };
            }
            return if (best_lo == usize::MAX) {
                None
            } else {
                Some(Span {
                    lo: best_lo,
                    hi: best_hi,
                })
            };
        };
        st = e;
    }
    None
}

// pkg/regex/aho.blood:440
pub fn ac_flat_find_general(
    mut a: &AhoCorasick,
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut longest: bool,
    mut check_word: bool,
) -> Option<Span> {
    let mut dense: &[u32] = (&((*a).dense)[0..((*a).dense).len()]);
    let mut dmask: usize = (dense.len() - 1usize);
    if ((dense.len() < 256usize) || ((dense.len() & dmask) != 0usize)) {
        return None;
    };
    let mut has_skip: bool = (!((*a).fold) && ((*a).first_n > 0u8));
    let mut nib_ok: bool = (!(has_skip) && (*a).first_nib_ok);
    let mut lv: Lane<32> = Lane::<32>((*a).first_nib_lo);
    let mut hv: Lane<32> = Lane::<32>(ASCII_NIB_HI);
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut z: Lane<32> = Lane::<32>::splat(0u8);
    let mut st: u32 = 0u32;
    let mut at: usize = from;
    let mut best_lo: usize = usize::MAX;
    let mut best_hi: usize = 0usize;
    let mut best_idx: usize = usize::MAX;
    while (at < d.len()) {
        if (st == 0u32) {
            if has_skip && ((d.len() - at) >= 64usize) {
                let mut skip: usize = ac_first_mask(&(*a), d, at);
                if (skip == 0usize) {
                    at += 64usize;
                    continue;
                };
                at += ((skip).trailing_zeros() as usize);
            } else if nib_ok && ((d.len() - at) >= 32usize) {
                let mut v: Lane<32> = Lane::<32>::load(d, at);
                let mut pm: u32 =
                    (((lv).swizzle((v & m0f)) & (hv).swizzle((v >> sh4))).nev(z)).bitmask();
                if (pm == 0u32) {
                    at += 32usize;
                    continue;
                };
                at += ((pm as usize).trailing_zeros() as usize);
            };
        };
        let mut e: u32 = (dense)[(((st as usize) + ((d)[at] as usize)) & dmask)];
        at = (at + 1usize);
        st = (e & AC_OFF_MASK);
        if (e >= AC_MATCH_BIT) {
            if check_word {
                ac_record_hits_mode(
                    &(*a),
                    &(*m),
                    d,
                    (st >> 8u32),
                    at,
                    longest,
                    &mut (best_lo),
                    &mut (best_hi),
                    &mut (best_idx),
                );
            } else {
                ac_record_hits_bare(
                    &(*a),
                    (st >> 8u32),
                    at,
                    longest,
                    &mut (best_lo),
                    &mut (best_hi),
                    &mut (best_idx),
                );
            };
        };
        if (best_lo != usize::MAX)
            && ((at - best_lo) > (((*a).depth)[((st >> 8u32) as usize)] as usize))
        {
            break;
        };
    }
    if (best_lo == usize::MAX) {
        None
    } else {
        Some(Span {
            lo: best_lo,
            hi: best_hi,
        })
    }
}

// pkg/regex/aho.blood:476
pub fn AhoCorasick_len(mut a: &AhoCorasick) -> usize {
    ((*a).outs).len()
}

// pkg/regex/aho.blood:479
pub fn AhoCorasick_min_len(mut a: &AhoCorasick) -> usize {
    (*a).min_len
}

// pkg/regex/aho.blood:487
pub fn AhoCorasick_find_at(
    mut a: &AhoCorasick,
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    AhoCorasick_find_at_mode(&(*a), &(*m), d, from, false)
}

// pkg/regex/aho.blood:492
pub fn AhoCorasick_find_at_mode(
    mut a: &AhoCorasick,
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<Span> {
    if (from > d.len()) {
        return None;
    };
    if ((d.len() - from) < (*a).min_len) {
        return None;
    };
    if (((*a).dense_row).len() == 0usize) && (((*a).dense).len() >= 256usize) {
        if ((*a).first_n == 0u8) && !((*m).wrap_word) {
            return ac_flat_find_plain(&(*a), d, from, longest);
        };
        return ac_flat_find_general(&(*a), &(*m), d, from, longest, true);
    };
    let mut st: u32 = 0;
    let mut at: usize = from;
    let mut best_lo: usize = usize::MAX;
    let mut best_hi: usize = 0;
    let mut best_idx: usize = usize::MAX;
    while (at < d.len()) {
        if (st == 0) && !((*a).fold) && ((*a).first_n > 0u8) && ((d.len() - at) >= 64) {
            let mut skip: usize = ac_first_mask(&(*a), d, at);
            if (skip == 0) {
                at = (at + 64);
                continue;
            };
            at = (at + ((skip).trailing_zeros() as usize));
        };
        let mut b: u8 = if (*a).fold {
            std_text_ascii_lower((d)[at])
        } else {
            (d)[at]
        };
        st = ac_step(&(*a), st, b);
        at = (at + 1);
        if ac_hits(&(*a), st) {
            let mut s: u32 = st;
            {
                loop {
                    let mut nd: AcNode = ((*a).nodes)[(s as usize)];
                    let mut o: u32 = nd.out;
                    while (o != AC_NONE) {
                        let mut out: AcOut = ((*a).outs)[(o as usize)];
                        let mut lo: usize = (at - (out.len as usize));
                        let mut idx: usize = (out.idx as usize);
                        let mut tie_ok: bool = if longest {
                            ((at > best_hi) || ((at == best_hi) && (idx < best_idx)))
                        } else {
                            (idx < best_idx)
                        };
                        if ((lo < best_lo) || ((lo == best_lo) && tie_ok))
                            && (!((*m).wrap_word) || ac_word_edges(&(*m), d, lo, at))
                        {
                            best_lo = lo;
                            best_hi = at;
                            best_idx = idx;
                        };
                        o = out.next;
                    }
                    if (nd.out_link == AC_NONE) {
                        break;
                    };
                    s = nd.out_link;
                }
            };
        };
        if (best_lo != usize::MAX) && ((at - best_lo) > (((*a).depth)[(st as usize)] as usize)) {
            break;
        };
    }
    if (best_lo == usize::MAX) {
        None
    } else {
        Some(Span {
            lo: best_lo,
            hi: best_hi,
        })
    }
}

// pkg/regex/aho.blood:557
pub fn ac_flat_find_bytes_general(
    mut a: &AhoCorasick,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    let mut dense: &[u32] = (&((*a).dense)[0..((*a).dense).len()]);
    let mut dmask: usize = (dense.len() - 1usize);
    if ((dense.len() < 256usize) || ((dense.len() & dmask) != 0usize)) {
        return None;
    };
    let mut has_skip: bool = (!((*a).fold) && ((*a).first_n > 0u8));
    let mut nib_ok: bool = (!(has_skip) && (*a).first_nib_ok);
    let mut lv: Lane<32> = Lane::<32>((*a).first_nib_lo);
    let mut hv: Lane<32> = Lane::<32>(ASCII_NIB_HI);
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut z: Lane<32> = Lane::<32>::splat(0u8);
    let mut st: u32 = 0u32;
    let mut at: usize = from;
    let mut best_lo: usize = usize::MAX;
    let mut best_hi: usize = 0usize;
    let mut best_idx: usize = usize::MAX;
    while (at < d.len()) {
        if (st == 0u32) {
            if has_skip && ((d.len() - at) >= 64usize) {
                let mut skip: usize = ac_first_mask(&(*a), d, at);
                if (skip == 0usize) {
                    at += 64usize;
                    continue;
                };
                at += ((skip).trailing_zeros() as usize);
            } else if nib_ok && ((d.len() - at) >= 32usize) {
                let mut v: Lane<32> = Lane::<32>::load(d, at);
                let mut pm: u32 =
                    (((lv).swizzle((v & m0f)) & (hv).swizzle((v >> sh4))).nev(z)).bitmask();
                if (pm == 0u32) {
                    at += 32usize;
                    continue;
                };
                at += ((pm as usize).trailing_zeros() as usize);
            };
        };
        let mut e: u32 = (dense)[(((st as usize) + ((d)[at] as usize)) & dmask)];
        at = (at + 1usize);
        st = (e & AC_OFF_MASK);
        if (e >= AC_MATCH_BIT) {
            ac_record_hits_bare(
                &(*a),
                (st >> 8u32),
                at,
                false,
                &mut (best_lo),
                &mut (best_hi),
                &mut (best_idx),
            );
        };
        if (best_lo != usize::MAX)
            && ((at - best_lo) > (((*a).depth)[((st >> 8u32) as usize)] as usize))
        {
            break;
        };
    }
    if (best_lo == usize::MAX) {
        None
    } else {
        Some(Span {
            lo: best_lo,
            hi: best_hi,
        })
    }
}

// pkg/regex/aho.blood:590
pub fn AhoCorasick_find_bytes_at(
    mut a: &AhoCorasick,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    if (from > d.len()) {
        return None;
    };
    if ((d.len() - from) < (*a).min_len) {
        return None;
    };
    if (((*a).dense_row).len() == 0usize) && (((*a).dense).len() >= 256usize) {
        if ((*a).first_n == 0u8) {
            return ac_flat_find_plain(&(*a), d, from, false);
        };
        return ac_flat_find_bytes_general(&(*a), d, from);
    };
    let mut st: u32 = 0;
    let mut at: usize = from;
    let mut best_lo: usize = usize::MAX;
    let mut best_hi: usize = 0;
    let mut best_idx: usize = usize::MAX;
    while (at < d.len()) {
        if (st == 0) && !((*a).fold) && ((*a).first_n > 0u8) && ((d.len() - at) >= 64) {
            let mut skip: usize = ac_first_mask(&(*a), d, at);
            if (skip == 0) {
                at = (at + 64);
                continue;
            };
            at = (at + ((skip).trailing_zeros() as usize));
        };
        let mut b: u8 = if (*a).fold {
            std_text_ascii_lower((d)[at])
        } else {
            (d)[at]
        };
        st = ac_step(&(*a), st, b);
        at = (at + 1);
        if ac_hits(&(*a), st) {
            let mut s: u32 = st;
            {
                loop {
                    let mut nd: AcNode = ((*a).nodes)[(s as usize)];
                    let mut o: u32 = nd.out;
                    while (o != AC_NONE) {
                        let mut out: AcOut = ((*a).outs)[(o as usize)];
                        let mut lo: usize = (at - (out.len as usize));
                        let mut idx: usize = (out.idx as usize);
                        if ((lo < best_lo) || ((lo == best_lo) && (idx < best_idx))) {
                            best_lo = lo;
                            best_hi = at;
                            best_idx = idx;
                        };
                        o = out.next;
                    }
                    if (nd.out_link == AC_NONE) {
                        break;
                    };
                    s = nd.out_link;
                }
            };
        };
        if (best_lo != usize::MAX) && ((at - best_lo) > (((*a).depth)[(st as usize)] as usize)) {
            break;
        };
    }
    if (best_lo == usize::MAX) {
        None
    } else {
        Some(Span {
            lo: best_lo,
            hi: best_hi,
        })
    }
}

// pkg/regex/aho.blood:647
pub fn AhoCorasick_find_candidate_at(
    mut a: &AhoCorasick,
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
) -> usize {
    match AhoCorasick_find_at(&(*a), &(*m), d, from) {
        Some(sp) => sp.lo,
        None => d.len(),
    }
}

// pkg/regex/aho.blood:656
pub fn extract_aho(mut parsed: &Parsed) -> Option<AhoCorasick> {
    if (((*parsed).anchored || (*parsed).mixed_anchor) || (*parsed).has_multiline) {
        return None;
    };
    let mut root: usize = pat_bare_root(&((*parsed).parts), (*parsed).root);
    match ((*parsed).parts)[root].clone() {
        Part::Choice { kids: kids } => {
            if ((kids).len() <= TEDDY_MAX_LITERALS) {
                return None;
            }
        }
        _ => return None,
    };
    let mut alts: Vec<String> = pat_literal_alts(&(*parsed));
    if ((alts).len() <= TEDDY_MAX_LITERALS) {
        return None;
    };
    aho_build(&(alts))
}

// pkg/regex/aho.blood:675
#[inline]
pub fn ac_next_scalar(mut m: &Matcher, mut d: &[u8], mut at: usize) -> (bool, bool) {
    if (at >= d.len()) {
        return (true, false);
    };
    let mut b: u8 = (d)[at];
    if (b < 128u8) {
        return (
            true,
            ((((*m).word_mask >> (((*m).alphabet.ascii)[(b as usize)] as usize)) & 1) != 0),
        );
    };
    let mut ws: WideStep = match_wide_step(&(*m), d, at);
    if (ws.width == 0) {
        return (false, false);
    };
    (true, ((((*m).word_mask >> ws.cls) & 1) != 0))
}

// pkg/regex/aho.blood:687
#[inline]
pub fn ac_word_edges(mut m: &Matcher, mut d: &[u8], mut lo: usize, mut hi: usize) -> bool {
    if match_prev_word_bytes(&(*m), d, lo) {
        return false;
    };
    let (nv, nw): (bool, bool) = ac_next_scalar(&(*m), d, hi);
    (nv && !(nw))
}
