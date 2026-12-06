## Keep panics from crossing the boundary

[![std-badge]][std] [![cat-development-tools-badge]][cat-development-tools]

Turns a panic inside an exported function into an error code that C can check.
C has no idea what a Rust panic is, so a panic that unwinds out of an
`extern "C"` function stops the whole process with an abort, and the C caller
never gets a chance to recover. Here `mean` has a bug, dividing by zero on an
empty slice, and `mean_i32` runs it inside [`panic::catch_unwind`], which
returns `Err` if the closure panics. The C program gets `MEAN_PANICKED` back
and carries on; the panic message still goes to standard error through the
usual panic hook.

`catch_unwind` cannot help when the crate is built with `panic = "abort"`,
since there is no unwinding to catch. When a panic is meant to travel through C
back to Rust code that catches it, as with a Rust callback that C calls on
Rust's behalf, declare the function `extern "C-unwind"` instead; the C code in
between must then be compiled to allow unwinding.

`src/lib.rs`

```rust,noplayground
{{#include ../../../crates/ffi/panic/src/lib.rs::41}}
```

`include/mean.h`

```c
{{#include ../../../crates/ffi/panic/include/mean.h}}
```

`c/main.c`

```c
{{#include ../../../crates/ffi/panic/c/main.c}}
```

[`panic::catch_unwind`]: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html
