//! Standard primitives used by the translated regex package.
use super::*;
use std::ops::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Malformed {
    pub at: usize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotFound {}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BChar {
    pub value: u32,
}
macro_rules! errors {($($t:ty),*)=>{$(impl std::fmt::Display for $t{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{:?}",self)}}impl std::error::Error for $t{})*}}
errors!(Refused, Malformed, NotFound, MatchLimitExceeded);
pub const FNV_PRIME: usize = 1099511628211;
pub const FNV_BASIS: usize = 14695981039346656037;
pub fn std_os_macos() -> bool {
    cfg!(target_os = "macos")
}
pub fn std_u64_saturating_add(a: usize, b: usize) -> usize {
    a.saturating_add(b)
}
pub fn std_u64_saturating_mul(a: usize, b: usize) -> usize {
    a.saturating_mul(b)
}
pub trait Clear {
    fn clear_lowest(self) -> Self;
}
impl Clear for usize {
    fn clear_lowest(self) -> Self {
        self & (self - 1)
    }
}
impl Clear for u32 {
    fn clear_lowest(self) -> Self {
        self & (self - 1)
    }
}
pub trait Text {
    fn scalar_at(&self, i: usize) -> u32;
    fn push_scalar(&mut self, c: u32);
}
impl Text for String {
    fn scalar_at(&self, i: usize) -> u32 {
        self[i..].chars().next().unwrap() as u32
    }
    fn push_scalar(&mut self, c: u32) {
        self.push(char::from_u32(c).unwrap())
    }
}
pub trait ScalarAt {
    fn scalar_at(&self, i: usize) -> u32;
}
impl ScalarAt for str {
    fn scalar_at(&self, i: usize) -> u32 {
        self[i..].chars().next().unwrap() as u32
    }
}
pub fn std_text_ascii_lower(c: u8) -> u8 {
    c.to_ascii_lowercase()
}
pub fn std_text_from_scalar(c: u32) -> String {
    char::from_u32(c)
        .unwrap_or(char::REPLACEMENT_CHARACTER)
        .into()
}
pub fn std_text_scalar_len(c: u8) -> usize {
    match c {
        0..=127 => 1,
        128..=223 => 2,
        224..=239 => 3,
        _ => 4,
    }
}
pub fn std_text_is_whitespace(c: BChar) -> bool {
    char::from_u32(c.value).is_some_and(char::is_whitespace)
}
pub fn std_text_lower_char(c: BChar) -> BChar {
    BChar {
        value: char::from_u32(c.value)
            .unwrap()
            .to_lowercase()
            .next()
            .unwrap() as u32,
    }
}
pub fn std_text_is_ascii_alpha(c: u8) -> bool {
    c.is_ascii_alphabetic()
}
pub fn std_text_is_ascii_alnum(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}
pub fn std_text_is_ascii_digit(c: u8) -> bool {
    c.is_ascii_digit()
}
pub fn std_num_digit_value(c: u8) -> u8 {
    (c as char).to_digit(36).unwrap_or(255) as u8
}
pub fn std_enc_hex_digit_upper(c: u8) -> u8 {
    b"0123456789ABCDEF"[(c & 15) as usize]
}
pub fn std_enc_hex_nibble(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|n| n as u8)
}
pub fn utf8(data: &[u8]) -> Result<String, Malformed> {
    std::str::from_utf8(data)
        .map(str::to_owned)
        .map_err(|e| Malformed {
            at: e.valid_up_to(),
        })
}
pub fn std_bytes_to_str(data: &[u8]) -> Result<String, Malformed> {
    utf8(data)
}
pub fn std_bytes_eq(x: &[u8], y: &[u8]) -> bool {
    x == y
}
pub fn std_bytes_is_ascii(x: &[u8]) -> bool {
    x.is_ascii()
}
pub fn std_bytes_is_valid_utf8(x: &[u8]) -> bool {
    std::str::from_utf8(x).is_ok()
}
pub fn std_bytes_utf8_step(x: &[u8], at: usize) -> Result<usize, Malformed> {
    let b = *x.get(at).ok_or(Malformed { at })?;
    let n = std_text_scalar_len(b);
    if !(b < 128 || (194..=244).contains(&b)) {
        return Err(Malformed { at });
    }
    for j in 1..n {
        let bad = Malformed { at: at + j };
        let c = *x.get(at + j).ok_or(bad)?;
        if c & 0xc0 != 0x80
            || j == 1
                && matches!(
                    (b, c),
                    (224, 0..=159) | (237, 160..) | (240, 0..=143) | (244, 144..)
                )
        {
            return Err(bad);
        }
    }
    Ok(n)
}
pub fn std_bytes_encode_utf8_at(dst: &mut [u8], at: usize, c: u32) -> Result<usize, Malformed> {
    let ch = char::from_u32(c).ok_or(Malformed { at })?;
    Ok(ch.encode_utf8(&mut dst[at..]).len())
}
pub fn std_bytes_find(data: &[u8], from: usize, to: usize, needle: &[u8]) -> usize {
    if needle.is_empty() {
        return from;
    }
    data[from..to]
        .windows(needle.len())
        .position(|w| w == needle)
        .map_or(to, |x| x + from)
}
pub fn std_bytes_find_byte(data: impl AsRef<[u8]>, from: usize, to: usize, c: u8) -> usize {
    let data = data.as_ref();
    memchr::memchr(c, &data[from..to]).map_or(to, |x| x + from)
}
pub fn std_bytes_find_byte2(data: &[u8], from: usize, to: usize, a: u8, b: u8) -> usize {
    memchr::memchr2(a, b, &data[from..to]).map_or(to, |x| x + from)
}
pub fn std_bytes_find_byte3(data: &[u8], from: usize, to: usize, a: u8, b: u8, c: u8) -> usize {
    memchr::memchr3(a, b, c, &data[from..to]).map_or(to, |x| x + from)
}
pub fn std_bytes_find_non_ascii(data: &[u8], from: usize, to: usize) -> usize {
    data[from..to]
        .iter()
        .position(|b| !b.is_ascii())
        .map_or(to, |x| x + from)
}
pub fn std_bytes_mask64(data: &[u8], at: usize, b: u8) -> usize {
    #[cfg(all(feature = "unsafe", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        // SAFETY: checked CPU support and a bounds-checked 64-byte input.
        return unsafe { avx2::equal64(data[at..at + 64].try_into().unwrap(), b) };
    }
    data[at..at + 64]
        .iter()
        .enumerate()
        .fold(0, |v, (i, c)| v | (((*c == b) as usize) << i))
}
pub fn std_bytes_mask64_2(data: &[u8], at: usize, b: u8, c: u8) -> usize {
    std_bytes_mask64(data, at, b) | std_bytes_mask64(data, at, c)
}
pub fn std_bytes_mask64_3(data: &[u8], at: usize, b: u8, c: u8, d: u8) -> usize {
    std_bytes_mask64_2(data, at, b, c) | std_bytes_mask64(data, at, d)
}
const BYTE_RANK: [u8; 256] = [
    55, 52, 51, 50, 49, 48, 47, 46, 45, 103, 242, 66, 67, 229, 44, 43, 42, 41, 40, 39, 38, 37, 36,
    35, 34, 33, 56, 32, 31, 30, 29, 28, 255, 148, 164, 149, 136, 160, 155, 173, 221, 222, 134, 122,
    232, 202, 215, 224, 208, 220, 204, 187, 183, 179, 177, 168, 178, 200, 226, 195, 154, 184, 174,
    126, 120, 191, 157, 194, 170, 189, 162, 161, 150, 193, 142, 137, 171, 176, 185, 167, 186, 112,
    175, 192, 188, 156, 140, 143, 123, 133, 128, 147, 138, 146, 114, 223, 151, 249, 216, 238, 236,
    253, 227, 218, 230, 247, 135, 180, 241, 233, 246, 244, 231, 139, 245, 243, 251, 235, 201, 196,
    240, 214, 152, 182, 205, 181, 127, 27, 212, 211, 210, 213, 228, 197, 169, 159, 131, 172, 105,
    80, 98, 96, 97, 81, 207, 145, 116, 115, 144, 130, 153, 121, 107, 132, 109, 110, 124, 111, 82,
    108, 118, 141, 113, 129, 119, 125, 165, 117, 92, 106, 83, 72, 99, 93, 65, 79, 166, 237, 163,
    199, 190, 225, 209, 203, 198, 217, 219, 206, 234, 248, 158, 239, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255,
];
pub fn std_bytes_find_pair_offsets(s: &[u8]) -> (usize, usize) {
    let mut first = 0;
    let mut second = s.len();
    for i in 1..s.len() {
        let rank = BYTE_RANK[s[i] as usize];
        if rank < BYTE_RANK[s[first] as usize] {
            second = first;
            first = i
        } else if s[i] != s[first] && (second == s.len() || rank < BYTE_RANK[s[second] as usize]) {
            second = i
        }
    }
    (first, second.min(s.len() - 1))
}
macro_rules! loads {
    ($t:ty,$n:expr,$load:ident,$store:ident) => {
        pub fn $load(s: &[u8], i: usize) -> $t {
            <$t>::from_le_bytes(s[i..i + $n].try_into().unwrap())
        }
        pub fn $store(s: &mut [u8], i: usize, v: $t) {
            s[i..i + $n].copy_from_slice(&v.to_le_bytes())
        }
    };
}
loads!(
    usize,
    8,
    std_bytes_load_u64_le,
    std_bytes_store_u64_le_slice
);
loads!(u32, 4, std_bytes_load_u32_le, std_bytes_store_u32_le_slice);
loads!(u16, 2, std_bytes_load_u16_le, std_bytes_store_u16_le_slice);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct std_bytes_ByteSet([usize; 4]);
pub enum ByteMode {
    Single,
    Empty,
    Other,
}
pub fn std_bytes_ByteSet_from_bitmap(b: &[usize; 4]) -> std_bytes_ByteSet {
    std_bytes_ByteSet(*b)
}
impl std_bytes_ByteSet {
    pub fn bitmap(&self) -> [usize; 4] {
        self.0
    }
    pub fn mode(&self) -> ByteMode {
        if self.0.iter().map(|b| b.count_ones()).sum::<u32>() == 1 {
            ByteMode::Single
        } else if self.0 == [0; 4] {
            ByteMode::Empty
        } else {
            ByteMode::Other
        }
    }
    pub fn contains(&self, c: u8) -> bool {
        self.0[c as usize / 64] & (1 << (c % 64)) != 0
    }
    pub fn find_first(&self, s: &[u8], i: usize) -> Option<usize> {
        (i..s.len()).find(|&j| self.contains(s[j]))
    }
    pub fn find_first_not(&self, s: &[u8], i: usize) -> Option<usize> {
        (i..s.len()).find(|&j| !self.contains(s[j]))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lane<const N: usize>(pub [u8; N]);
impl<const N: usize> Lane<N> {
    #[inline(always)]
    fn map(self, f: impl Fn(u8) -> u8) -> Self {
        Self(self.0.map(f))
    }
    #[inline(always)]
    fn zip(self, x: Self, f: impl Fn(u8, u8) -> u8) -> Self {
        Self(std::array::from_fn(|i| f(self.0[i], x.0[i])))
    }
    #[inline(always)]
    pub fn load(d: &[u8], at: usize) -> Self {
        Self(d[at..at + N].try_into().unwrap())
    }
    #[inline(always)]
    pub fn splat(b: u8) -> Self {
        Self([b; N])
    }
    #[inline(always)]
    pub fn bitmask(self) -> u32 {
        #[cfg(all(feature = "unsafe", target_arch = "x86_64"))]
        if N == 32 && std::is_x86_feature_detected!("avx2") {
            // SAFETY: CPU detection above and checked array conversion below.
            return unsafe { avx2::mask32(self.0.as_slice().try_into().unwrap()) };
        }
        self.0
            .iter()
            .enumerate()
            .fold(0, |v, (i, x)| v | (((*x >> 7) as u32) << i))
    }
    #[inline(always)]
    pub fn any(self) -> bool {
        self.bitmask() != 0
    }
    #[inline(always)]
    pub fn swizzle(self, x: Self) -> Self {
        #[cfg(all(feature = "unsafe", target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("avx2") {
            let mut out = [0; N];
            if N == 32 {
                // SAFETY: CPU detection above and checked array conversions.
                let v = unsafe {
                    avx2::shuffle32(
                        self.0.as_slice().try_into().unwrap(),
                        x.0.as_slice().try_into().unwrap(),
                    )
                };
                out.copy_from_slice(&v);
                return Self(out);
            }
            if N == 16 {
                // SAFETY: CPU detection above and checked array conversions.
                let v = unsafe {
                    avx2::shuffle16(
                        self.0.as_slice().try_into().unwrap(),
                        x.0.as_slice().try_into().unwrap(),
                    )
                };
                out.copy_from_slice(&v);
                return Self(out);
            }
        }
        Self(std::array::from_fn(|i| {
            if x.0[i] & 128 != 0 {
                0
            } else {
                self.0[(i & !15) + (x.0[i] & 15) as usize]
            }
        }))
    }
    #[inline(always)]
    pub fn lower(self) -> Self {
        self.map(|b| b.to_ascii_lowercase())
    }
    #[inline(always)]
    pub fn nev(self, x: Self) -> Self {
        !self.eqv(x)
    }
    #[inline(always)]
    pub fn lev(self, x: Self) -> Self {
        self.min(x).eqv(self)
    }
    #[inline(always)]
    pub fn gev(self, x: Self) -> Self {
        x.lev(self)
    }
}
impl<const N: usize> Not for Lane<N> {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self {
        self ^ Self::splat(255)
    }
}
/// One bytewise operation on whole lanes. Builds that enable AVX2 at compile
/// time and allow unsafe use a single instruction. Autovectorizing the array
/// form can interleave neighboring lanes byte by byte.
macro_rules! lane_op {
    ($a:expr, $b:expr, $wide:ident, $narrow:ident, $scalar:expr) => {{
        #[cfg(all(feature = "unsafe", target_arch = "x86_64", target_feature = "avx2"))]
        {
            use std::arch::x86_64::*;
            let mut out = [0; N];
            if N == 32 {
                // SAFETY: AVX2 is enabled for the whole build. Both inputs and
                // the output are 32-byte arrays, and access may be unaligned.
                unsafe {
                    let v = $wide(
                        _mm256_loadu_si256($a.0.as_ptr().cast()),
                        _mm256_loadu_si256($b.0.as_ptr().cast()),
                    );
                    _mm256_storeu_si256(out.as_mut_ptr().cast(), v);
                }
                return Self(out);
            }
            if N == 16 {
                // SAFETY: as above, with 16-byte arrays.
                unsafe {
                    let v = $narrow(
                        _mm_loadu_si128($a.0.as_ptr().cast()),
                        _mm_loadu_si128($b.0.as_ptr().cast()),
                    );
                    _mm_storeu_si128(out.as_mut_ptr().cast(), v);
                }
                return Self(out);
            }
        }
        $a.zip($b, $scalar)
    }};
}
impl<const N: usize> Lane<N> {
    #[inline(always)]
    pub fn min(self, x: Self) -> Self {
        lane_op!(self, x, _mm256_min_epu8, _mm_min_epu8, |a, b| a.min(b))
    }
    #[inline(always)]
    pub fn eqv(self, x: Self) -> Self {
        lane_op!(self, x, _mm256_cmpeq_epi8, _mm_cmpeq_epi8, |a, b| {
            if a == b { 255 } else { 0 }
        })
    }
    #[inline(always)]
    pub fn sat_sub(self, x: Self) -> Self {
        lane_op!(self, x, _mm256_subs_epu8, _mm_subs_epu8, |a, b| a
            .saturating_sub(b))
    }
}
macro_rules! lane_operator {
    ($tr:ident, $f:ident, $op:tt, $wide:ident, $narrow:ident) => {
        impl<const N: usize> $tr for Lane<N> {
            type Output = Self;
            #[inline(always)]
            fn $f(self, x: Self) -> Self {
                lane_op!(self, x, $wide, $narrow, |a, b| a $op b)
            }
        }
    };
}
lane_operator!(BitOr, bitor, |, _mm256_or_si256, _mm_or_si128);
lane_operator!(BitAnd, bitand, &, _mm256_and_si256, _mm_and_si128);
lane_operator!(BitXor, bitxor, ^, _mm256_xor_si256, _mm_xor_si128);
lane_operator!(Sub, sub, -, _mm256_sub_epi8, _mm_sub_epi8);
lane_operator!(Add, add, +, _mm256_add_epi8, _mm_add_epi8);
impl<const N: usize> Shr for Lane<N> {
    type Output = Self;
    #[inline(always)]
    fn shr(self, x: Self) -> Self {
        self.zip(x, |a, b| a >> b)
    }
}
impl<const N: usize> Shl for Lane<N> {
    type Output = Self;
    #[inline(always)]
    fn shl(self, x: Self) -> Self {
        self.zip(x, |a, b| a << b)
    }
}
pub struct std_rand_Rng(usize);
pub fn std_rand_seeded(seed: usize) -> std_rand_Rng {
    std_rand_Rng(seed)
}
impl std_rand_Rng {
    pub fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        loop {
            let x = self.next();
            if x >= n.wrapping_neg() % n {
                return x % n;
            }
        }
    }
}
#[cfg(test)]
#[global_allocator]
static HEAP: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;
#[cfg(test)]
pub fn std_perf_heap_allocs() -> usize {
    HEAP.stats().allocations
}
#[cfg(test)]
pub fn std_perf_heap_bytes() -> usize {
    HEAP.stats().bytes_allocated
}
pub fn std_perf_now_ns() -> usize {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_nanos() as usize
}
pub struct std_Tape(std_rand_Rng, Vec<(String, String)>);
impl std_Tape {
    pub fn bool(&mut self) -> bool {
        self.pick(2) == 1
    }
    pub fn uint_span(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.0.below(hi - lo + 1)
    }
    pub fn pick(&mut self, n: usize) -> usize {
        self.0.below(n)
    }
    pub fn show(&mut self, k: String, x: impl ToString) {
        self.1.push((k, x.to_string()))
    }
}
pub fn verify_property(
    name: String,
    seed: usize,
    trials: usize,
    _shrink: usize,
    mut f: impl FnMut(std_Tape) -> bool,
) {
    for n in 0..trials {
        assert!(
            f(std_Tape(std_rand_seeded(seed + n), vec![])),
            "{name} trial {n}"
        )
    }
}
pub trait ByteCopy {
    fn copy_from_str(&mut self, at: usize, s: String, lo: usize, hi: usize);
}
impl ByteCopy for Vec<u8> {
    fn copy_from_str(&mut self, at: usize, s: String, lo: usize, hi: usize) {
        self[at..at + hi - lo].copy_from_slice(&s.as_bytes()[lo..hi]);
    }
}
impl std::fmt::Display for Dialect {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl<const N: usize> BitOr<u8> for Lane<N> {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, b: u8) -> Self {
        self | Self::splat(b)
    }
}
impl<const N: usize> Sub<u8> for Lane<N> {
    type Output = Self;
    #[inline(always)]
    fn sub(self, b: u8) -> Self {
        self - Self::splat(b)
    }
}
// Packed mask primitives from Blood's standard runtime. The caller checks
// AVX2 availability and the slice length before entering either routine.
#[cfg(all(feature = "unsafe", target_arch = "x86_64"))]
mod avx2 {
    use std::arch::x86_64::*;
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn shuffle32(table: &[u8; 32], index: &[u8; 32]) -> [u8; 32] {
        let mut out = [0; 32];
        // SAFETY: both loads and the store cover exactly one 32-byte array.
        // Unaligned access is allowed and the caller has checked the CPU.
        unsafe {
            let v = _mm256_shuffle_epi8(
                _mm256_loadu_si256(table.as_ptr().cast()),
                _mm256_loadu_si256(index.as_ptr().cast()),
            );
            _mm256_storeu_si256(out.as_mut_ptr().cast(), v);
        }
        out
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn shuffle16(table: &[u8; 16], index: &[u8; 16]) -> [u8; 16] {
        let mut out = [0; 16];
        // SAFETY: as in shuffle32, with 16-byte arrays.
        unsafe {
            let v = _mm_shuffle_epi8(
                _mm_loadu_si128(table.as_ptr().cast()),
                _mm_loadu_si128(index.as_ptr().cast()),
            );
            _mm_storeu_si128(out.as_mut_ptr().cast(), v);
        }
        out
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mask32(d: &[u8; 32]) -> u32 {
        // SAFETY: the argument contains exactly 32 readable bytes. loadu
        // accepts unaligned input and the caller has checked the CPU.
        unsafe { _mm256_movemask_epi8(_mm256_loadu_si256(d.as_ptr().cast())) as u32 }
    }
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn equal64(d: &[u8; 64], c: u8) -> usize {
        let needle = _mm256_set1_epi8(c as i8);
        // SAFETY: both unaligned 32-byte loads are inside the 64-byte array.
        unsafe {
            let a = _mm256_loadu_si256(d.as_ptr().cast());
            let b = _mm256_loadu_si256(d.as_ptr().add(32).cast());
            let lo = _mm256_movemask_epi8(_mm256_cmpeq_epi8(a, needle)) as u32;
            let hi = _mm256_movemask_epi8(_mm256_cmpeq_epi8(b, needle)) as u32;
            (lo as usize) | ((hi as usize) << 32)
        }
    }
}
