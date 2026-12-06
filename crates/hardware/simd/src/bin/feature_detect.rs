fn main() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        // `cfg!` answers at compile time: was this binary built with AVX2 enabled?
        println!("built with avx2: {}", cfg!(target_feature = "avx2"));

        // `is_x86_feature_detected!` answers at run time: does this CPU support it?
        println!("sse4.2:  {}", is_x86_feature_detected!("sse4.2"));
        println!("avx2:    {}", is_x86_feature_detected!("avx2"));
        println!("avx512f: {}", is_x86_feature_detected!("avx512f"));
    }

    #[cfg(target_arch = "aarch64")]
    {
        use std::arch::is_aarch64_feature_detected;

        println!("built with neon: {}", cfg!(target_feature = "neon"));

        println!("neon: {}", is_aarch64_feature_detected!("neon"));
        println!("sve:  {}", is_aarch64_feature_detected!("sve"));
        println!("sve2: {}", is_aarch64_feature_detected!("sve2"));
    }

    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
    println!("This example only checks x86, x86_64 and aarch64 features.");
}
