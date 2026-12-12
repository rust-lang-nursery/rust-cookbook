fn main() {
    fastrand::seed(42);
    let random_number = fastrand::u32(..);
    println!("Random number: {random_number}");

    let mut rng = fastrand::Rng::with_seed(42);
    let random_vector = Vec::from_fn(1000, |_| rng.i32(-5..5));
    assert!(random_vector.iter().all(|&value| -5 <= value && value < 5));
}
