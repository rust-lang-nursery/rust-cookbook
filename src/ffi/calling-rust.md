# Calling Rust

Any language that can call C can also call a Rust library. The library exports
functions with C's calling convention and is built as something C can link.
Those exported functions form the boundary. They check what C hands them,
convert it to Rust types, and then call ordinary Rust code that knows nothing
about FFI.

{{#include calling-rust/export.md}}

{{#include calling-rust/cbindgen.md}}

{{#include calling-rust/opaque-handle.md}}

{{#include calling-rust/catch-panic.md}}

{{#include ../links.md}}
