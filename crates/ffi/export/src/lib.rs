use std::ffi::{CStr, c_char, c_int};

/// Counts the whitespace-separated words in `text`. Ordinary Rust, with no FFI in sight.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The C entry point for [`word_count`]: `int count_words(const char *text);`.
///
/// Returns -1 if `text` is null or is not valid UTF-8.
///
/// # Safety
///
/// `text` must be null or point to a NUL-terminated string that stays valid and unchanged
/// for the whole call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_words(text: *const c_char) -> c_int {
    if text.is_null() {
        return -1;
    }
    // SAFETY: the caller promises a valid NUL-terminated string, as documented above.
    let text = unsafe { CStr::from_ptr(text) };
    match text.to_str() {
        Ok(text) => c_int::try_from(word_count(text)).unwrap_or(c_int::MAX),
        Err(_) => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::count_words;
    use std::ptr;

    #[test]
    fn counts_words_in_a_c_string() {
        // SAFETY: a C string literal is NUL-terminated and lives for the whole program.
        assert_eq!(unsafe { count_words(c"  one two\tthree ".as_ptr()) }, 3);
    }

    #[test]
    fn rejects_null_and_invalid_utf8() {
        // SAFETY: null is allowed, and the literal is NUL-terminated.
        assert_eq!(unsafe { count_words(ptr::null()) }, -1);
        assert_eq!(unsafe { count_words(c"\xff".as_ptr()) }, -1);
    }
}
