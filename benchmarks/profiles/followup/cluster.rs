#![crate_type = "lib"]
use std::arch::x86_64::*;
#[inline(always)]
unsafe fn pairs<const DIST: usize>(x: *const u8, y: *const u8) -> (i32, i32) {
    let check = |k| {
        let a = _mm256_loadu_si256(x.add(k).cast());
        let b = _mm256_loadu_si256(y.add(k).cast());
        let check2 = |u, v| {
            _mm256_and_si256(
                _mm256_cmpeq_epi8(a, _mm256_set1_epi8(u)),
                _mm256_cmpeq_epi8(b, _mm256_set1_epi8(v)),
            )
        };
        _mm256_movemask_epi8(_mm256_or_si256(check2(61, 56), check2(62, 57)))
    };
    (check(0), check(DIST))
}
#[no_mangle]
pub unsafe fn near(x: *const u8, y: *const u8) -> (i32, i32) {
    pairs::<32>(x, y)
}
#[no_mangle]
pub unsafe fn edge(x: *const u8, y: *const u8) -> (i32, i32) {
    pairs::<512>(x, y)
}
#[no_mangle]
pub unsafe fn far(x: *const u8, y: *const u8) -> (i32, i32) {
    pairs::<520>(x, y)
}
