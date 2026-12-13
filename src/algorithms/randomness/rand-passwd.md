## Create random passwords from a set of alphanumeric characters

[![rand-badge]][rand] [![cat-os-badge]][cat-os] [![cat-algorithms-badge]][cat-algorithms]

Randomly generates a string of given length ASCII characters in the range `A-Z, a-z, 0-9`, with
[`Alphanumeric`] sample.

```rust
{{#include ../../../crates/algorithms/randomness/src/bin/passwd.rs::15 }}
```

[`Alphanumeric`]: https://docs.rs/rand/*/rand/distr/struct.Alphanumeric.html
