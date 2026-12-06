# Calling C

Rust calls C through declarations in an `unsafe extern "C"` block, and every call
is `unsafe` because the compiler cannot check what the C side does with the
pointers it is given. The recipes here keep each call behind a safe function
and say, in a `// SAFETY:` comment, which of the C function's rules make the call
sound. For the full picture of ownership, layout and unwinding across the
boundary, see the [FFI chapter of the Rustonomicon][nomicon-ffi] and the
[Rust FFI Omnibus]. To compile C or C++ that ships with your crate, see
[Build Time Tooling](../development_tools/build_tools.md).

{{#include calling-c/libc-errno.md}}

{{#include calling-c/argc-argv.md}}

{{#include calling-c/callback.md}}

{{#include calling-c/bindgen.md}}

{{#include calling-c/sys-crate.md}}

[nomicon-ffi]: https://doc.rust-lang.org/nomicon/ffi.html
[Rust FFI Omnibus]: http://jakegoulding.com/rust-ffi-omnibus/

{{#include ../links.md}}
