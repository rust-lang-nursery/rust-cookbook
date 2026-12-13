# Word Guessing Game

[![std-badge]][std] [![anyhow-badge]][anyhow] [![cat-command-line-badge]][cat-command-line] [![cat-games-badge]][cat-games]

The first player runs the command with a secret word of ASCII letters. When standard output is an interactive terminal ([`IsTerminal`]), the program clears the terminal display and scrollback buffer and moves the cursor home via ANSI escape sequences before handing over to the second player, keeping piped output clean; clearing the terminal does not erase shell history. The second player guesses one letter at a time. Matching ignores case and reveals every occurrence. Six distinct incorrect guesses end the game. Repeated guesses cost nothing.

```rust
{{#include ../../crates/cli/word-guess/src/main.rs:game}}
```

```text
$ cargo run --quiet -p word-guess -- pep
___ (0/6 misses)
Guess a letter (a-z): p
p_p (0/6 misses)
Guess a letter (a-z): e
pep (0/6 misses)
You win!
```

[`IsTerminal`]: https://doc.rust-lang.org/std/io/trait.IsTerminal.html

{{#include ../links.md}}
