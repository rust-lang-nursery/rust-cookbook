## Give C an opaque handle

[![std-badge]][std] [![cat-development-tools-badge]][cat-development-tools]

Lets C create, use and free a Rust value whose layout C cannot know, here a
`WordCounter` built on a `HashMap`. C only ever holds a pointer to it: the
header declares `struct WordCounter` without defining it, so C code cannot
look inside or allocate one itself. [`Box::into_raw`] in `word_counter_new`
hands the allocation over to C, the other functions borrow it back with
[`as_mut`][pointer-as_mut] or [`as_ref`][pointer-as_ref], which also turn a null
pointer into `None`, and [`Box::from_raw`] in `word_counter_free` takes
ownership back so Rust can drop it. Each function's `# Safety` section states
the rules C must follow: use the pointer only between `new` and `free`, and
free it once.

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
[pointer-as_mut]: https://doc.rust-lang.org/std/primitive.pointer.html#method.as_mut
[pointer-as_ref]: https://doc.rust-lang.org/std/primitive.pointer.html#method.as_ref
