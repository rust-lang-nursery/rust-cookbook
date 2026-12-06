## Use a `-sys` crate for a system library

[![libz-sys-badge]][libz-sys] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings] [![cat-compression-badge]][cat-compression]

Calls zlib through [`libz-sys`], which finds the system's zlib with pkg-config
or builds the copy it bundles, links it, and declares its functions. A crate
named `-sys` by convention does only that: it exposes the C API as it is, with
nothing made safe. Safe APIs live in a separate crate on top, such as
[`flate2`][flate2] for zlib, so several of them can share one copy of the
library. This recipe writes two small safe functions itself. [`zlibVersion`]
returns a C string that zlib owns, which [`CStr::from_ptr`] borrows, and
[`crc32`] takes its length as a 32-bit `uInt`, so `checksum` hands it slices of
at most that size.

```rust
{{#include ../../../crates/ffi/libz/src/main.rs::28}}
```

[`CStr::from_ptr`]: https://doc.rust-lang.org/std/ffi/struct.CStr.html#method.from_ptr
[`crc32`]: https://docs.rs/libz-sys/*/libz_sys/fn.crc32.html
[`libz-sys`]: https://docs.rs/libz-sys/*/libz_sys/
[`zlibVersion`]: https://docs.rs/libz-sys/*/libz_sys/fn.zlibVersion.html
