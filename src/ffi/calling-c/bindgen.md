## Generate bindings from a C header

[![bindgen-badge]][bindgen] [![cc-badge]][cc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]

Writes the `extern` declarations for a C library from its header instead of by
hand. The build script compiles the bundled C with [`cc`], then [`bindgen`]
reads `src/geometry.h` and writes the matching Rust into `OUT_DIR`:
a `#[repr(C)]` `Point` struct, an `unsafe extern "C"` block for the two
functions, and compile-time checks that the struct's size and field offsets
match what C uses. [`Builder::allowlist_file`] keeps the output to what this
header declares, rather than everything it includes, and
[`CargoCallbacks`] reruns the script when the header changes. `main.rs` pulls
the result in with [`include!`] and wraps each function so callers never write
`unsafe`. bindgen parses C with libclang, which must be installed to build.

`build.rs`

```rust,noplayground
{{#include ../../../crates/ffi/bindgen/build.rs}}
```

`src/geometry.h`

```c
{{#include ../../../crates/ffi/bindgen/src/geometry.h}}
```

`src/main.rs`

```rust,noplayground
{{#include ../../../crates/ffi/bindgen/src/main.rs::34}}
```

[`Builder::allowlist_file`]: https://docs.rs/bindgen/*/bindgen/struct.Builder.html#method.allowlist_file
[`CargoCallbacks`]: https://docs.rs/bindgen/*/bindgen/struct.CargoCallbacks.html
[`bindgen`]: https://docs.rs/bindgen/*/bindgen/
[`cc`]: https://docs.rs/cc/*/cc/
[`include!`]: https://doc.rust-lang.org/std/macro.include.html
