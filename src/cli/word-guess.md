# Word Guessing Game

[![std-badge]][std] [![cat-command-line-badge]][cat-command-line] [![cat-games-badge]][cat-games]

The first player runs the command with a secret word of ASCII letters, clears the terminal display, and hands it over. The second player guesses one letter at a time. Matching ignores case and reveals every occurrence. Six distinct incorrect guesses end the game. Repeated guesses cost nothing.

```text
$ cargo run --quiet -p word-guess -- pep
___ (0/6 misses)
Guess a letter: p
p_p (0/6 misses)
Guess a letter: e
pep (0/6 misses)
You win!
```

```rust
{{#include ../../crates/cli/word-guess/src/main.rs:game}}
```

{{#include ../links.md}}
