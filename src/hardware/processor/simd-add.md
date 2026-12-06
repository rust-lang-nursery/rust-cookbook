## Add vectors with SIMD and a scalar fallback

[![std-badge]][std] [![cat-hardware-support-badge]][cat-hardware-support]

Adds two slices element-wise with the intrinsics in [`std::arch`]. On `x86_64`,
`add_avx2` is compiled with [`#[target_feature(enable = "avx2")]`][target_feature]
and only called once [`is_x86_feature_detected!`] confirms the CPU supports it,
which is what makes the `unsafe` call sound. On `aarch64`, NEON is always
present, so `add_neon` is selected at compile time. Any other CPU falls back to
`add_scalar`.

[`slice::as_chunks`] splits the input into blocks that fill one register, which
[`_mm256_add_epi64`] or [`vaddq_s64`] add in a single instruction, and the
leftover elements go through the scalar loop.

[RFC 2325] stabilized `std::arch` on the premise that running an instruction the
CPU does not support is undefined behavior. For that reason a
`#[target_feature]` function is `unsafe` to call from code that does not enable
the same feature, and the intrinsics that read or write through raw pointers
are `unsafe` everywhere. The recipe keeps that `unsafe` code behind a safe
interface: `add` is the only function callers need, and it does the feature
check itself before reaching for SIMD, so the soundness argument lives in one
place and the rest of the program never writes `unsafe`.

```rust
{{#include ../../../crates/hardware/simd/src/bin/simd_add.rs::76 }}
```

[`_mm256_add_epi64`]: https://doc.rust-lang.org/core/arch/x86_64/fn._mm256_add_epi64.html
[`is_x86_feature_detected!`]: https://doc.rust-lang.org/std/arch/macro.is_x86_feature_detected.html
[`slice::as_chunks`]: https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks
[`std::arch`]: https://doc.rust-lang.org/std/arch/index.html
[`vaddq_s64`]: https://doc.rust-lang.org/core/arch/aarch64/fn.vaddq_s64.html
[RFC 2325]: https://rust-lang.github.io/rfcs/2325-stable-simd.html
[target_feature]: https://doc.rust-lang.org/reference/attributes/codegen.html#the-target_feature-attribute
