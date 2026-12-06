## Pass a Rust callback to C

[![libc-badge]][libc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]

Sorts a slice with the C library's [`libc::qsort`], which calls back into Rust to
compare elements. C knows nothing about the element type, so it passes each one
as an untyped [`*const c_void`][c_void] and expects a function with C's calling
convention. An `unsafe extern "C" fn` is that function: it is `unsafe` because
it trusts its pointers, and generic, so `compare::<T>` is a separate C callback
for each type `c_sort` is used with. The result of [`Ord::cmp`] converts
directly, since `qsort` wants a negative, zero or positive number. A panic in
`cmp` cannot unwind into C; the program aborts instead.

```rust
{{#include ../../../crates/ffi/libc/src/bin/qsort.rs::39}}
```

[`Ord::cmp`]: https://doc.rust-lang.org/std/cmp/trait.Ord.html#tymethod.cmp
[`libc::qsort`]: https://docs.rs/libc/*/libc/fn.qsort.html
[c_void]: https://doc.rust-lang.org/std/ffi/enum.c_void.html
