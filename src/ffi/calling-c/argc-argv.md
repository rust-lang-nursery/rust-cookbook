## Pass the program's arguments to C as `argc` and `argv`

[![std-badge]][std] [![cc-badge]][cc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]

Many C libraries ask for the program's command-line arguments in their setup
call, in the same shape that C's `main` receives them. That shape is a count
plus an array of pointers to NUL-terminated strings, with a null pointer at the
end.

The standard library doesn't expose the `argv` that the operating system passed
in, so this recipe builds a fresh one from [`env::args_os`]. Each argument is
turned into NUL-terminated bytes with [`CString::new`], which fails if an
argument already contains a NUL byte. A second vector holds a pointer to each
argument, followed by a null pointer. Both vectors live in `CArgs`, and it has
to outlive the call because C only receives pointers into it.

The bytes are stored as `Vec<u8>` rather than `CString`. C's `char **` lets the
library write through the pointers, and a `CString` doesn't allow that.
Converting with [`OsStringExt::into_vec`] keeps arguments that aren't valid UTF-8
intact, but it also makes the recipe Unix-only. The C file is compiled by a
one-line build script, as shown in [Build Time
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
