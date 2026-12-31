# Contributing to the Rust Cookbook

The cookbook needs contributors and is intended to be easy to
contribute to. Help is welcome.

- [Building and testing](#building-and-testing)
- [Finding what to contribute](#finding-what-to-contribute)
- [Adding an example](#adding-an-example)
- [Example guidelines](#example-guidelines)

## Building and testing

To start, clone the cookbook from git and navigate to that directory:

```sh
git clone https://github.com/rust-lang-nursery/rust-cookbook.git
cd rust-cookbook
```

Cookbook is built with [mdBook], spell checked with aspell, link checked
with lychee, and formatted with dprint. To install these automatically, run:

```sh
cargo xtask install-tools
```

Alternatively, you can manually install with:

```sh
cargo install --version "=$(cat .mdbook-version)" --locked mdbook
cargo install --version "=$(cat .lychee-version)" --locked lychee
cargo install --locked dprint
```

Then install aspell with your package manager. On Debian:

```bash
[sudo] apt install aspell -y
```

on Mac:

```sh
brew install aspell
```

To build and view the cookbook locally, run:

```sh
mdbook serve
```

Then open `http://localhost:3000` in a web browser to browse the cookbook. Any
changes you make to the cookbook source will be automatically rebuilt and
visible in the browser, so it can be helpful to keep this window open while
editing.

All examples in the cookbook are tested with [skeptic], a tool for
testing arbitrary markdown documentation in a style similar to
rustdoc.

To run the cookbook test suite (build the book first):

```sh
cargo test
```

To run only the skeptic tests (useful when working on examples):

```sh
cargo test --test skeptic
```

Skeptic keeps the compiled examples in `target/debug/.skeptic-bin`, so after the
first run only examples you changed are recompiled (examples still run every
time). Set `SKEPTIC_NO_BINARY_CACHE=1` to bypass the cache for a run, and
`SKEPTIC_BINARY_CACHE_MB` to change its size limit (default 1024 MB).

### xtask

To simplify common tasks like testing, building the book, and running linters.

First, ensure you have the required tools installed:

```bash
cargo xtask install-tools
```

- To run all tests:

  ```sh
  cargo xtask test all
  ```

- To run only the skeptic tests:

  ```sh
  cargo test --test skeptic
  ```

- To build the book locally:

  ```sh
  cargo xtask book
  ```

- Before making a PR, consider running:

```sh
cargo xtask check-all
```

Which runs as many of the checks CI runs as possible, but it can take more than a minute to run.

For more details on available tasks, please check the full [xtask README](./xtask/README.md).

## Linters

The Rust Cookbook comes with link checking and spell checking linters that
run on the continuous integration server. These linters should be run locally
before submitting a pull request to ensure there are no dead links or spelling
errors made.

To install the link checker, use Cargo:

```bash
cargo install lychee@0.24.2
```

Checking the links of the book locally can be done with the xtask tool.
First, ensure the book is built with mdBook.

```bash
cargo xtask book
cargo xtask test link
```

Alternatively, you can run lychee directly to check all files in the repository:

```bash
lychee --config ./ci/lychee.toml ./book
```

To check the spelling of the Rust Cookbook locally, run the following command
from the root of the Cookbook.

```sh
./ci/spellcheck.sh

# or, if you're using a different locale
LANG=en_US.UTF-8 ./ci/spellcheck.sh
```

If the spell checker finds a misspelled word, you have the opportunity to
correct the spelling mistake with the number keys. If the spelling mistake
is erroneous, add the word to the dictionary located in `ci/dictionary.txt`.
Pressing `a` or `l` will not add the word to the custom dictionary.

If there are no errors, it will just print the local Aspell version and exit.

[mdbook]: https://github.com/rust-lang-nursery/mdBook
[lychee]: https://github.com/lycheeverse/lychee
[skeptic]: https://github.com/brson/rust-skeptic

## Finding what to contribute

This project is intended to be simple to contribute to, and to always
have obvious next work items available. If at any time there is not
something obvious to contribute, that is a bug. Feel free to ask for
additional support in the cookbook's Zulip channel,
[#t-lang-docs/cookbook](https://rust-lang.zulipchat.com/#narrow/channel/520946-t-lang-docs.2Fcookbook).

The development process for the cookbook is presently oriented around
crates: we decide which crates to represent in the cookbook, then come
up with example use cases to write, then write the examples. And those
are the three basic, recurring types of contributions needed.

Look for GitHub issues with the [example] tag. The simplest way to
contribute is to claim one of these examples, and submit a PR adding
it. If you do claim one, please leave a comment saying so, so others
don't accidentally duplicate your work.

If you have an idea for an example for a specific crate, please
suggest it on the relevant [tracking issue].

A crate should generally only be added to the cookbook if it is the
(or a) recommendation for its problem domain on [blessed.rs], or ranks
at or near the top of its [crates.io] category by downloads. For more
about which crates are represented in the cookbook, see ["a note about
crate representation"][which-crates] in the cookbook.

[example]: https://github.com/rust-lang-nursery/rust-cookbook/issues?q=is%3Aissue+is%3Aopen+label%3Aexample
[tracking issue]: https://github.com/rust-lang-nursery/rust-cookbook/issues?q=is%3Aissue+is%3Aopen+label%3A%22tracking+issue%22
[which-crates]: https://rust-lang-nursery.github.io/rust-cookbook/about.html#a-note-about-crate-representation
[blessed.rs]: https://blessed.rs
[crates.io]: https://crates.io

## Adding an example

Adding an example involves:

- Deciding which _section_ of the book it belongs in
- Deciding which _categories_ apply to it
- Adding the example to the section index at the top of its section page (`src/<section>.md`)
- Adding the example to the appropriate section markdown file
- Updating badges and hyperlinks as needed
- Writing a useful description of the example

The finished commit will look something like [this one].

[this one]: https://github.com/rust-lang-nursery/rust-cookbook/commit/e698443f2af08d3106d953c68c1977eba3c3526c

Examples are presently organized in three ways:

- Book sections - the cookbook is a book, and is organized like a book
  in logical sections, like "basics", "encoding", "concurrency".
- Category tags - each example is tagged with one or more category
  tags, like "filesystem", "debugging".
- Crate tags - each example is tagged with one or more crate tags,
  indicating which crates are represented in the example. Those that
  use no additional crates are simply tagged 'std'.

For more about the organization of the book see ["how to read this
book"] in the cookbook.

Hopefully your example belongs to an obvious section and categories,
but since the cookbook is so new, quite possibly not. Ask on thread.

For most steps you can simply follow the lead of existing examples.
The art comes in writing effective examples.

["how to read this book"]: https://rust-lang-nursery.github.io/rust-cookbook/about.html#how-to-read-this-book

## Example guidelines

Examples in the cookbook have these goals and qualities:

- They can be described by a single sentence that states their utility.
- They can be read and understood by a complete beginner.
- They are standalone examples that can be copied into a learner's
  own workspace and compiled and modified for experimentation.
- They demonstrate real tasks, such that experienced developers
  may use it as a reference.
- They follow best practices and do not take shortcuts.
- They use consistent error handling.

#### Title

Examples should have a simple single-sentence title that describes
something a typical Rust user typically wants to do.

> ## Generate random numbers with given distribution

#### Description

Describe traits imported and the methods used. Think about what information
supports the use case and might not be obvious to someone new. Keep the
description to 1-4 sentences, avoiding explanations outside the scope of the
code sample.

Use third person narrative of the code execution, taking the opportunity
to link to API documentation. Always use
[active voice](https://www.plainlanguage.gov/guidelines/conversational/use-active-voice/).
Hyperlink all references to APIs, either
on doc.rust-lang.org/std or docs.rs, and style them as `code`. Use
wildcard version specifiers for crate links.

Any requirements to execute the code that are not apparent, such as
passing environment flags, should be added after the code sample.

#### Cargo features

When the code only compiles with a Cargo feature enabled in `Cargo.toml`
(for example `clap`'s `derive` or `tokio`'s `macros`), say so in a banner: a
block quote placed after the description and before the code sample. Use this
sentence, naming every feature the example needs and the crate that owns them,
and link each feature to its documentation:

```markdown
> This recipe requires the [`macros`] and [`time`] feature flags of `tokio` to be enabled in `Cargo.toml`.

[`macros`]: https://docs.rs/crate/tokio/*/features#macros
[`time`]: https://docs.rs/crate/tokio/*/features#time
```

Use "feature flag" for one feature and "feature flags" for several. When an
example needs features of more than one crate, name each crate in the same
sentence ("... of `sqlx` and the [`full`] feature flag of `tokio` ..."). List
only the features the example needs, not the ones the standalone crate's
`Cargo.toml` enables for its other examples (prefer `macros` and
`rt-multi-thread` to `tokio`'s `full`). Do not repeat the requirement in the
description, or in a `toml` block after the code. A banner on a page that
includes the recipe, such as the shared one at the top of the SQLx page,
counts for the recipe.

The banner also sets what the copy button on the recipe's crate chips copies: the
`Cargo.toml` line with those features, such as
`tokio = { version = "1", features = ["macros", "time"] }`. The chips belong to
the banner when they are in the same section of the page, or when the banner is
above them (the shared one at the top of the SQLx page). The chips in the
section tables and the crate index copy the line without features.

`cargo test -p book-check` checks this (see [Book checks](#book-checks)).

#### Code

Examples are intended to be read by complete beginners, and copied into
projects for experimentation. They should follow best practices and
not take shortcuts.

The example should have minimal code that doesn't directly support the
description of the example. Keep extra functions and types to a
minimum.

When an example must handle the possibility of errors, follow the error handling
templates in ["A note about error handling"][errors]. Examples always set up
error handling correctly and propagate errors with `?` (not `try!`, `urwrap`, or
`expect`). If there is no need for error handling in the example, prefer `main()`.

Avoid glob imports (`*`), even for preludes, so that users can see what
traits are called. (Some crates might consider using glob imports for preludes
best practice, making this awkward.)

Examples should be simple and obvious enough that an experienced dev
do not need comments.

Examples should compile without warnings, clippy lint warnings, or panics.
The code should be formatted by rustfmt. Hide all error boilerplate and
parts of the sample that do not accomplish the subject of the example.

Mark examples that depend on external systems with `no_run` or remove them
if they are not required for the example. Avoid inline comments, preferring
explanation in the description.

> ```rust,edition2018
> use rand::distributions::{Normal, Distribution};
>
> fn main() {
>    let mut rng = rand::rng();
>    let normal = Normal::new(2.0, 3.0);
>    let v = normal.sample(&mut rng);
>    println!("{} is from a N(2, 9) distribution", v)
> }
> ```

Finally, this book is intended to demonstrate the integration
of crates that work well together. We are on the lookout for examples
that feature multiple crates sensibly.

[errors]: https://rust-lang-nursery.github.io/rust-cookbook/about.html#a-note-about-error-handling

## Book checks

`cargo test -p book-check` checks the book's structure from the markdown in
`src/`, without building it. The tests are in
`packages/book-check/tests/`; a failure names the page and what to
fix. They check that:

- every recipe is listed in its section's table, in the order of the sidebar and
  of the recipe page, and every row links to a page and heading that exist;
- the chips under a recipe's heading are the crates and categories of its row;
- a recipe that includes code from a crate under `crates/` has a banner for each
  dependency of that crate that enables features and that the code uses (see
  [Cargo features](#cargo-features)), and the banner only names features the
  crate enables, and the chips of that recipe copy the line with those features.

Two cases are marked in the markdown, not in a list in the tests:

- A heading that is a guide or an explanation, not a recipe, has
  `<!-- not-a-recipe -->` on the line below it. A heading that only groups
  recipes (`## C` above the `### ...` recipes) needs nothing: it needs no row of
  its own when a recipe below it has one.
- A recipe that uses a dependency but needs none of the features its crate
  enables for other recipes has `<!-- needs-no-features: name -->` anywhere in
  its markdown (several names are separated by commas). The test fails if the
  recipe does not use that dependency, so the marker cannot go stale.
