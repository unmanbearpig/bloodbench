// Two columns, one to three possible pairs. A hit is only a candidate.
#[derive(Clone, Copy)]
pub(crate) struct Pair {
    i: usize,
    j: usize,
    lanes: [(u8, u8); 3],
    n: usize,
}
impl Pair {
    pub fn new(i: usize, j: usize, pairs: &[(u8, u8)]) -> Self {
        assert!(i < j && (1..=3).contains(&pairs.len()));
        let mut lanes = [pairs[0]; 3];
        lanes[..pairs.len()].copy_from_slice(pairs);
        Self {
            i,
            j,
            lanes,
            n: pairs.len(),
        }
    }
    #[inline]
    pub fn find(&self, s: &[u8]) -> Option<usize> {
        let n = s.len().checked_sub(self.j)?;
        let a = &s[self.i..self.i + n];
        let b = &s[self.j..];
        #[cfg(all(feature = "unsafe", target_arch = "x86_64"))]
        if n >= 32 && std::is_x86_feature_detected!("avx2") {
            // SAFETY: CPU supports AVX2 and both slices contain n readable bytes.
            return unsafe { self.avx2(a, b) };
        }
        self.portable(a, b)
    }
    #[inline]
    fn portable(&self, a: &[u8], b: &[u8]) -> Option<usize> {
        let [(x, y), (x1, y1), (x2, y2)] = self.lanes;
        let mut at = 0;
        while at < a.len() {
            let rest = &a[at..];
            let skip = if self.n == 1 || (x == x1 && x == x2) {
                memchr::memchr(x, rest)
            } else if self.n == 2 {
                memchr::memchr2(x, x1, rest)
            } else {
                memchr::memchr3(x, x1, x2, rest)
            }?;
            at += skip;
            let p = (a[at], b[at]);
            if p == (x, y) || p == (x1, y1) || p == (x2, y2) {
                return Some(at);
            }
            at += 1;
        }
        None
    }
    #[cfg(all(feature = "unsafe", target_arch = "x86_64"))]
    #[target_feature(enable = "avx2")]
    unsafe fn avx2(&self, a: &[u8], b: &[u8]) -> Option<usize> {
        use std::arch::x86_64::*;
        let lanes = self
            .lanes
            .map(|(x, y)| (_mm256_set1_epi8(x as i8), _mm256_set1_epi8(y as i8)));
        let mut at = 0;
        debug_assert_eq!(a.len(), b.len());
        while a.len() - at >= 32 {
            // SAFETY: at..at+32 is in bounds for both slices. loadu requires no alignment.
            let (x, y) = unsafe {
                (
                    _mm256_loadu_si256(a.as_ptr().add(at).cast()),
                    _mm256_loadu_si256(b.as_ptr().add(at).cast()),
                )
            };
            let mut bits = _mm256_setzero_si256();
            for &(l, r) in &lanes[..self.n] {
                let both = _mm256_and_si256(_mm256_cmpeq_epi8(x, l), _mm256_cmpeq_epi8(y, r));
                bits = _mm256_or_si256(bits, both);
            }
            let mask = _mm256_movemask_epi8(bits) as u32;
            if mask != 0 {
                return Some(at + mask.trailing_zeros() as usize);
            }
            at += 32;
        }
        self.portable(&a[at..], &b[at..]).map(|p| p + at)
    }
}
