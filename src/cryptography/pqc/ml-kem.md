## Agree on a shared secret with ML-KEM

[![aws-lc-rs-badge]][aws-lc-rs] [![cat-cryptography-badge]][cat-cryptography]

ML-KEM ([FIPS 203]) is a key-encapsulation mechanism: one side publishes a
public key, the other uses it to produce a random shared secret plus a
ciphertext, and only the holder of the private key can recover the secret from
that ciphertext. Use it where you would otherwise use Diffie-Hellman key
exchange, so that traffic recorded today cannot be decrypted by a future
quantum computer.

[`DecapsulationKey::generate`] creates Alice's private key and
[`DecapsulationKey::encapsulation_key`] the public key she sends to Bob. Bob
rebuilds it with [`EncapsulationKey::new`] and calls
[`EncapsulationKey::encapsulate`], which returns the ciphertext to send back and
his copy of the secret. Alice passes the ciphertext to
[`DecapsulationKey::decapsulate`] to get the same 32 bytes. Feed the secret into
a key derivation function before using it as an encryption key.

```rust
{{#include ../../../crates/cryptography/pqc/src/bin/ml_kem.rs::26 }}
```

[`DecapsulationKey::decapsulate`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/kem/struct.DecapsulationKey.html#method.decapsulate
[`DecapsulationKey::encapsulation_key`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/kem/struct.DecapsulationKey.html#method.encapsulation_key
[`DecapsulationKey::generate`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/kem/struct.DecapsulationKey.html#method.generate
[`EncapsulationKey::encapsulate`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/kem/struct.EncapsulationKey.html#method.encapsulate
[`EncapsulationKey::new`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/kem/struct.EncapsulationKey.html#method.new
[FIPS 203]: https://csrc.nist.gov/pubs/fips/203/final
