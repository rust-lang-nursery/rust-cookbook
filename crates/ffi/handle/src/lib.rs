use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_uint};

/// Counts how often each word appears. C never sees inside it, only a pointer to one.
#[derive(Default)]
pub struct WordCounter {
    counts: HashMap<String, u32>,
}

impl WordCounter {
    pub fn add(&mut self, text: &str) {
        for word in text.split_whitespace() {
            *self.counts.entry(word.to_lowercase()).or_default() += 1;
        }
    }

    pub fn count(&self, word: &str) -> u32 {
        self.counts.get(&word.to_lowercase()).copied().unwrap_or(0)
    }
}

/// Creates a counter that C owns until it passes it to `word_counter_free`.
#[unsafe(no_mangle)]
pub extern "C" fn word_counter_new() -> *mut WordCounter {
    Box::into_raw(Box::default())
}

/// Adds the words in `text`. Returns 0, or -1 if an argument is null or `text` is not UTF-8.
///
/// # Safety
///
/// `counter` must be null or come from `word_counter_new` and not have been freed, with no
/// other call using it at the same time. `text` must be null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn word_counter_add(counter: *mut WordCounter, text: *const c_char) -> c_int {
    // SAFETY: the caller guarantees `counter` is null or a live counter used only here.
    let counter = unsafe { counter.as_mut() };
    // SAFETY: the caller guarantees `text` is null or a NUL-terminated string.
    let text = unsafe { str_arg(text) };
    match (counter, text) {
        (Some(counter), Some(text)) => {
            counter.add(text);
            0
        }
        _ => -1,
    }
}

/// How many times `word` has been added, or 0 if an argument is null or not UTF-8.
///
/// # Safety
///
/// `counter` must be null or come from `word_counter_new` and not have been freed. `word`
/// must be null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn word_counter_get(
    counter: *const WordCounter,
    word: *const c_char,
) -> c_uint {
    // SAFETY: the caller guarantees `counter` is null or a live counter.
    let counter = unsafe { counter.as_ref() };
    // SAFETY: the caller guarantees `word` is null or a NUL-terminated string.
    let word = unsafe { str_arg(word) };
    match (counter, word) {
        (Some(counter), Some(word)) => counter.count(word),
        _ => 0,
    }
}

/// Frees a counter. Passing null does nothing, like C's `free`.
///
/// # Safety
///
/// `counter` must be null or come from `word_counter_new`, and must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn word_counter_free(counter: *mut WordCounter) {
    if !counter.is_null() {
        // SAFETY: the pointer came from `Box::into_raw` in `word_counter_new` and is freed
        // only once, so `Box` can take ownership back and drop it.
        drop(unsafe { Box::from_raw(counter) });
    }
}

/// Reads a C string argument as `&str`, or `None` if it is null or not UTF-8.
///
/// # Safety
///
/// `s` must be null or a NUL-terminated string that outlives `'a`.
unsafe fn str_arg<'a>(s: *const c_char) -> Option<&'a str> {
    if s.is_null() {
        return None;
    }
    // SAFETY: not null, and the caller guarantees the rest.
    unsafe { CStr::from_ptr(s) }.to_str().ok()
}

#[cfg(test)]
mod tests {
    use super::{word_counter_add, word_counter_free, word_counter_get, word_counter_new};
    use std::ptr;

    #[test]
    fn counts_words_through_the_c_api() {
        let counter = word_counter_new();
        // SAFETY: `counter` is live until the `free` at the end, and the literals are
        // NUL-terminated.
        unsafe {
            assert_eq!(word_counter_add(counter, c"a B a".as_ptr()), 0);
            assert_eq!(word_counter_get(counter, c"A".as_ptr()), 2);
            assert_eq!(word_counter_get(counter, c"c".as_ptr()), 0);
            word_counter_free(counter);
        }
    }

    #[test]
    fn treats_null_and_invalid_text_as_errors() {
        let counter = word_counter_new();
        // SAFETY: null is allowed everywhere, and `counter` is live until it is freed.
        unsafe {
            assert_eq!(word_counter_add(ptr::null_mut(), c"a".as_ptr()), -1);
            assert_eq!(word_counter_add(counter, ptr::null()), -1);
            assert_eq!(word_counter_add(counter, c"\xff".as_ptr()), -1);
            assert_eq!(word_counter_get(ptr::null(), c"a".as_ptr()), 0);
            word_counter_free(counter);
            word_counter_free(ptr::null_mut());
        }
    }
}
