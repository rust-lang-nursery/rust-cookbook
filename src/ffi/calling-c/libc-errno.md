## Call a C library function and report its error

[![libc-badge]][libc] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings] [![cat-os-badge]][cat-os]

Reads the machine's host name with [`libc::gethostname`] on Unix. The [`libc`]
crate declares the C standard library's functions and types, so there is no
`extern` block to write. Like most C functions, `gethostname` fills a buffer
the caller provides and returns `-1` on failure, leaving the reason in `errno`,
which [`io::Error::last_os_error`] turns into an ordinary Rust error.
[`CStr::from_bytes_until_nul`] then reads the name back without a second
`unsafe` block, and fails cleanly if C left the buffer unterminated.

```rust
{{#include ../../../crates/ffi/libc/src/bin/hostname.rs::24}}
```

[`CStr::from_bytes_until_nul`]: https://doc.rust-lang.org/std/ffi/struct.CStr.html#method.from_bytes_until_nul
[`io::Error::last_os_error`]: https://doc.rust-lang.org/std/io/struct.Error.html#method.last_os_error
[`libc::gethostname`]: https://docs.rs/libc/*/libc/fn.gethostname.html
[`libc`]: https://docs.rs/libc/*/libc/
