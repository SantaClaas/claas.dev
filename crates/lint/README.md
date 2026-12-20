# claas-dev-lint

Checks a repository's Rust for rules of the Rust guideline that Clippy has no lint for. It parses every `.rs` file in the folder it's given, apart from `target/`, `.git/` and `node_modules/`, with `ra_ap_syntax` (rust-analyzer's parser), prints each finding as `file:line: message`, and fails when there is one.

It started in [week-budget-planner](https://github.com/SantaClaas/week-budget-planner), whose [Rust guideline](https://github.com/SantaClaas/week-budget-planner/blob/main/docs/guidelines/rust.md) the rules come from until the guidelines move here.

## Running it

In this repository:

```sh
cargo run --locked --package claas-dev-lint -- .
```

In another project, installed from this repository at a fixed commit, which Cargo builds with this repository's `Cargo.lock`. It needs Rust 1.100 or newer: run it inside a project that pins that toolchain, or name it (`cargo +1.100.0 install …`).

```sh
cargo install --locked --git https://github.com/SantaClaas/claas.dev --rev <commit> claas-dev-lint
claas-dev-lint .
```

## The rules

- **A conversion is a `TryFrom` or a `FromStr`** ([`src/conversion.rs`](src/conversion.rs)), as [Values with rules](https://github.com/SantaClaas/week-budget-planner/blob/main/docs/guidelines/rust.md#values-with-rules) asks. It fails on a function in a type's own `impl` that takes no `self`, takes one value, and returns the type in an `Option` or a `Result`, such as `fn read(number: i64) -> Option<Self>`. Clippy's `should_implement_trait` only knows the trait methods' own names, such as `from_str`, so it misses one called `read` or `parse`. Where such a function can't be the trait's, say a `const fn` that a constant calls, a comment on it says why: `// Not a conversion: a constant calls it`.

A new rule is a module of its own with a `check` that takes a file's text, called from [`src/main.rs`](src/main.rs).

## License

Apache 2.0, in [`LICENSE`](../../LICENSE) at the root of the repository.
