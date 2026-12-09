## Give C an opaque handle

[![std-badge]][std] [![cat-development-tools-badge]][cat-development-tools]

Sometimes C needs to hold on to a Rust value whose layout it can't know. This
recipe lets C create, use and free a `WordCounter` built on a `HashMap`. C only
ever sees a pointer. The header declares `struct WordCounter` without defining
it, so C code can't look inside one or allocate one itself.

`word_counter_new` calls [`Box::into_raw`] to hand the allocation over to C. The
other functions borrow it back with the pointer's `as_mut` or `as_ref` methods,
which also turn a null pointer into `None`. Finally, `word_counter_free` calls
[`Box::from_raw`] to take ownership back so Rust can drop the value. Each
function's `# Safety` section spells out the rules C has to follow. The pointer
may only be used between `new` and `free`, and it must be freed exactly once.

`src/lib.rs`

```rust,noplayground
{{#include ../../../crates/ffi/handle/src/lib.rs::95}}
```

`include/word_counter.h`

```c
{{#include ../../../crates/ffi/handle/include/word_counter.h}}
```

`c/main.c`

```c
{{#include ../../../crates/ffi/handle/c/main.c}}
```

[`Box::from_raw`]: https://doc.rust-lang.org/std/boxed/struct.Box.html#method.from_raw
[`Box::into_raw`]: https://doc.rust-lang.org/std/boxed/struct.Box.html#method.into_raw
