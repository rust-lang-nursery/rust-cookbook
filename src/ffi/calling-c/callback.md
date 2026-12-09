## Pass a Rust callback to C

[![libc-badge]][libc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]

This recipe sorts a slice with C's [`qsort`][libc::qsort], which calls back into
Rust every time it compares two elements. C knows nothing about the element
type. It passes each element as an untyped `*const c_void` pointer and expects
the comparison function to use C's calling convention.

The `compare` function meets that requirement by being declared
`unsafe extern "C" fn`. It is unsafe because it trusts the pointers it is
handed. It is also generic, so `compare::<T>` produces a separate C callback for
every type that `c_sort` is used with. The result of [`Ord::cmp`] converts
directly to the negative, zero or positive number that `qsort` expects. If
`cmp` panics, the panic can't unwind into C, and the program aborts instead.

```rust
{{#include ../../../crates/ffi/libc/src/bin/qsort.rs::39}}
```

[`Ord::cmp`]: https://doc.rust-lang.org/std/cmp/trait.Ord.html#tymethod.cmp
[libc::qsort]: https://docs.rs/libc/*/libc/fn.qsort.html
