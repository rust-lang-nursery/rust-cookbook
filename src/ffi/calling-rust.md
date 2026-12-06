# Calling Rust

A Rust library can be called from C, or from any language that can call C, by
exporting functions with C's calling convention and building the crate as a
library C can link. The exported functions are the boundary: they check what C
hands them, convert it to Rust types, and call ordinary Rust that knows nothing
about FFI.

{{#include calling-rust/export.md}}

{{#include calling-rust/cbindgen.md}}

{{#include calling-rust/opaque-handle.md}}

{{#include calling-rust/catch-panic.md}}

{{#include ../links.md}}
