use std::ffi::c_int;
use std::panic;
use std::slice;

/// `mean_i32` succeeded and wrote the result.
pub const MEAN_OK: c_int = 0;
/// A pointer argument was null.
pub const MEAN_NULL_ARGUMENT: c_int = -1;
/// The Rust code panicked; nothing was written.
pub const MEAN_PANICKED: c_int = -2;

/// The integer mean of `values`. It has a bug: an empty slice divides by zero and panics.
pub fn mean(values: &[i32]) -> i32 {
    let sum: i64 = values.iter().map(|&v| i64::from(v)).sum();
    (sum / values.len() as i64) as i32
}

/// The C entry point for [`mean`]: writes the mean of `len` values to `*out` and returns
/// one of the `MEAN_` codes.
///
/// # Safety
///
/// `values` must be null or valid for reads of `len` `int`s, and `out` must be null or valid
/// for a write of one `int`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mean_i32(values: *const i32, len: usize, out: *mut i32) -> c_int {
    if values.is_null() || out.is_null() {
        return MEAN_NULL_ARGUMENT;
    }
    // SAFETY: not null, and the caller guarantees `len` readable values.
    let values = unsafe { slice::from_raw_parts(values, len) };
    // A panic must not unwind into C. Catch it here and report it as an error code instead.
    match panic::catch_unwind(|| mean(values)) {
        Ok(mean) => {
            // SAFETY: not null, and the caller guarantees it is writable.
            unsafe { out.write(mean) };
            MEAN_OK
        }
        Err(_) => MEAN_PANICKED,
    }
}

#[cfg(test)]
mod tests {
    use super::{MEAN_NULL_ARGUMENT, MEAN_OK, MEAN_PANICKED, mean_i32};
    use std::ptr;

    #[test]
    fn reports_success_null_and_panic() {
        let values = [1, 2, 6];
        let mut out = 0;
        // SAFETY: `values` holds the given number of `i32`s, and `out` is writable.
        unsafe {
            assert_eq!(mean_i32(values.as_ptr(), 3, &mut out), MEAN_OK);
            assert_eq!(out, 3);
            assert_eq!(mean_i32(ptr::null(), 3, &mut out), MEAN_NULL_ARGUMENT);
            assert_eq!(mean_i32(values.as_ptr(), 0, &mut out), MEAN_PANICKED);
        }
        assert_eq!(out, 3, "a failed call must not write");
    }
}
