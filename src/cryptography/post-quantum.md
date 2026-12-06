# Post-Quantum

A large enough quantum computer would break the RSA and elliptic-curve
algorithms behind today's key exchange and signatures. Hash functions, HMAC and
AES are not affected in practice. Attackers can record encrypted traffic now and
decrypt it later, so key exchange is the most urgent to replace. See the Rust
Foundation's [Rust, Post-Quantum Cryptography, and You][rust-pqc] for how this
affects your dependencies.

These recipes use [`aws-lc-rs`], the default cryptography provider for
[`rustls`]. It has a FIPS-validated build behind its `fips` feature and needs a
C compiler and CMake to build. The pure-Rust [`ml-kem`] and [`ml-dsa`] crates
from RustCrypto implement the same standards but have not been independently
audited.

{{#include pqc/ml-kem.md}}

{{#include pqc/ml-dsa.md}}

[`aws-lc-rs`]: https://docs.rs/aws-lc-rs/
[`ml-dsa`]: https://docs.rs/ml-dsa/
[`ml-kem`]: https://docs.rs/ml-kem/
[rust-pqc]: https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/
[`rustls`]: https://docs.rs/rustls/

{{#include ../links.md}}
