## The RustCrypto crates

<!-- not-a-recipe -->

These recipes use [RustCrypto], a family of separate crates ([`sha2`],
[`hmac`], [`pbkdf2`], [`argon2`]) written in Rust. They share the traits of the
[`digest`] crate, so the hash function is a type parameter and you can write
code that works with any algorithm. They are pre-1.0, so their APIs may still
change. For patterns that use the shared traits, see
[Extensible RustCrypto](extensible.html).

Earlier editions of this page used [`ring`]. `ring` has no post-quantum
algorithms, and the Rust Foundation recommends that its users [migrate to a
library with post-quantum support][rust-pqc].

[`argon2`]: https://docs.rs/argon2/
[`digest`]: https://docs.rs/digest/
[`hmac`]: https://docs.rs/hmac/
[`pbkdf2`]: https://docs.rs/pbkdf2/
[`ring`]: https://docs.rs/ring/
[rust-pqc]: https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/
[RustCrypto]: https://github.com/RustCrypto
[`sha2`]: https://docs.rs/sha2/
