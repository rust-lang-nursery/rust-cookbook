## Export a Rust function to C

[![std-badge]][std] [![cat-development-tools-badge]][cat-development-tools]

Exposes a word counter to C as `int count_words(const char *text)`.
`extern "C"` gives the function C's calling convention, and
[`#[unsafe(no_mangle)]`][no_mangle] keeps its symbol name exactly
`count_words` so the linker can find it; the attribute is `unsafe` because two
functions exported under the same name are undefined behavior. The function is
also `unsafe` for Rust callers, since it trusts the pointer it is given, and
its `# Safety` section states what C must guarantee. It rejects a null pointer
and text that is not UTF-8, then hands a `&str` to `word_count`, which is plain
Rust.

Setting `crate-type = ["staticlib", "lib"]` in `Cargo.toml` makes
`cargo build` produce `libffi_export.a` for C to link, while `lib` keeps the
crate usable from Rust and its own tests. The header that tells C the
function's signature is written by hand here; the next recipe generates it.

`src/lib.rs`

```rust,noplayground
{{#include ../../../crates/ffi/export/src/lib.rs::27}}
```

`include/words.h`

```c
{{#include ../../../crates/ffi/export/include/words.h}}
```

`c/main.c`

```c
{{#include ../../../crates/ffi/export/c/main.c}}
```

A static library leaves the standard library's own system dependencies to the
final link, so the C build adds the libraries that `cargo rustc --lib
--crate-type staticlib -- --print native-static-libs` lists for the platform.
On Linux:

```sh
cargo build --release
cc c/main.c -I include target/release/libffi_export.a \
    -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc -o words
./words
```

[no_mangle]: https://doc.rust-lang.org/reference/abi.html#the-no_mangle-attribute
