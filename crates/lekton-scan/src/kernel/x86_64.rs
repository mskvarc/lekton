//! The back ends of `x86_64` and the choice between them.

#[cfg(any(test, lekton_fuzzing))]
use crate::kernel::Find;
use crate::{byte_set::ByteSet, kernel::words};

mod avx2;
mod sse2;

/// The index of the first byte of `bytes` in `S`, by the widest back end of the CPU from 16 bytes on.
#[inline]
pub(super) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 16 {
        return words::find::<S>(bytes);
    }
    if has_avx2() {
        #[expect(unsafe_code, reason = "the CPU has AVX2, which the condition checked")]
        // SAFETY: `has_avx2` is true only where the target enables AVX2 or the CPU was found to have it.
        unsafe {
            avx2::find::<S>(bytes)
        }
    } else {
        sse2_find::<S>(bytes)
    }
}

/// [`sse2::find`], which every build with this module can call.
#[inline]
fn sse2_find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    #[expect(unsafe_code, reason = "the module is compiled only where the target enables SSE2")]
    // SAFETY: the `cfg` of this module requires SSE2, the only feature that the function enables.
    unsafe {
        sse2::find::<S>(bytes)
    }
}

/// Whether the CPU has AVX2.
#[cfg(feature = "std")]
#[inline]
fn has_avx2() -> bool {
    std::is_x86_feature_detected!("avx2")
}

/// Whether the target enables AVX2, since nothing can be detected without `std`.
#[cfg(not(feature = "std"))]
#[inline]
const fn has_avx2() -> bool {
    cfg!(target_feature = "avx2")
}

/// The back ends that the CPU has, by name.
#[cfg(any(test, lekton_fuzzing))]
pub(super) fn back_ends<S: ByteSet>() -> impl Iterator<Item = (&'static str, Find)> {
    let sse2: (&str, Find) = ("sse2", sse2_find::<S>);
    let avx2: (&str, Find) = ("avx2", |bytes| {
        assert!(has_avx2(), "listed only where the CPU has AVX2");
        #[expect(unsafe_code, reason = "the CPU has AVX2, which the assertion checked")]
        // SAFETY: the assertion above passed.
        unsafe {
            avx2::find::<S>(bytes)
        }
    });
    words::back_ends::<S>().into_iter().chain([sse2]).chain(has_avx2().then_some(avx2))
}
