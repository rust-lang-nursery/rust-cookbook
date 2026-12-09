## Use a `-sys` crate for a system library

[![libz-sys-badge]][libz-sys] [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings] [![cat-compression-badge]][cat-compression]

This recipe calls zlib through [`libz-sys`]. The crate finds the system's zlib
with pkg-config, or builds the copy it bundles, then links it and declares its
functions. By convention, a crate whose name ends in `-sys` does only that. It
exposes the C API as it is and makes nothing safe. Safe wrappers live in a
separate crate on top, such as [`flate2`][flate2] for zlib, which lets several
of them share one copy of the library.

Here the recipe writes two small safe functions of its own. `zlibVersion`
returns a C string owned by zlib, which [`CStr::from_ptr`] borrows without
copying. `crc32` takes its length as a 32-bit `uInt`, so `checksum` feeds it the
slice in chunks no larger than that.

```rust
{{#include ../../../crates/ffi/libz/src/main.rs::28}}
```

[`CStr::from_ptr`]: https://doc.rust-lang.org/std/ffi/struct.CStr.html#method.from_ptr
[`libz-sys`]: https://docs.rs/libz-sys/*/libz_sys/
