# Documentation

Rust documentation comments support Markdown. Cargo and `rustdoc` turn them into HTML documentation.

> [!NOTE]
> - The rustdoc book at <https://doc.rust-lang.org/rustdoc/>
> - `cargo doc` reference at <https://doc.rust-lang.org/cargo/commands/cargo-doc.html>

## Tools

Use Cargo for packages and workspaces. It supplies `rustdoc` with the crate's edition, dependencies, and other build options.

| Command                                    | Effect                                                                                                          |
| ------------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| `cargo doc`                                | Build HTML documentation under `target/doc/`, including dependencies.                                            |
| `cargo doc --open`                         | Build documentation and open it in a browser for local review.                                                   |
| `cargo doc --no-deps`                      | Build only the selected package's documentation, excluding dependencies; faster and focused on your own API.     |
| `cargo doc --workspace --no-deps`          | Document every workspace member, excluding dependencies.                                                         |
| `cargo doc --document-private-items`       | Include private items for internal documentation review.                                                         |
| `rustdoc --edition 2024 src/lib.rs`        | Build one crate's documentation directly into `doc/` without Cargo; supply build flags yourself.                 |
| `rustdoc --test --edition 2024 src/lib.rs` | Run Rust documentation code blocks as tests without Cargo; with Cargo, use `cargo test --doc`.                   |

## Comments

| Syntax       | Kind            | Placement                                       |
| ------------ | --------------- | ----------------------------------------------- |
| `// ...`     | Non-doc line    | Anywhere a comment is allowed.                  |
| `/* ... */`  | Non-doc block   | Anywhere a block comment is allowed.            |
| `/// ...`    | Outer doc line  | Before a function, type, module, or other item. |
| `/** ... */` | Outer doc block | Before the documented item.                     |
| `//! ...`    | Inner doc line  | At the start of a crate or module.              |
| `/*! ... */` | Inner doc block | At the start of a crate or module.              |

Use outer doc comments for individual items. Use inner doc comments for the enclosing crate or module. Ordinary comments explain implementation details without appearing in generated documentation.

## Example

File: *src/lib.rs*

```rust
//! A small arithmetic library.
//!
//! Inner line doc comments document this crate.

/*!
Inner block doc comments also document the enclosing item.
Both inner forms commonly appear at the start of `lib.rs` or a module.
*/

// An ordinary line comment records implementation notes only.
/* An ordinary block comment is also omitted from the documentation. */

/// Returns one more than `value`.
///
/// Outer line doc comments document the following function.
pub fn increment(value: i32) -> i32 {
    value + 1
}

/**
Returns twice `value`.

Outer block doc comments also document the following item.
*/
pub fn double(value: i32) -> i32 {
    value * 2
}
# fn main() {}
```
