# xtask - (Rust Cookbook)

## Available Tasks

### install_tools

`xtask` can install the tools the project needs, which it also uses on other
tasks, ensure you already [have them installed](./../CONTRIBUTING.md#building-and-testing).

### `test`

Run various tests for the project. You can specify individual tests or run them all.

- `cargo`: Run the `cargo test` command for the Rust code.
- `spellcheck`: Run the spellcheck script.
- `link`: Verify links within the project.
- `all`: Run all the tests (default).

**Usage:**

```bash
cargo xtask test [all | cargo | spellcheck | link]
```

### `book`

Build or serve the project's documentation using `mdbook`.

- `build`: Build the book (default).
- `serve`: Serve the book locally and open it in a browser.

**Usage:**

```bash
cargo xtask book [build | serve]
```

### fmt

Formats the rust code using `rustfmt` (including inlined in the markdown), and other languages, including markdown prose, using `dprint`.

**Usage:**

```bash
cargo xtask fmt [--check]
```

### CI checks

Most CI checks can be run locally, useful before making a PR.

**Usage:**

```sh
cargo xtask check-all
```
