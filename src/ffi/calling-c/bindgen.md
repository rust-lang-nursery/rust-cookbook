## Generate bindings from a C header

[![bindgen-badge]][bindgen] [![cc-badge]][cc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]

Instead of writing the `extern` declarations for a C library by hand, this
recipe generates them from the library's header.

The build script first compiles the bundled C code with `cc`. Then `bindgen`
reads `src/geometry.h` and writes the matching Rust into `OUT_DIR`. The output
includes a `#[repr(C)]` `Point` struct, an `extern` block for the two functions,
and compile-time checks that the struct's size and field offsets match C's.
[`Builder::allowlist_file`] limits the output to what this header declares and
leaves out everything it includes. `CargoCallbacks` makes the script rerun
whenever the header changes.

`main.rs` pulls the generated code in with [`include!`] and wraps each function,
so callers never have to write `unsafe`. bindgen parses C with libclang, which
must be installed to build this recipe.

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
[`include!`]: https://doc.rust-lang.org/std/macro.include.html
