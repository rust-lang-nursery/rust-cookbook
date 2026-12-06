## Generate a C header with cbindgen

[![cbindgen-badge]][cbindgen] [![cat-development-tools-badge]][cat-development-tools]

Writes the C header for a Rust library from its source instead of by hand, so
the two cannot drift apart. The build script runs [`cbindgen::Builder`] over the
crate with the settings in `cbindgen.toml`, and every `#[repr(C)]` type and
exported function becomes a C declaration, doc comments included. Because
`Point` and `Quadrant` are passed by value, no pointers cross the boundary and
the exported functions need no `unsafe`. The `rerun-if-changed` lines regenerate
the header only when the Rust API or the settings change. The header is
checked in, so C users can find it at a fixed path and changes to it show up in
review; a C program links it with the static library exactly as in the
previous recipe.

`cbindgen.toml`

```toml
{{#include ../../../crates/ffi/cbindgen/cbindgen.toml}}
```

`build.rs`

```rust,noplayground
{{#include ../../../crates/ffi/cbindgen/build.rs}}
```

`src/lib.rs`

```rust,noplayground
{{#include ../../../crates/ffi/cbindgen/src/lib.rs::41}}
```

The generated `include/geometry.h`:

```c
{{#include ../../../crates/ffi/cbindgen/include/geometry.h}}
```

[`cbindgen::Builder`]: https://docs.rs/cbindgen/*/cbindgen/struct.Builder.html
