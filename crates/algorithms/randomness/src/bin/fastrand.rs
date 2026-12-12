fn main() {
    let random_number = fastrand::u32(..);
    println!("Random number: {random_number}");

    let mut rng = fastrand::Rng::new();
    let random_vector = Vec::from_fn(1000, |_| rng.i32(-5..5));
    assert!(random_vector.iter().all(|&value| -5 <= value && value < 5));
}
