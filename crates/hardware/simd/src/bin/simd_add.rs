/// Portable fallback that works on every CPU.
fn add_scalar(a: &[i64], b: &[i64], out: &mut [i64]) {
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = x.wrapping_add(*y);
    }
}

/// Adds four `i64` lanes at a time with 256-bit AVX2 registers.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn add_avx2(a: &[i64], b: &[i64], out: &mut [i64]) {
    use std::arch::x86_64::{__m256i, _mm256_add_epi64, _mm256_loadu_si256, _mm256_storeu_si256};

    let (a_lanes, a_rest) = a.as_chunks::<4>();
    let (b_lanes, b_rest) = b.as_chunks::<4>();
    let (out_lanes, out_rest) = out.as_chunks_mut::<4>();
    for ((o, x), y) in out_lanes.iter_mut().zip(a_lanes).zip(b_lanes) {
        // SAFETY: each `[i64; 4]` is exactly 256 bits, and the `loadu`/`storeu`
        // intrinsics accept unaligned pointers.
        unsafe {
            let x = _mm256_loadu_si256(x.as_ptr().cast::<__m256i>());
            let y = _mm256_loadu_si256(y.as_ptr().cast::<__m256i>());
            _mm256_storeu_si256(o.as_mut_ptr().cast::<__m256i>(), _mm256_add_epi64(x, y));
        }
    }
    add_scalar(a_rest, b_rest, out_rest);
}

/// Adds two `i64` lanes at a time with 128-bit NEON registers.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn add_neon(a: &[i64], b: &[i64], out: &mut [i64]) {
    use std::arch::aarch64::{vaddq_s64, vld1q_s64, vst1q_s64};

    let (a_lanes, a_rest) = a.as_chunks::<2>();
    let (b_lanes, b_rest) = b.as_chunks::<2>();
    let (out_lanes, out_rest) = out.as_chunks_mut::<2>();
    for ((o, x), y) in out_lanes.iter_mut().zip(a_lanes).zip(b_lanes) {
        // SAFETY: each `[i64; 2]` is exactly 128 bits.
        unsafe {
            let sum = vaddq_s64(vld1q_s64(x.as_ptr()), vld1q_s64(y.as_ptr()));
            vst1q_s64(o.as_mut_ptr(), sum);
        }
    }
    add_scalar(a_rest, b_rest, out_rest);
}

/// Adds `a` and `b` element-wise using the best instructions available.
fn add(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().min(b.len());
    let (a, b) = (&a[..len], &b[..len]);
    let mut out = vec![0; len];

    // NEON is part of the aarch64 baseline, so it is selected at compile time.
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    add_neon(a, b, &mut out);

    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        // AVX2 is optional on x86_64, so check the CPU at run time.
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            // SAFETY: the CPU supports AVX2, which `add_avx2` requires.
            unsafe { add_avx2(a, b, &mut out) };
            return out;
        }
        add_scalar(a, b, &mut out);
    }

    out
}

fn main() {
    let a: Vec<i64> = (1..=10).collect();
    let b: Vec<i64> = (1..=10).map(|x| x * 100).collect();
    println!("{:?}", add(&a, &b));
}

#[cfg(test)]
mod tests {
    use super::{add, add_scalar};

    #[test]
    fn simd_matches_scalar() {
        let a: Vec<i64> = (0..11).map(|x| x * 3 - 7).collect();
        let b: Vec<i64> = (0..11).map(|x| i64::MAX - x).collect();
        let mut expected = vec![0; a.len()];
        add_scalar(&a, &b, &mut expected);
        assert_eq!(add(&a, &b), expected);
    }

    #[test]
    fn uneven_lengths_truncate() {
        assert_eq!(add(&[1, 2, 3], &[10, 20]), vec![11, 22]);
    }
}
