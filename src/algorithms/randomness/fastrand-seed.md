## Generate non-cryptographically secure seeded numbers

[![fastrand-badge]][fastrand] [![cat-algorithms-badge]][cat-algorithms]

Generates seeded random numbers in a range, which can be undefined at either or both ends to use the extremes of the type.
Because it favors speed over security, [`fastrand`] is very useful on tests, in which the reproducibility of seeds is paramount.

```rust
{{#include ../../../crates/algorithms/randomness/src/bin/fastrand_seed.rs}}
```

[`fastrand`]: https://docs.rs/fastrand/
