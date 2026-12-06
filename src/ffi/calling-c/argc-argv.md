## Pass the program's arguments to C as `argc` and `argv`

[![std-badge]][std] [![cc-badge]][cc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]

Hands the program's arguments to a C function that expects them the way C's
`main` receives them: a count, and an array of pointers to NUL-terminated
strings that ends in a null pointer. Many C libraries ask for this in their
setup call so they can read their own command-line options.

The standard library does not expose the `argv` the operating system passed in,
so the recipe builds a new one from [`env::args_os`]: each argument becomes
NUL-terminated bytes through [`CString::new`], which fails if an argument
contains a NUL byte, and a second `Vec` holds pointers to them followed by
[`ptr::null_mut`]. Both live in `CArgs`, which must outlive the call because C
only receives pointers into it. The bytes are kept in `Vec<u8>` rather than
`CString` because C's `char **` lets the library write through them, which a
`CString`'s pointer does not allow. [`OsStringExt::into_vec`] keeps arguments
that are not valid UTF-8 intact, and makes this recipe Unix-only. The C file is
compiled by a one-line `build.rs`, as in [Build Time
Tooling](../development_tools/build_tools.md).

`src/args.c`

```c
{{#include ../../../crates/ffi/argv/src/args.c}}
```

`src/main.rs`

```rust,noplayground
{{#include ../../../crates/ffi/argv/src/main.rs::53}}
```

[`CString::new`]: https://doc.rust-lang.org/std/ffi/struct.CString.html#method.new
[`OsStringExt::into_vec`]: https://doc.rust-lang.org/std/os/unix/ffi/trait.OsStringExt.html#tymethod.into_vec
[`env::args_os`]: https://doc.rust-lang.org/std/env/fn.args_os.html
[`ptr::null_mut`]: https://doc.rust-lang.org/std/ptr/fn.null_mut.html
