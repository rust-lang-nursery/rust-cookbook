## Export a Rust function to C

[![std-badge]][std] [![cat-development-tools-badge]][cat-development-tools]

This recipe exposes a Rust word counter to C as
`int count_words(const char *text)`.

Declaring the function `extern "C"` gives it C's calling convention. The
[`#[unsafe(no_mangle)]`][no_mangle] attribute keeps its symbol name exactly
`count_words`, so the linker can find it. The attribute is marked unsafe because
exporting two functions under the same name is undefined behavior. The function
is also unsafe to call from Rust, since it trusts the pointer it receives, and
its `# Safety` section spells out what C must guarantee. It rejects a null
pointer and any text that isn't UTF-8, then passes a `&str` to `word_count`,
which is plain Rust.

With `crate-type = ["staticlib", "lib"]` in `Cargo.toml`, `cargo build` produces
`libffi_export.a` for C to link. The `lib` entry keeps the crate usable from
Rust and from its own tests. The header that gives C the function's signature
is written by hand here. The next recipe shows how to generate it.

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

A static library doesn't carry the system libraries that Rust's standard
library depends on, so the C build has to link them itself. Running
`cargo rustc --lib --crate-type staticlib -- --print native-static-libs` lists
the ones your platform needs. On Linux the build looks like this.

```sh
cargo build --release
cc c/main.c -I include target/release/libffi_export.a \
    -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc -o words
./words
```

[no_mangle]: https://doc.rust-lang.org/reference/abi.html#the-no_mangle-attribute
