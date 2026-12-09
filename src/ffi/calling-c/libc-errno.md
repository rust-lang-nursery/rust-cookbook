## Call a C library function and report its error

[![libc-badge]][libc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings] [![cat-os-badge]][cat-os]

This recipe reads the machine's host name with [`libc::gethostname`] on Unix.
The `libc` crate already declares the C standard library's functions and
types, so there is no `extern` block to write.

Like most C functions, `gethostname` fills a buffer that the caller provides.
It returns -1 when it fails and leaves the reason in `errno`.
[`io::Error::last_os_error`] reads `errno` and turns it into an ordinary Rust
error. Reading the name back out of the buffer needs no extra `unsafe`.
[`CStr::from_bytes_until_nul`] finds the terminating NUL byte, and returns an
error if C never wrote one.

```rust
{{#include ../../../crates/ffi/libc/src/bin/hostname.rs::24}}
```

[`CStr::from_bytes_until_nul`]: https://doc.rust-lang.org/std/ffi/struct.CStr.html#method.from_bytes_until_nul
[`io::Error::last_os_error`]: https://doc.rust-lang.org/std/io/struct.Error.html#method.last_os_error
[`libc::gethostname`]: https://docs.rs/libc/*/libc/fn.gethostname.html
