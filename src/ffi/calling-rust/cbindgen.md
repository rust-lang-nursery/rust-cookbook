## Generate a C header with cbindgen

[![cbindgen-badge]][cbindgen] [![cat-development-tools-badge]][cat-development-tools]

A hand-written C header has to be kept in sync with the Rust code forever. This
recipe generates the header from the Rust source instead, so the two can't
drift apart.

The build script runs [`cbindgen::Builder`] over the crate with the settings in
`cbindgen.toml`. Every `#[repr(C)]` type and exported function becomes a C
declaration, and its doc comments come along with it. `Point` and `Quadrant` are
passed by value, so no pointers cross the boundary and the exported functions
don't need `unsafe`. The `rerun-if-changed` lines regenerate the header only
when the Rust API or the settings change.

The generated header is checked in. C users can find it at a fixed path, and
any change to it shows up in code review. A C program links against the static
library exactly as in the previous recipe.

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
