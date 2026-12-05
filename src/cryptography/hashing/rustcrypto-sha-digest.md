## Calculate the SHA-256 digest of a file

[![sha2-badge]][sha2] [![data-encoding-badge]][data-encoding] [![cat-cryptography-badge]][cat-cryptography]

The hash function is a type parameter; see [The RustCrypto crates].
`digest_reader` works with any hash that
implements [`Digest`], so moving from [`Sha256`] to [`Sha512`] only changes
the type argument. Data is fed to the hasher with [`Digest::update`] and the
result is returned by [`Digest::finalize`].

```rust
{{#include ../../../crates/cryptography/rustcrypto/src/bin/sha256_file.rs::38 }}
```

[`Digest`]: https://docs.rs/digest/*/digest/trait.Digest.html
[`Digest::finalize`]: https://docs.rs/digest/*/digest/trait.Digest.html#tymethod.finalize
[`Digest::update`]: https://docs.rs/digest/*/digest/trait.Digest.html#tymethod.update
[`Sha256`]: https://docs.rs/sha2/*/sha2/struct.Sha256.html
[`Sha512`]: https://docs.rs/sha2/*/sha2/struct.Sha512.html
