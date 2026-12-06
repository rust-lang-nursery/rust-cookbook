## Detect SIMD support at compile time and run time

[![std-badge]][std] [![cat-hardware-support-badge]][cat-hardware-support]

Checks which [SIMD] instruction sets are available, first at compile time with
[`cfg!`] and then at run time with [`is_x86_feature_detected!`] or
[`is_aarch64_feature_detected!`]. The compile-time check reports what the binary
was built to assume, while the runtime check asks the CPU it is running on, so a
generic `x86_64` build typically prints `false` for the former and `true` for
the latter on a modern machine.

```rust
{{#include ../../../crates/hardware/simd/src/bin/feature_detect.rs }}
```

[SIMD]: https://en.wikipedia.org/wiki/Single_instruction,_multiple_data
[`cfg!`]: https://doc.rust-lang.org/std/macro.cfg.html
[`is_aarch64_feature_detected!`]: https://doc.rust-lang.org/std/arch/macro.is_aarch64_feature_detected.html
[`is_x86_feature_detected!`]: https://doc.rust-lang.org/std/arch/macro.is_x86_feature_detected.html
