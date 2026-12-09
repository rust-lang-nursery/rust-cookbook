## Keep panics from crossing the boundary

[![std-badge]][std] [![cat-development-tools-badge]][cat-development-tools]

This recipe turns a panic inside an exported function into an error code that C
can check. C has no idea what a Rust panic is. If a panic unwinds out of an
`extern "C"` function, the whole process aborts and the C caller never gets a
chance to recover.

In this example `mean` has a bug. It divides by zero when given an empty slice.
`mean_i32` runs it inside [`panic::catch_unwind`], which returns `Err` if the
closure panics. The C program gets `MEAN_PANICKED` back and carries on, and the
panic message still reaches standard error through the usual panic hook.

`catch_unwind` can't help if the crate is built with `panic = "abort"`, because
then there is no unwinding to catch. Sometimes a panic is meant to pass through
C and be caught by Rust further up the stack, as with a Rust callback that C
calls on Rust's behalf. In that case, declare the function `extern "C-unwind"`
instead, and compile the C code in between with unwinding enabled.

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
