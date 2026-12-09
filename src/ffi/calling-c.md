# Calling C

A huge amount of useful code is written in C, and Rust can call it directly.
You declare the C functions you need, then call them like any other function.
The compiler can't see inside C code, though, so it can't promise those calls
are safe, and each one has to sit in an `unsafe` block.

The recipes in this chapter keep that unsafety small. Each C call lives inside
an ordinary safe Rust function, next to a comment explaining why the call is
sound.

For a deeper look at ownership and memory across the language boundary, read
the [FFI chapter of the Rustonomicon][nomicon-ffi]. If your crate ships its own
C or C++ source, [Build Time Tooling](../development_tools/build_tools.md)
shows how to compile it.

{{#include calling-c/libc-errno.md}}

{{#include calling-c/argc-argv.md}}

{{#include calling-c/callback.md}}

{{#include calling-c/bindgen.md}}

{{#include calling-c/sys-crate.md}}

[nomicon-ffi]: https://doc.rust-lang.org/nomicon/ffi.html

{{#include ../links.md}}
