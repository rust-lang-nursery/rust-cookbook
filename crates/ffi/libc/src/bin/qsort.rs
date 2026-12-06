use libc::{c_int, c_void};

/// The comparison `qsort` calls back into. C passes each element as an untyped pointer, and
/// `qsort` expects a negative, zero or positive result, which is what `Ordering` holds.
unsafe extern "C" fn compare<T: Ord>(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: `c_sort` only gives `qsort` a slice of `T`, so every pointer it passes here
    // points at a valid, aligned `T`.
    let (a, b) = unsafe { (&*a.cast::<T>(), &*b.cast::<T>()) };
    a.cmp(b) as c_int
}

/// Sorts a slice with the C library's `qsort`.
fn c_sort<T: Ord>(values: &mut [T]) {
    // Nothing to sort, and an empty slice's pointer is not one C should be handed.
    if values.len() < 2 {
        return;
    }
    // SAFETY: the pointer, length and element size describe `values` exactly, and
    // `compare::<T>` reads the elements as the same `T`. `qsort` moves elements by copying
    // their bytes, which is how Rust moves values too, so any `T` stays valid.
    unsafe {
        libc::qsort(
            values.as_mut_ptr().cast(),
            values.len(),
            size_of::<T>(),
            Some(compare::<T>),
        );
    }
}

fn main() {
    let mut numbers = [42, -7, 19, 0, 3];
    c_sort(&mut numbers);
    println!("{numbers:?}");

    let mut words = ["pear", "apple", "fig"].map(String::from);
    c_sort(&mut words);
    println!("{words:?}");
}

#[cfg(test)]
mod tests {
    use super::c_sort;

    #[test]
    fn matches_the_standard_sort() {
        let mut values: Vec<i64> = (0..100).map(|i| (i * 7919) % 101 - 50).collect();
        let mut expected = values.clone();
        expected.sort();
        c_sort(&mut values);
        assert_eq!(values, expected);
    }

    #[test]
    fn sorts_values_that_own_memory() {
        let mut words = vec!["b".to_string(), "c".to_string(), "a".to_string()];
        c_sort(&mut words);
        assert_eq!(words, ["a", "b", "c"]);
    }

    #[test]
    fn handles_an_empty_slice() {
        let mut empty: [u8; 0] = [];
        c_sort(&mut empty);
    }
}
