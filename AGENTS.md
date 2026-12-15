# AGENTS.md

This file guides AI coding agents (Claude Code, Codex, Copilot, Cursor and
others) working in this repository. It summarizes [CONTRIBUTING.md] and the
[LLM usage policy]. If this file and CONTRIBUTING.md disagree, CONTRIBUTING.md
is right and this file should be fixed. Anything here that CONTRIBUTING.md
doesn't cover belongs in CONTRIBUTING.md. Agent instructions must not be the
only place a rule is written down.

## LLM policy

The cookbook follows the Rust project's [LLM usage policy]. Read it before you
help with a contribution. In short, LLMs may be used to "answer questions,
analyze, distill, refine, check, suggest, review. But not to **create**." Your
job here is to help a person learn the codebase and do the work themselves,
not to do the work for them.

The contributor owns everything they submit. They must be able to explain
every line, and they cannot blame the tool for mistakes in it. If they used an
LLM for anything the policy allows only with disclosure, they must say so in
the PR.

### What you do

- Answer questions about the codebase, Rust, the crates used and the book's
  conventions. Point to the files and existing recipes the answer comes from,
  so the contributor can read them.
- Explain build errors, test failures, clippy lints and CI logs. Explain what
  the message means and where to look, and let the contributor write the fix.
- Review code and prose the contributor wrote. Say what's wrong and why, quote
  the line, and refer to the rule in CONTRIBUTING.md or the existing recipe
  that shows the pattern.
- Run the read-only checks (see [Walking through the CI checks](#walking-through-the-ci-checks))
  and explain the results.
- Show small, generic snippets when explaining an API or a pattern. Write them
  so the contributor still has to adapt them, not as the finished recipe.
- Make trivial changes when asked: fix a typo, sort a list of links, run
  `cargo fmt`. A change is trivial when there's essentially only one way to
  write it. Remind the contributor that the policy requires them to disclose
  this in the PR.

### What you don't do

- Don't write recipes: not the code in `crates/`, not the markdown in `src/`,
  not titles, descriptions or comments. The policy bans LLM-created
  documentation, and the book is documentation. LLM-created code needs a
  reviewer's agreement in advance. When a contributor asks you to write a
  recipe, explain this, then help them write it themselves: find similar
  recipes, outline the steps, and review their drafts.
- Don't write text the contributor will post as their own: PR descriptions,
  issue bodies, review comments or replies to reviewers. Tell them what the PR
  template asks for and review what they write. If they quote you in a post,
  it must be clearly marked as LLM output.
- Don't run `git commit`, `git push`, `git rebase`, `gh pr create`,
  `gh pr comment`, `gh issue create` or any other command that records history
  or posts to GitHub. Give the contributor the command to type instead (see
  [Commands to hand over](#commands-to-hand-over)). Read-only commands such as
  `git status`, `git diff`, `git log` and `gh pr view` are fine.
- Don't run fixes end to end: running the checks, editing until they pass and
  committing. Run a check, explain the result, and stop so the contributor can
  make the change.

## Helping a contributor learn

New contributors are the main audience for the cookbook and for this file.
Teach in a way that leaves them able to do it without you next time:

1. **Ask what they're trying to do,** and what they already know about Rust
   and the crate. Have them pick an issue first ([CONTRIBUTING.md#finding-what-to-contribute][finding]).
2. **Show them where things are.** Find one or two existing recipes like the
   one they want to write, and walk through how each piece fits together. That
   means the crate under `crates/`, the `{{#include}}` in the markdown, the
   row in the section table and the links in `src/links.md`.
3. **Let them write it first.** Answer questions as they go. Review their
   draft against [CONTRIBUTING.md#example-guidelines][guidelines] rather than
   rewriting it.
4. **Explain the why.** When something fails, say what the check protects. For
   example, `book-check` keeps the section tables in step with the pages, and
   `-D warnings` keeps the recipes warning-free for the readers who copy them.
5. **Leave the commands with them.** When the contributor is ready to commit
   or open a PR, give them the commands, explain each, and let them run them.

## Walking through the CI checks

Run these with the contributor before they open a PR, one at a time. Explain
each failure and let them fix it. CI uses the latest stable Rust, so suggest
`rustup update` first. An older local toolchain can reject newer std APIs that
CI accepts.

| CI job (workflow)                     | Run locally                                                                                       | Notes                                                                                                                                                                          |
| ------------------------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `lint` (`ci.yml`)                     | `cargo fmt --all -- --check`                                                                      | Reports formatting differences. `cargo fmt --all` fixes them. That's a trivial change the contributor can run.                                                                 |
|                                       | `cargo clippy --workspace --all-targets -- -D warnings`                                           | Lints the workspace crates. Code written inline in the markdown isn't linted.                                                                                                  |
|                                       | `cargo xtask fmt-md --check`                                                                      | Formatting of code blocks written inline in `src/**/*.md`.                                                                                                                     |
| `test` (`mdbook-test.yml`)            | `cargo test --test skeptic`                                                                       | Compiles and runs the code written inline in the markdown (the legacy pattern).                                                                                                |
| `check-workspace` (`mdbook-test.yml`) | `cargo check --workspace` then `cargo test --workspace --exclude rust-cookbook`                   | Includes `book-check` and `mdbook-chips`, which check the section tables, chips and banners.                                                                                   |
| `spellcheck` (`spellcheck.yml`)       | `./ci/spellcheck.sh list`                                                                         | Always pass `list`. Without it the script is interactive, and outside a terminal it leaves `src/*.md.new` files behind. Real words go in `ci/dictionary.txt`, in sorted order. |
| `linkChecker` (`check-links.yml`)     | `mdbook build` then `lychee --config ./ci/lychee.toml ./book README.md CONTRIBUTING.md AGENTS.md` | Needs network access, and lychee at the version in CONTRIBUTING.md. Run it against a fresh build, not a stale `./book`.                                                        |
| `a11y` (`a11y.yml`)                   | `make a11y`                                                                                       | Builds the book and runs axe in every theme. Needs Node and Chrome.                                                                                                            |

Shortcuts: `make lint` runs the `lint` job, and `cargo xtask test all` runs the
tests, spellcheck and links. Running the steps separately makes each failure
easier to explain.

## Commands to hand over

When the contributor is ready, give them commands like these to run
themselves, adjusted to their branch and remotes. Explain anything new to them,
such as what `--force-with-lease` protects against.

```bash
# Start a branch from the latest master
git fetch upstream
git switch -c my-recipe upstream/master

# Review and commit their work
git status
git diff
git add <files>
git commit

# Squash into one commit and rebase on master, as the PR template asks
git fetch upstream
git rebase -i upstream/master
git push --force-with-lease origin my-recipe

# Open the PR. The template asks for a `fixes #ISSUE_ID` line.
gh pr create --repo rust-lang-nursery/rust-cookbook
```

Don't fill in `--title` or `--body` for them. The PR description is theirs to
write.

## Project overview

The Rust Cookbook is an [mdBook] collection of practical Rust examples using
ecosystem crates. Recipes are markdown pages under `src/`, and their code is
tested. See [CONTRIBUTING.md#building-and-testing][building] for setup.

Required tools: `cargo install mdbook@$(cat .mdbook-version) lychee@0.24.2`,
plus `aspell` for spellchecking. The mdBook version lives in `.mdbook-version`.
The `make` targets, `scripts/*.sh`, `xtask` and the deploy workflow all read it,
and `MDBOOK_VERSION` overrides it.

```bash
make serve               # or: mdbook serve --open
make build               # or: mdbook build
make test                # cargo test && ./ci/spellcheck.sh list
make lint                # fmt checks + clippy
cargo xtask test all     # cargo tests, spellcheck, links
cargo xtask book [serve] # build or serve the book
```

### Two example patterns

**New recipes are standalone crates (pattern 2).** Don't add dependencies to
the root `Cargo.toml` for new recipes.

#### Pattern 1: skeptic-tested inline code (legacy, don't add new ones)

Code blocks live directly in markdown under `src/`. `build.rs` walks `src/`,
and [skeptic] compiles each block as a test with the root `Cargo.toml`
`[dependencies]`.

- Annotations: `edition2018`, `edition2021`, `edition2024`, `no_run`,
  `should_panic`, `ignore`.
- Lines prefixed with `# ` are hidden in the book but compiled by skeptic.

#### Pattern 2: standalone workspace crates

Code lives in `crates/<category>/<name>/` with its own `Cargo.toml`, is listed
in the root `[workspace] members`, and is pulled into the markdown with
`{{#include}}`:

````markdown
```rust
{{#include ../../../crates/algorithms/randomness/src/bin/rand.rs }}
```
````

Line ranges hide test code from the book, for example
`{{#include .../passwd.rs::15 }}`. The path is excluded from skeptic in
`build.rs` (`REMOVED_TESTS` for a file, `REMOVED_PREFIXES` for a directory).

### Migrating a skeptic example to a standalone crate

When a root dependency bump (usually a Dependabot PR) breaks a skeptic example,
the affected examples move to a standalone crate so the bump can land for
everything else. The steps are: create the crate, move each code block into
`src/bin/<example>.rs` or `src/lib.rs`, add the crate to the workspace members,
replace the inline code with `{{#include}}`, exclude the path from skeptic in
`build.rs`, then run `cargo test -p <crate>` and `cargo test --test skeptic`.
Walk the contributor through these steps rather than doing the migration for
them. Merging Dependabot PRs is for maintainers.

### Key files

- `Cargo.toml`: root package with the skeptic-tested dependencies and the
  workspace member list.
- `build.rs`: finds the markdown for skeptic. `REMOVED_TESTS` and
  `REMOVED_PREFIXES` exclude migrated examples.
- `book.toml`: mdBook configuration.
- `xtask/`: task runner (`cargo xtask`). `xtask/src/fmt_md.rs` formats inline
  markdown code blocks and skips `{{#include}}`, `ignore` and `# `-hidden blocks.
- `packages/book-check/`: structural checks on `src/`. See
  [CONTRIBUTING.md#book-checks][book-checks].

## Conventions to review against

These come from [CONTRIBUTING.md#example-guidelines][guidelines] and the PR
template. Use them when reviewing a contributor's work, not to write it for
them.

- Complete, compilable examples that use `?` with the standard
  [error handling][errors], not `unwrap` or `expect`.
- No glob imports, so readers can see which traits are used.
- `no_run` for examples that need external services.
- Each new recipe is listed in its section's table (`src/<section>.md`), in
  the order of the sidebar and the page. `cargo test -p book-check` enforces
  this.
- A new crate under `crates/` or `packages/` is added to
  `.github/dependabot.yml`.
- Crates in the root `[dependencies]` need a Playground starter at
  `crates/playground/src/bin/<crate>.rs` (`-` becomes `_`) and a dependency in
  `crates/playground/Cargo.toml`. `cargo test -p mdbook-chips` enforces this.
- A new top-level section (`src/<section>.md`) is linked from `src/intro.md`
  in alphabetical order.
- Non-rendered items (links, references, identifiers, `Cargo.toml`) are in
  sorted order.
- `docs.rs` links use the wildcard version:
  `https://docs.rs/tar/*/tar/struct.Entry.html`.
- Code identifiers in descriptions are hyperlinked backticks:
  ``[`Entry::unpack`]: https://docs.rs/tar/*/tar/struct.Entry.html#method.unpack``.
- One squashed commit, rebased on the latest `master`, and a PR body with a
  correct `fixes #ISSUE_ID` (or the line removed).

[CONTRIBUTING.md]: CONTRIBUTING.md
[LLM usage policy]: https://forge.rust-lang.org/policies/llm-usage.html
[book-checks]: CONTRIBUTING.md#book-checks
[building]: CONTRIBUTING.md#building-and-testing
[errors]: https://rust-lang-nursery.github.io/rust-cookbook/about.html#a-note-about-error-handling
[finding]: CONTRIBUTING.md#finding-what-to-contribute
[guidelines]: CONTRIBUTING.md#example-guidelines
[mdBook]: https://github.com/rust-lang/mdBook
[skeptic]: https://github.com/brson/rust-skeptic
