fn main() {
    fastrand::seed(42);
    let random_number = fastrand::u32(..);
    println!("Random number: {random_number}");

    let mut rng = fastrand::Rng::with_seed(42);
    let random_vector = std::iter::repeat_with(|| rng.i32(-5..5))
        .take(1000)
        .collect::<Vec<_>>();
    assert!(random_vector.iter().all(|value| (-5..5).contains(value)));
    println!("First 10 random numbers: {:?}", &random_vector[0..10]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_runs() {
        main();
    }
}
