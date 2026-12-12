## Generate non-cryptographically secure random numbers

[![fastrand-badge]][fastrand] [![cat-algorithms-badge]][cat-algorithms]

Generates random numbers in a range, which can be undefined at either or both ends to use the extremes of the type.
Free functions use the [thread-local] generator.
If generating many numbers, creating a local [`Rng`] instance speeds up the generation.

Compared to [`rand`], [`fastrand`] trades cryptographical security for speed.

```rust
{{#include ../../../crates/algorithms/randomness/src/bin/fastrand.rs}}
```

[`Rng`]: https://docs.rs/fastrand/latest/fastrand/struct.Rng.html
[thread-local]: https://en.wikipedia.org/wiki/Thread-local_storage
[`rand`]: https://docs.rs/rand/
[`fastrand`]: https://docs.rs/fastrand/
