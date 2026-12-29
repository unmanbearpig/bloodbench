// Ported from apps/bgrep/file/read.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file/read.blood:8
pub const HEAD_MAX: usize = 8192;

// apps/bgrep/file/read.blood:10
pub const HUGE: usize = 2097152;

// apps/bgrep/file/read.blood:17
pub const WALKED_WHOLE_MAX: usize = 262144;

// apps/bgrep/file/read.blood:19
pub const CHUNK: usize = 262144;

// apps/bgrep/file/read.blood:21
pub const READ_BLOCK: usize = 65536;

// apps/bgrep/file/read.blood:31
pub fn read_window_start(mut data: &[u8], mut at: usize, mut peek: bool) -> usize {
    let mut cap: usize = READ_BLOCK;
    let mut start: usize = 0;
    let mut end: usize = 0;
    let mut first: bool = peek;
    {
        loop {
            if ((end - start) == cap) {
                cap = (cap * 3);
            };
            let mut next: usize = if first { 3 } else { (start + cap) };
            first = false;
            if (next > at) {
                return start;
            };
            let mut lt: usize = last_line_end(&(&(data)[0..next]), end);
            end = next;
            if (lt > 0) {
                start = lt;
            };
        }
    }
}

// apps/bgrep/file/read.blood:50
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BinaryScan {
    Check,
    Allow,
}

// apps/bgrep/file/read.blood:54
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ReadPolicy {
    pub binary: BinaryScan,
    pub encoding: Encoding,
    pub known_size: Option<usize>,
    pub expect_reg: bool,
}

// apps/bgrep/file/read.blood:64
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BomKind {
    None,
    Utf8,
    Utf8Strict,
    Utf16Le,
    Utf16Be,
    Latin1,
    Windows1252,
}

// apps/bgrep/file/read.blood:68
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Utf16State {
    pub be: bool,
    pub has_odd: bool,
    pub odd: u8,
    pub pending_hi: u16,
    pub u8_len: u8,
    pub u8_b0: u8,
    pub u8_b1: u8,
    pub u8_b2: u8,
}

// apps/bgrep/file/read.blood:79
pub fn Utf16State_new(mut be: bool) -> Utf16State {
    Utf16State {
        be: be,
        has_odd: false,
        odd: 0u8,
        pending_hi: 0u16,
        u8_len: 0u8,
        u8_b0: 0u8,
        u8_b1: 0u8,
        u8_b2: 0u8,
    }
}

// apps/bgrep/file/read.blood:85
#[inline]
pub fn detect_bom(mut data: &[u8]) -> BomKind {
    if ((data.len() < 2) || ((data)[0] < 0xEFu8)) {
        return BomKind::None;
    };
    let mut b0: u8 = (data)[0];
    let mut b1: u8 = (data)[1];
    if (b0 == 0xFFu8) && (b1 == 0xFEu8) {
        return BomKind::Utf16Le;
    };
    if (b0 == 0xFEu8) && (b1 == 0xFFu8) {
        return BomKind::Utf16Be;
    };
    if (b0 == 0xEFu8) && (b1 == 0xBBu8) && (data.len() >= 3) && ((data)[2] == 0xBFu8) {
        return BomKind::Utf8;
    };
    BomKind::None
}

// apps/bgrep/file/read.blood:96
#[inline]
pub fn push_utf8_fffd(mut dst: &mut Bytes) -> () {
    (*dst).push(0xEFu8);
    (*dst).push(0xBFu8);
    (*dst).push(0xBDu8);
}

// apps/bgrep/file/read.blood:103
pub const WIN1252_C1: [u32; 32] = [
    0x20ACu32, 0x0081u32, 0x201Au32, 0x0192u32, 0x201Eu32, 0x2026u32, 0x2020u32, 0x2021u32,
    0x02C6u32, 0x2030u32, 0x0160u32, 0x2039u32, 0x0152u32, 0x008Du32, 0x017Du32, 0x008Fu32,
    0x0090u32, 0x2018u32, 0x2019u32, 0x201Cu32, 0x201Du32, 0x2022u32, 0x2013u32, 0x2014u32,
    0x02DCu32, 0x2122u32, 0x0161u32, 0x203Au32, 0x0153u32, 0x009Du32, 0x017Eu32, 0x0178u32,
];

// apps/bgrep/file/read.blood:111
pub fn transcode_win1252_chunk(mut src: &[u8], mut dst: &mut Bytes) -> () {
    if (src.len() == 0) {
        return ();
    };
    if std_bytes_is_ascii(src) {
        (*dst).extend_from_slice(src);
        return ();
    };
    (*dst).reserve(((src.len() + (src.len() / 4)) + 8));
    let mut run_start: usize = 0;
    for i in 0..src.len() {
        let mut b: u8 = (src)[i];
        if (b >= 0x80u8) {
            if (i > run_start) {
                (*dst).extend_from_slice(&(&(src)[run_start..i]));
            };
            let mut cp = if (b < 0xA0u8) {
                (WIN1252_C1)[((b - 0x80u8) as usize)]
            } else {
                (b as u32)
            };
            let _ = (*dst).push_scalar(cp);
            run_start = (i + 1);
        };
    }
    if (run_start < src.len()) {
        (*dst).extend_from_slice(&(&(src)[run_start..src.len()]));
    };
}

// apps/bgrep/file/read.blood:133
pub fn transcode_byte_enc_chunk(mut _bom: BomKind, mut src: &[u8], mut dst: &mut Bytes) -> () {
    transcode_win1252_chunk(src, &mut (*dst));
}

// apps/bgrep/file/read.blood:138
#[inline]
pub fn utf8_lead_info(mut b: u8) -> (u8, u8, u8) {
    if (b >= 0xC2u8) && (b <= 0xDFu8) {
        return (2u8, 0x80u8, 0xBFu8);
    };
    if (b == 0xE0u8) {
        return (3u8, 0xA0u8, 0xBFu8);
    };
    if (((b >= 0xE1u8) && (b <= 0xECu8)) || ((b >= 0xEEu8) && (b <= 0xEFu8))) {
        return (3u8, 0x80u8, 0xBFu8);
    };
    if (b == 0xEDu8) {
        return (3u8, 0x80u8, 0x9Fu8);
    };
    if (b == 0xF0u8) {
        return (4u8, 0x90u8, 0xBFu8);
    };
    if (b >= 0xF1u8) && (b <= 0xF3u8) {
        return (4u8, 0x80u8, 0xBFu8);
    };
    if (b == 0xF4u8) {
        return (4u8, 0x80u8, 0x8Fu8);
    };
    (0u8, 0u8, 0u8)
}

// apps/bgrep/file/read.blood:149
pub fn save_utf8_pending(mut st: &mut Utf16State, mut data: &[u8], mut from: usize) -> () {
    let mut rem: usize = (data.len() - from);
    (*st).u8_len = (rem as u8);
    (*st).u8_b0 = if (rem >= 1) { (data)[from] } else { 0u8 };
    (*st).u8_b1 = if (rem >= 2) { (data)[(from + 1)] } else { 0u8 };
    (*st).u8_b2 = if (rem >= 3) { (data)[(from + 2)] } else { 0u8 };
}

// apps/bgrep/file/read.blood:157
pub fn transcode_utf8_strict_body(
    mut data: &[u8],
    mut eof: bool,
    mut st: &mut Utf16State,
    mut dst: &mut Bytes,
) -> () {
    let mut n: usize = data.len();
    let mut i: usize = 0;
    while (i < n) {
        let mut b: u8 = (data)[i];
        if (b < 0x80u8) {
            let mut run: usize = i;
            i += 1;
            while (i < n) && ((data)[i] < 0x80u8) {
                i += 1;
            }
            (*dst).extend_from_slice(&(&(data)[run..i]));
            continue;
        };
        let (need, lo2, hi2) = utf8_lead_info(b);
        if (need == 0u8) {
            push_utf8_fffd(&mut (*dst));
            i += 1;
            continue;
        };
        if ((i + 1) >= n) {
            if !(eof) {
                save_utf8_pending(&mut (*st), data, i);
                return ();
            };
            push_utf8_fffd(&mut (*dst));
            break;
        };
        let mut b1: u8 = (data)[(i + 1)];
        if ((b1 < lo2) || (b1 > hi2)) {
            push_utf8_fffd(&mut (*dst));
            i += 1;
            continue;
        };
        if (need == 2u8) {
            (*dst).extend_from_slice(&(&(data)[i..(i + 2)]));
            i += 2;
            continue;
        };
        if ((i + 2) >= n) {
            if !(eof) {
                save_utf8_pending(&mut (*st), data, i);
                return ();
            };
            push_utf8_fffd(&mut (*dst));
            break;
        };
        let mut b2: u8 = (data)[(i + 2)];
        if ((b2 < 0x80u8) || (b2 > 0xBFu8)) {
            push_utf8_fffd(&mut (*dst));
            i += 2;
            continue;
        };
        if (need == 3u8) {
            (*dst).extend_from_slice(&(&(data)[i..(i + 3)]));
            i += 3;
            continue;
        };
        if ((i + 3) >= n) {
            if !(eof) {
                save_utf8_pending(&mut (*st), data, i);
                return ();
            };
            push_utf8_fffd(&mut (*dst));
            break;
        };
        let mut b3: u8 = (data)[(i + 3)];
        if ((b3 < 0x80u8) || (b3 > 0xBFu8)) {
            push_utf8_fffd(&mut (*dst));
            i += 3;
            continue;
        };
        (*dst).extend_from_slice(&(&(data)[i..(i + 4)]));
        i += 4;
    }
}

// apps/bgrep/file/read.blood:225
pub fn transcode_utf8_strict_chunk(
    mut st: &mut Utf16State,
    mut src: &[u8],
    mut eof: bool,
    mut dst: &mut Bytes,
) -> () {
    if ((*st).u8_len == 0u8) {
        if (src.len() == 0) {
            return ();
        };
        if std_bytes_is_valid_utf8(src) {
            (*dst).extend_from_slice(src);
            return ();
        };
        (*dst).reserve((src.len() + 16));
        transcode_utf8_strict_body(src, eof, &mut (*st), &mut (*dst));
        return ();
    };
    let mut pend: usize = ((*st).u8_len as usize);
    if (src.len() == 0) {
        if eof {
            push_utf8_fffd(&mut (*dst));
            (*st).u8_len = 0u8;
        };
        return ();
    };
    let mut joined: Bytes = Vec::<u8>::with_capacity((pend + src.len()));
    if (pend >= 1) {
        (joined).push((*st).u8_b0);
    };
    if (pend >= 2) {
        (joined).push((*st).u8_b1);
    };
    if (pend >= 3) {
        (joined).push((*st).u8_b2);
    };
    (*st).u8_len = 0u8;
    (joined).extend_from_slice(src);
    (*dst).reserve(((joined).len() + 16));
    transcode_utf8_strict_body(&((joined).as_slice()), eof, &mut (*st), &mut (*dst));
}

// apps/bgrep/file/read.blood:255
#[inline]
pub fn push_utf16_unit(mut st: &mut Utf16State, mut u: u16, mut dst: &mut Bytes) -> () {
    if ((*st).pending_hi != 0u16) {
        if (u >= 0xDC00u16) && (u <= 0xDFFFu16) {
            let mut cp: u32 = ((0x10000u32 + ((((*st).pending_hi - 0xD800u16) as u32) << 10u32))
                + ((u - 0xDC00u16) as u32));
            (*st).pending_hi = 0u16;
            (*dst).push(((0xF0u32 | (cp >> 18u32)) as u8));
            (*dst).push(((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8));
            (*dst).push(((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8));
            (*dst).push(((0x80u32 | (cp & 0x3Fu32)) as u8));
            return ();
        };
        push_utf8_fffd(&mut (*dst));
        (*st).pending_hi = 0u16;
    };
    if (u < 0x80u16) {
        (*dst).push((u as u8));
    } else if (u < 0x800u16) {
        (*dst).push(((0xC0u16 | (u >> 6u16)) as u8));
        (*dst).push(((0x80u16 | (u & 0x3Fu16)) as u8));
    } else if (u >= 0xD800u16) && (u <= 0xDBFFu16) {
        (*st).pending_hi = u;
    } else if (u >= 0xDC00u16) && (u <= 0xDFFFu16) {
        push_utf8_fffd(&mut (*dst));
    } else {
        (*dst).push(((0xE0u16 | (u >> 12u16)) as u8));
        (*dst).push(((0x80u16 | ((u >> 6u16) & 0x3Fu16)) as u8));
        (*dst).push(((0x80u16 | (u & 0x3Fu16)) as u8));
    };
}

// apps/bgrep/file/read.blood:287
pub fn transcode_utf16_chunk(
    mut st: &mut Utf16State,
    mut src: &[u8],
    mut eof: bool,
    mut dst: &mut Bytes,
) -> () {
    (*dst).reserve(((src.len() / 2) + 8));
    let mut i: usize = 0;
    if (*st).has_odd && (src.len() > 0) {
        let mut a: u16 = ((*st).odd as u16);
        let mut b: u16 = ((src)[0] as u16);
        (*st).has_odd = false;
        {
            let a_1 = if (*st).be {
                ((a << 8u16) | b)
            } else {
                (a | (b << 8u16))
            };
            push_utf16_unit(&mut (*st), a_1, &mut (*dst))
        };
        i = 1;
    };
    let mut lim: usize = if (src.len() > i) { (src.len() - 1) } else { 0 };
    let mut lo_off: usize = if (*st).be { 1 } else { 0 };
    let mut hi_off: usize = if (*st).be { 0 } else { 1 };
    while (i < lim) {
        let mut lo: u8 = (src)[(i + lo_off)];
        let mut hi: u8 = (src)[(i + hi_off)];
        if ((*st).pending_hi == 0u16) && (hi == 0u8) && (lo < 128u8) {
            (*dst).push(lo);
        } else {
            push_utf16_unit(
                &mut (*st),
                ((lo as u16) | ((hi as u16) << 8u16)),
                &mut (*dst),
            );
        };
        i += 2;
    }
    if (i < src.len()) {
        (*st).has_odd = true;
        (*st).odd = (src)[i];
    };
    if eof {
        if ((*st).pending_hi != 0u16) {
            push_utf8_fffd(&mut (*dst));
            (*st).pending_hi = 0u16;
        };
        if (*st).has_odd {
            push_utf8_fffd(&mut (*dst));
            (*st).has_odd = false;
        };
    };
}

// apps/bgrep/file/read.blood:318
#[inline]
pub fn is_utf16_bom(mut b: BomKind) -> bool {
    ((matches!(b, BomKind::Utf16Le)) || (matches!(b, BomKind::Utf16Be)))
}

// apps/bgrep/file/read.blood:321
#[inline]
pub fn is_byte_enc_bom(mut b: BomKind) -> bool {
    ((matches!(b, BomKind::Latin1)) || (matches!(b, BomKind::Windows1252)))
}

// apps/bgrep/file/read.blood:324
#[inline]
pub fn is_utf8_strict_bom(mut b: BomKind) -> bool {
    matches!(b, BomKind::Utf8Strict)
}

// apps/bgrep/file/read.blood:329
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Transcoder {
    pub bom: BomKind,
    pub st: Utf16State,
}

// apps/bgrep/file/read.blood:334
pub fn Transcoder_passthrough() -> Transcoder {
    Transcoder {
        bom: BomKind::None,
        st: Utf16State_new(false),
    }
}

// apps/bgrep/file/read.blood:338
pub fn Transcoder_from_bom(mut bom: BomKind) -> Transcoder {
    Transcoder {
        bom: bom,
        st: Utf16State_new(matches!(bom, BomKind::Utf16Be)),
    }
}

// apps/bgrep/file/read.blood:346
pub fn resolve_head_encoding(mut enc: Encoding, mut data: &[u8]) -> (BomKind, usize) {
    if let Encoding::None = (enc) {
        return (BomKind::None, 0);
    };
    let mut bom: BomKind = detect_bom(data);
    if ((matches!(bom, BomKind::Utf16Le)) || (matches!(bom, BomKind::Utf16Be))) {
        return (bom, 2);
    };
    match enc {
        Encoding::None => (BomKind::None, 0),
        Encoding::Auto => {
            if let BomKind::Utf8 = (bom) {
                (BomKind::Utf8, 3)
            } else {
                (BomKind::None, 0)
            }
        }
        Encoding::Utf8 => {
            if let BomKind::Utf8 = (bom) {
                (BomKind::Utf8Strict, 3)
            } else {
                (BomKind::Utf8Strict, 0)
            }
        }
        Encoding::Utf16 => (BomKind::Utf16Le, 0),
        Encoding::Utf16Le => (BomKind::Utf16Le, 0),
        Encoding::Utf16Be => (BomKind::Utf16Be, 0),
        Encoding::Latin1 => {
            if let BomKind::Utf8 = (bom) {
                (BomKind::Latin1, 3)
            } else {
                (BomKind::Latin1, 0)
            }
        }
        Encoding::Windows1252 => {
            if let BomKind::Utf8 = (bom) {
                (BomKind::Windows1252, 3)
            } else {
                (BomKind::Windows1252, 0)
            }
        }
    }
}

// apps/bgrep/file/read.blood:362
pub fn Transcoder_sniff(mut enc: Encoding, mut data: &[u8]) -> (Transcoder, usize) {
    let (bom, skip) = resolve_head_encoding(enc, data);
    (Transcoder_from_bom(bom), skip)
}

// apps/bgrep/file/read.blood:368
#[inline]
pub fn Transcoder_needs_decode(mut tc: Transcoder) -> bool {
    ((is_utf16_bom(tc.bom) || is_byte_enc_bom(tc.bom)) || is_utf8_strict_bom(tc.bom))
}

// apps/bgrep/file/read.blood:372
pub fn Transcoder_decode_chunk(
    mut tc: &mut Transcoder,
    mut src: &[u8],
    mut eof: bool,
    mut dst: &mut Bytes,
) -> () {
    if is_utf16_bom((*tc).bom) {
        transcode_utf16_chunk(&mut ((*tc).st), src, eof, &mut (*dst));
    } else if is_utf8_strict_bom((*tc).bom) {
        transcode_utf8_strict_chunk(&mut ((*tc).st), src, eof, &mut (*dst));
    } else if is_byte_enc_bom((*tc).bom) {
        if (src.len() > 0) {
            transcode_byte_enc_chunk((*tc).bom, src, &mut (*dst));
        };
    } else if (src.len() > 0) {
        (*dst).extend_from_slice(src);
    };
}

// apps/bgrep/file/read.blood:385
pub fn Transcoder_read_decoded(
    mut tc: &mut Transcoder,
    mut fd: &std_os_Fd,
    mut step: usize,
    mut raw: &mut Bytes,
    mut dst: &mut Bytes,
) -> Result<bool, Errno> {
    Ok({
        if !(Transcoder_needs_decode((*tc))) {
            return Ok(((read_append(&(*fd), &mut (*dst), step, step))? == 0));
        };
        (*raw).clear();
        let mut got: usize = (read_append(&(*fd), &mut (*raw), step, step))?;
        if (got == 0) {
            Transcoder_decode_chunk(&mut (*tc), &((*raw).as_slice()), true, &mut (*dst));
            return Ok(true);
        };
        Transcoder_decode_chunk(&mut (*tc), &((*raw).as_slice()), false, &mut (*dst));
        false
    })
}

// apps/bgrep/file/read.blood:404
#[derive(Clone, Debug, PartialEq)]
pub enum Load {
    Binary {
        at: usize,
        stream: bool,
    },
    Whole,
    Huge {
        fd: std_os_Fd,
        size: usize,
    },
    HugeBom {
        fd: std_os_Fd,
        size: usize,
        tc: Transcoder,
    },
    Failed {
        code: i32,
    },
}

// apps/bgrep/file/read.blood:412
pub fn read_policy(mut opts: &Options) -> ReadPolicy {
    ReadPolicy {
        binary: if (*opts).text {
            BinaryScan::Allow
        } else {
            BinaryScan::Check
        },
        encoding: (*opts).encoding,
        known_size: None,
        expect_reg: false,
    }
}

// apps/bgrep/file/read.blood:421
pub fn read_lean(mut path: &[u8], mut into: &mut Bytes, mut policy: ReadPolicy) -> Load {
    let mut step: usize = if ((*into).capacity() >= READ_BLOCK) {
        READ_BLOCK
    } else {
        HEAD_MAX
    };
    read_lean_step(path, &mut (*into), step, policy)
}

// apps/bgrep/file/read.blood:427
pub fn read_lean_in_dir(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut into: &mut Bytes,
    mut policy: ReadPolicy,
) -> Load {
    (*into).clear();
    let mut opened: Result<std_os_Fd, i32> = match (|| -> Result<_, Errno> {
        Ok({ Ok(((*dir).open_file_at_in((*names).clone(), off, len))?) })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    match opened.clone() {
        Err(code) => Load::Failed { code: code },
        Ok(fd) => read_lean_fd64(fd.clone(), &mut (*into), policy, WALKED_WHOLE_MAX),
    }
}

// apps/bgrep/file/read.blood:437
pub fn read_lean_step(
    mut path: &[u8],
    mut into: &mut Bytes,
    mut head_step: usize,
    mut policy: ReadPolicy,
) -> Load {
    (*into).clear();
    let mut opened: Result<std_os_Fd, i32> =
        match (|| -> Result<_, Errno> { Ok({ Ok((open_read_bytes(path))?) }) })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
    match opened.clone() {
        Err(code) => Load::Failed { code: code },
        Ok(fd) => read_lean_fd(fd.clone(), &mut (*into), head_step, HUGE, policy),
    }
}

// apps/bgrep/file/read.blood:447
pub fn fd_stat_reg(mut fd: &std_os_Fd) -> (bool, usize) {
    match (|| -> Result<_, Errno> {
        Ok({
            let mut st: std_sys_CStat = ((*fd).fstat())?;
            if ((std_sys_stat_mode(st) & 0xF000u16) == 0x8000u16) {
                let mut sz: i64 = std_sys_stat_size(st);
                (true, if (sz > 0) { (sz as usize) } else { 0usize })
            } else {
                (false, 0usize)
            }
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => (false, 0usize),
    }
}

// apps/bgrep/file/read.blood:459
pub fn stat_reg_cached(
    mut fd: &std_os_Fd,
    mut cached: &mut Option<(bool, usize)>,
) -> (bool, usize) {
    match (*cached) {
        Some(v) => v,
        None => {
            let mut v: (bool, usize) = fd_stat_reg(&(*fd));
            (*cached) = Some(v);
            v
        }
    }
}

// apps/bgrep/file/read.blood:472
pub fn finish_read_transcoded_fd(
    mut fd: std_os_Fd,
    mut tc: &mut Transcoder,
    mut bom_skip: usize,
    mut known: usize,
    mut raw: &mut Bytes,
    mut into: &mut Bytes,
    mut check_binary: bool,
    mut whole_max: usize,
) -> Load {
    let mut binary_at: Option<usize> = None;
    let mut binary_stream: bool = false;
    let mut is_huge: bool = false;
    let mut huge_raw_min: usize = if is_utf16_bom((*tc).bom) {
        (whole_max * 2)
    } else {
        whole_max
    };
    (*into).clear();
    let mut failed: Option<i32> = match (|| -> Result<_, Errno> {
        Ok({
            let mut first_eof: bool = ((known > 0) && ((*raw).len() == known));
            let mut rv0: &[u8] = (*raw).as_slice();
            let mut head_hi: usize = if (rv0.len() <= HEAD_MAX) {
                rv0.len()
            } else {
                HEAD_MAX
            };
            let mut head_eof: bool = (first_eof && (head_hi == rv0.len()));
            if (head_hi > bom_skip) {
                Transcoder_decode_chunk(
                    &mut (*tc),
                    &(&(rv0)[bom_skip..head_hi]),
                    head_eof,
                    &mut (*into),
                );
            } else if head_eof {
                Transcoder_decode_chunk(&mut (*tc), &(&(rv0)[0..0]), true, &mut (*into));
            };
            if check_binary && ((*into).len() > 0) {
                let mut nul: usize = find_nul_range(&((*into).as_slice()), 0, (*into).len());
                if (nul < (*into).len()) {
                    binary_at = Some(nul);
                };
            };
            if (rv0.len() > head_hi) && (matches!(binary_at, None)) {
                let mut prev0: usize = (*into).len();
                Transcoder_decode_chunk(
                    &mut (*tc),
                    &(&(rv0)[head_hi..rv0.len()]),
                    first_eof,
                    &mut (*into),
                );
                if check_binary && ((*into).len() > prev0) {
                    let mut nul: usize =
                        find_nul_range(&((*into).as_slice()), prev0, (*into).len());
                    if (nul < (*into).len()) {
                        binary_at = Some(nul);
                        binary_stream = true;
                    };
                };
            };
            if !(first_eof) && (matches!(binary_at, None)) {
                if (known >= huge_raw_min) {
                    is_huge = true;
                } else {
                    {
                        loop {
                            (*raw).clear();
                            let mut more: usize = ((*raw).read_from_fd(fd.clone(), READ_BLOCK))?;
                            let mut prev_out: usize = (*into).len();
                            if (more == 0) {
                                Transcoder_decode_chunk(
                                    &mut (*tc),
                                    &((*raw).as_slice()),
                                    true,
                                    &mut (*into),
                                );
                                break;
                            };
                            Transcoder_decode_chunk(
                                &mut (*tc),
                                &((*raw).as_slice()),
                                false,
                                &mut (*into),
                            );
                            if check_binary {
                                let mut nul: usize =
                                    find_nul_range(&((*into).as_slice()), prev_out, (*into).len());
                                if (nul < (*into).len()) {
                                    binary_at = Some(nul);
                                    binary_stream = true;
                                    break;
                                };
                            };
                            if ((*into).len() >= whole_max) {
                                is_huge = true;
                                break;
                            };
                        }
                    };
                };
            };
            None
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Some(code),
    };
    match failed {
        Some(code) => {
            (*into).clear();
            std_os_close_quiet(fd.clone());
            Load::Failed { code: code }
        }
        None => match binary_at {
            Some(at) => {
                std_os_close_quiet(fd.clone());
                Load::Binary {
                    at: at,
                    stream: binary_stream,
                }
            }
            None => {
                if is_huge {
                    Load::HugeBom {
                        fd: fd.clone(),
                        size: 0,
                        tc: (*tc),
                    }
                } else {
                    std_os_close_quiet(fd.clone());
                    Load::Whole
                }
            }
        },
    }
}

// apps/bgrep/file/read.blood:547
#[inline]
pub fn has_partial_bom(mut enc: Encoding, mut data: &[u8]) -> bool {
    if ((matches!(enc, Encoding::None)) || (data.len() >= 3)) {
        return false;
    };
    if (data.len() == 1) {
        let mut b0: u8 = (data)[0];
        return (((b0 == 0xEFu8) || (b0 == 0xFEu8)) || (b0 == 0xFFu8));
    };
    (((data.len() == 2) && ((data)[0] == 0xEFu8)) && ((data)[1] == 0xBBu8))
}

// apps/bgrep/file/read.blood:556
pub fn sniff_head_encoding(
    mut enc: Encoding,
    mut into: &mut Bytes,
    mut raw_enc: &mut Bytes,
) -> (Transcoder, usize) {
    if let Encoding::Auto = (enc) {
        if (((*into).len() < 2) || (((*into).as_slice())[0] < 0xEFu8)) {
            return (Transcoder_passthrough(), 0);
        };
    } else if let Encoding::None = (enc) {
        return (Transcoder_passthrough(), 0);
    };
    let (mut tc, skip) = Transcoder_sniff(enc, &((*into).as_slice()));
    if Transcoder_needs_decode(tc) {
        let mut cap: usize = if ((*into).len() > READ_BLOCK) {
            (*into).len()
        } else {
            READ_BLOCK
        };
        (*raw_enc) = Vec::<u8>::with_capacity(cap);
        (*raw_enc).extend_from_slice(&((*into).as_slice()));
        (*into).clear();
    } else if let BomKind::Utf8 = (tc.bom) {
        (*into).consume(3);
    };
    (tc, skip)
}

// apps/bgrep/file/read.blood:575
pub fn read_lean_fd64(
    mut fd: std_os_Fd,
    mut into: &mut Bytes,
    mut policy: ReadPolicy,
    mut whole_max: usize,
) -> Load {
    if ((*into).capacity() < READ_BLOCK) {
        (*into) = Vec::<u8>::with_capacity(READ_BLOCK);
    } else {
        (*into).clear();
    };
    read_lean_fd(fd.clone(), &mut (*into), READ_BLOCK, whole_max, policy)
}

// apps/bgrep/file/read.blood:583
pub fn read_lean_fd_from_head(
    mut fd: std_os_Fd,
    mut into: &mut Bytes,
    mut init_cap: usize,
    mut first_got: usize,
    mut init_eof: bool,
    mut whole_max: usize,
    mut policy: ReadPolicy,
) -> Load {
    read_lean_fd_body(
        fd.clone(),
        &mut (*into),
        true,
        init_cap,
        first_got,
        init_eof,
        whole_max,
        policy,
    )
}

// apps/bgrep/file/read.blood:590
pub fn read_lean_fd(
    mut fd: std_os_Fd,
    mut into: &mut Bytes,
    mut head_step: usize,
    mut whole_max: usize,
    mut policy: ReadPolicy,
) -> Load {
    let mut fast64: bool = ((head_step >= READ_BLOCK) && ((*into).capacity() >= READ_BLOCK));
    let mut init_cap: usize = (*into).capacity();
    let mut init_eof: bool = false;
    let mut first_got: usize = 0;
    let mut head_err: Option<i32> = match (|| -> Result<_, Errno> {
        Ok({
            if fast64 {
                first_got = ((*into).read_from_fd(fd.clone(), READ_BLOCK))?;
                init_eof = (first_got == 0);
            } else {
                while ((*into).len() < HEAD_MAX) {
                    let mut rem: usize = (HEAD_MAX - (*into).len());
                    let mut ask: usize = if (head_step > 0) && (head_step < rem) {
                        head_step
                    } else {
                        rem
                    };
                    if ((read_append(&(fd), &mut (*into), rem, ask))? == 0) {
                        init_eof = true;
                        break;
                    };
                }
            };
            None
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Some(code),
    };
    if let Some(code) = (head_err) {
        (*into).clear();
        std_os_close_quiet(fd.clone());
        return Load::Failed { code: code };
    };
    read_lean_fd_body(
        fd.clone(),
        &mut (*into),
        fast64,
        init_cap,
        first_got,
        init_eof,
        whole_max,
        policy,
    )
}

// apps/bgrep/file/read.blood:616
pub fn read_lean_fd_body(
    mut fd: std_os_Fd,
    mut into: &mut Bytes,
    mut fast64: bool,
    mut init_cap: usize,
    mut first_got: usize,
    mut init_eof: bool,
    mut whole_max: usize,
    mut policy: ReadPolicy,
) -> Load {
    let mut check_binary: bool = matches!(policy.binary, BinaryScan::Check);
    let mut enc: Encoding = policy.encoding;
    let mut binary_at: Option<usize> = None;
    let mut huge_size: usize = 0;
    let mut stream_non_reg: bool = false;
    let mut tc: Transcoder = Transcoder_passthrough();
    let mut bom_skip: usize = 0;
    let mut raw_enc: Bytes = Vec::<u8>::new();
    let mut stat_cached: Option<(bool, usize)> = None;
    let mut failed: Option<i32> = match (|| -> Result<_, Errno> {
        Ok({
            let mut eof: bool = init_eof;
            let mut got: usize = first_got;
            while !(eof) && has_partial_bom(enc, &((*into).as_slice())) {
                let mut need: usize = (3 - (*into).len());
                let mut n: usize = ((*into).read_from_fd(fd.clone(), need))?;
                if (n == 0) {
                    eof = true;
                } else {
                    got += n;
                };
            }
            let (tc_res, sk_res) = sniff_head_encoding(enc, &mut (*into), &mut (raw_enc));
            tc = tc_res;
            bom_skip = sk_res;
            if !(Transcoder_needs_decode(tc)) {
                if check_binary && ((*into).len() > 0) {
                    let mut nul: usize = find_nul_range(&((*into).as_slice()), 0, (*into).len());
                    if (nul < (*into).len()) {
                        binary_at = Some(nul);
                    };
                };
                if !(fast64) && !(eof) && (matches!(binary_at, None)) {
                    while ((*into).len() < READ_BLOCK) {
                        let mut prev: usize = (*into).len();
                        let mut rem: usize = (READ_BLOCK - prev);
                        if ((read_append(&(fd), &mut (*into), rem, rem))? == 0) {
                            eof = true;
                            break;
                        };
                        if check_binary {
                            let mut nul: usize =
                                find_nul_range(&((*into).as_slice()), prev, (*into).len());
                            if (nul < (*into).len()) {
                                binary_at = Some(nul);
                                break;
                            };
                        };
                    }
                };
                let mut probed_short: bool = false;
                if !(eof)
                    && (matches!(binary_at, None))
                    && fast64
                    && policy.expect_reg
                    && (matches!(policy.known_size, None))
                    && (got > 0)
                    && (got < READ_BLOCK)
                {
                    let mut prev: usize = (*into).len();
                    if (((*into).read_from_fd(fd.clone(), READ_BLOCK))? == 0) {
                        eof = true;
                    } else {
                        probed_short = true;
                        if check_binary {
                            let mut nul: usize =
                                find_nul_range(&((*into).as_slice()), prev, (*into).len());
                            if (nul < (*into).len()) {
                                binary_at = Some(nul);
                            };
                        };
                    };
                };
                if !(eof) && (matches!(binary_at, None)) {
                    let mut bom_len: usize = if let BomKind::Utf8 = (tc.bom) { 3 } else { 0 };
                    let mut known: usize = match policy.known_size {
                        Some(ks) => {
                            stat_cached = Some((true, ks));
                            ks
                        }
                        None => (stat_reg_cached(&(fd), &mut (stat_cached))).1,
                    };
                    let mut target_len: usize = if (known >= bom_len) {
                        (known - bom_len)
                    } else {
                        0
                    };
                    let mut done_fast: bool = ((((fast64 && !(probed_short)) && (known > 0))
                        && (got == known))
                        && (got < init_cap));
                    let mut done_step: bool =
                        ((!(fast64) && (known > 0)) && (known == ((*into).len() + bom_len)));
                    if (target_len >= whole_max) {
                        huge_size = target_len;
                    } else if (known == 0)
                        && !(policy.expect_reg)
                        && ((*into).len() >= READ_BLOCK)
                        && !((stat_reg_cached(&(fd), &mut (stat_cached))).0)
                    {
                        stream_non_reg = true;
                    } else if !(done_fast) && !(done_step) {
                        if (target_len > (*into).len()) {
                            (*into).reserve((target_len - (*into).len()));
                        };
                        {
                            loop {
                                let mut prev: usize = (*into).len();
                                let mut more: usize = if fast64 && (target_len > prev) {
                                    ((*into).read_from_fd(fd.clone(), READ_BLOCK))?
                                } else {
                                    (read_append(&(fd), &mut (*into), READ_BLOCK, READ_BLOCK))?
                                };
                                if (more == 0) {
                                    break;
                                };
                                if check_binary {
                                    let mut nul: usize =
                                        find_nul_range(&((*into).as_slice()), prev, (*into).len());
                                    if (nul < (*into).len()) {
                                        binary_at = Some(nul);
                                        break;
                                    };
                                };
                                if (known == 0)
                                    && !(policy.expect_reg)
                                    && ((*into).len() >= READ_BLOCK)
                                    && !((stat_reg_cached(&(fd), &mut (stat_cached))).0)
                                {
                                    stream_non_reg = true;
                                    break;
                                };
                                if (known > 0)
                                    && ((*into).len() >= target_len)
                                    && ((fast64 && (first_got >= init_cap))
                                        || (!(fast64) && (known > READ_BLOCK)))
                                {
                                    break;
                                };
                                if ((*into).len() >= whole_max) {
                                    let mut k2: usize = if (known >= ((*into).len() + bom_len)) {
                                        known
                                    } else {
                                        std_os_regular_file_size(fd.clone())
                                    };
                                    let mut live_target: usize =
                                        if (k2 >= bom_len) { (k2 - bom_len) } else { 0 };
                                    huge_size = if (live_target >= whole_max) {
                                        live_target
                                    } else {
                                        0
                                    };
                                    break;
                                };
                            }
                        };
                    };
                };
            };
            None
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Some(code),
    };
    if (matches!(failed, None)) && Transcoder_needs_decode(tc) {
        let (is_reg, known) = stat_reg_cached(&(fd), &mut (stat_cached));
        if !(is_reg) {
            (*into) = raw_enc.clone();
            return Load::Huge {
                fd: fd.clone(),
                size: 0,
            };
        };
        return finish_read_transcoded_fd(
            fd.clone(),
            &mut (tc),
            bom_skip,
            known,
            &mut (raw_enc),
            &mut (*into),
            check_binary,
            whole_max,
        );
    };
    match failed {
        Some(code) => {
            (*into).clear();
            std_os_close_quiet(fd.clone());
            Load::Failed { code: code }
        }
        None => match binary_at {
            Some(at) => {
                if !((stat_reg_cached(&(fd), &mut (stat_cached))).0) {
                    if let BomKind::Utf8 = (tc.bom) {
                        Load::HugeBom {
                            fd: fd.clone(),
                            size: 0,
                            tc: tc,
                        }
                    } else {
                        Load::Huge {
                            fd: fd.clone(),
                            size: 0,
                        }
                    }
                } else {
                    std_os_close_quiet(fd.clone());
                    Load::Binary {
                        at: at,
                        stream: (at >= READ_BLOCK),
                    }
                }
            }
            None => {
                if ((stream_non_reg || (huge_size >= whole_max)) || ((*into).len() >= whole_max)) {
                    let mut bom_len: usize = if let BomKind::Utf8 = (tc.bom) { 3 } else { 0 };
                    let mut raw_sz: usize = if stream_non_reg {
                        0
                    } else if (huge_size >= whole_max) {
                        huge_size
                    } else {
                        let mut rs: usize = std_os_regular_file_size(fd.clone());
                        if (rs >= bom_len) { (rs - bom_len) } else { 0 }
                    };
                    if let BomKind::Utf8 = (tc.bom) {
                        Load::HugeBom {
                            fd: fd.clone(),
                            size: raw_sz,
                            tc: tc,
                        }
                    } else {
                        Load::Huge {
                            fd: fd.clone(),
                            size: raw_sz,
                        }
                    }
                } else {
                    std_os_close_quiet(fd.clone());
                    Load::Whole
                }
            }
        },
    }
}

// apps/bgrep/file/read.blood:771
pub fn read_append(
    mut fd: &std_os_Fd,
    mut into: &mut Bytes,
    mut spare: usize,
    mut count: usize,
) -> Result<usize, Errno> {
    Ok({
        if ((*into).capacity() == 0) && (spare == count) {
            (*into) = Vec::<u8>::with_capacity(count);
        } else {
            (*into).reserve(spare);
        };
        let mut start: usize = (*into).len();
        let mut free: usize = ((*into).capacity() - start);
        if (count == 0) {
            return Ok(0);
        };
        if (free == 0) {
            return Ok(((*into).read_from_fd_upto((*fd).clone(), count))?);
        };
        if (free <= count) {
            return Ok(((*into).read_from_fd((*fd).clone(), 0))?);
        };
        let mut end: usize = std_os_io_end(start, (start + count));
        (*into).resize(end, 0u8);
        let mut n: usize = match (|| -> Result<_, Errno> {
            Ok({
                let mut tail: &mut [u8] = {
                    let end = end;
                    &mut (*into)[start..end]
                };
                ((*fd).read(tail))?
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => {
                (*into).truncate(start);
                return Err(Errno { code: code });
            }
        };
        (*into).truncate((start + n));
        n
    })
}

// apps/bgrep/file/read.blood:796
pub fn last_term_end(mut data: &[u8], mut from: usize, mut term: u8) -> usize {
    let mut i: usize = data.len();
    while (i > from) {
        if ((data)[(i - 1)] == term) {
            return i;
        };
        i -= 1;
    }
    0
}

// apps/bgrep/file/read.blood:806
pub fn last_line_end(mut data: &[u8], mut from: usize) -> usize {
    last_term_end(data, from, NL)
}
