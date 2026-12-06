## Sign and verify a message with ML-DSA

[![aws-lc-rs-badge]][aws-lc-rs] [![cat-cryptography-badge]][cat-cryptography]

ML-DSA ([FIPS 204]) is a digital signature scheme that a quantum computer cannot
forge. Use it where you would otherwise use Ed25519 or ECDSA. Its keys and
signatures are much larger: ML-DSA-65 has a 1,952-byte public key and a
3,309-byte signature, against 32 and 64 bytes for Ed25519.

[`PqdsaKeyPair::generate`] creates a key pair and [`PqdsaKeyPair::sign`] writes
the signature into a buffer sized by [`PqdsaSigningAlgorithm::signature_len`].
The verifier needs only the public key bytes: [`UnparsedPublicKey::new`] pairs
them with the algorithm and [`UnparsedPublicKey::verify`] returns an error if
the message or signature has been changed.

```rust
{{#include ../../../crates/cryptography/pqc/src/bin/ml_dsa.rs::26 }}
```

[FIPS 204]: https://csrc.nist.gov/pubs/fips/204/final
[`PqdsaKeyPair::generate`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/signature/struct.PqdsaKeyPair.html#method.generate
[`PqdsaKeyPair::sign`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/signature/struct.PqdsaKeyPair.html#method.sign
[`PqdsaSigningAlgorithm::signature_len`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/signature/struct.PqdsaSigningAlgorithm.html#method.signature_len
[`UnparsedPublicKey::new`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/signature/struct.UnparsedPublicKey.html#method.new
[`UnparsedPublicKey::verify`]: https://docs.rs/aws-lc-rs/*/aws_lc_rs/signature/struct.UnparsedPublicKey.html#method.verify
