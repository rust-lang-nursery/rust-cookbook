## Calculate SHA256 sum of iso files concurrently

[![rayon-badge]][rayon] [![walkdir-badge]][walkdir] [![sha2-badge]][sha2] [![data-encoding-badge]][data-encoding] [![cat-concurrency-badge]][cat-concurrency][![cat-filesystem-badge]][cat-filesystem]

This recipe calculates the SHA-256 digest of every file with the iso extension
in a directory using [`sha2`]. [`sha2`]: https://docs.rs/sha2/*/sha2/
[`Walkdir::new`] iterates the directory and the matching
paths are collected into a `Vec`. [`par_iter`] then spreads the work of reading
each file and computing its hash across rayon's global thread pool, which has
one thread per available core by default. The digests are gathered with
[`collect`] into a single [`Result`], so the first error stops the run.

```rust,no_run
{{#include ../../../crates/concurrency/parallel/src/bin/threadpool_walk.rs }}
```

[`collect`]: https://docs.rs/rayon/*/rayon/iter/trait.ParallelIterator.html#method.collect
[`par_iter`]: https://docs.rs/rayon/*/rayon/iter/trait.IntoParallelRefIterator.html#tymethod.par_iter
[`Result`]: https://doc.rust-lang.org/std/result/enum.Result.html
[`sha2`]: https://docs.rs/sha2/*/sha2/
[`Walkdir::new`]: https://docs.rs/walkdir/*/walkdir/struct.WalkDir.html#method.new
