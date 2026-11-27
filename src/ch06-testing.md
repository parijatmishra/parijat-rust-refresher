# Testing

{{#quiz ../quizzes/ch06-testing.toml}}

Rust has built-in test support: `rustc --test` compiles a test harness into a crate, and `cargo test` builds and runs it. A test is a function marked with `#[test]`; it passes if it returns without panicking.

> [!NOTE]
> - The testing chapter of the Rust book at <https://doc.rust-lang.org/book/ch11-00-testing.html>
> - `cargo test` reference at <https://doc.rust-lang.org/cargo/commands/cargo-test.html>

## Types of tests

| Kind        | Location                                         | Access                                    | Purpose                                              |
| ----------- | ------------------------------------------------ | ----------------------------------------- | ---------------------------------------------------- |
| Unit        | `#[cfg(test)] mod tests` in any source file      | Private items of the same module          | Test small pieces of logic in isolation              |
| Integration | `tests/` directory next to `src/`                | Public API of the library only            | Test the crate as an external user would use it      |
| Doc         | Code blocks in `///` documentation comments       | Public API, as in rendered documentation  | Keep examples in the documentation correct           |

`#[cfg(test)]` compiles the module only when building tests, so test helpers stay out of release builds. Each file in `tests/` is a separate crate: share helper code through a submodule such as `tests/common/mod.rs`, which Cargo does not treat as a test target.

## Commands

| Command                          | Tests run                                                              |
| -------------------------------- | ----------------------------------------------------------------------- |
| `cargo test`                     | Unit, integration, and doc tests of the current package.                 |
| `cargo test --lib`               | Unit tests of the library target only.                                   |
| `cargo test --test <name>`       | Integration tests in `tests/<name>.rs` only.                             |
| `cargo test --doc`               | Doc tests only.                                                          |
| `cargo test <filter>`            | All tests whose name contains `<filter>`, across every target.           |
| `cargo test --workspace`         | Tests of every workspace member.                                         |
| `cargo test -- --ignored`        | Only tests marked `#[ignore]`; without the flag they are skipped.        |
| `cargo test -- --nocapture`      | Any, showing the `println!` output of passing tests.                     |
| `cargo test -- --test-threads=1` | Any, one test at a time instead of in parallel.                          |

Arguments after `--` go to the test harness, not to Cargo. By default the harness runs tests in parallel on separate threads and captures the output of passing tests.

## Unit tests

File: *src/lib.rs*

```rust
pub fn add(left: i32, right: i32) -> i32 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    #[ignore = "slow; run with --ignored"]
    fn adds_many_numbers() {
        let sum: i32 = (0..1_000_000).fold(0, |acc, n| add(acc, 1));
        assert_eq!(sum, 1_000_000);
    }
}
# fn main() {}
```

Use `assert!`, `assert_eq!`, and `assert_ne!` to check results; a panicking assertion fails the test. Add `#[should_panic]` to a test that must panic, and `#[ignore]` to skip a test unless asked for.

## Integration tests

File: *tests/arithmetic.rs*

```rust,ignore
use my_crate::add;

#[test]
fn adds_two_numbers() {
    assert_eq!(add(2, 3), 5);
}
```

Replace `my_crate` with the package's library name. The `use` works like in any external crate: private items are unreachable. This block is `ignore`d here because `my_crate` does not exist in this book; it compiles and runs in a real package.

## Doc tests

File: *src/lib.rs*

````rust
/// Returns one more than `value`.
///
/// ```
/// assert_eq!(my_crate::increment(1), 2);
/// ```
pub fn increment(value: i32) -> i32 {
    value + 1
}
# fn main() {}
````

`rustdoc` compiles each code block in a doc comment as a test, so examples that drift from the API fail `cargo test --doc`. Hide setup lines that clutter the example by prefixing them with `# `; they compile but do not render.

## Organizing tests in larger crates

Unit tests stay next to the code they test: every module file gets its own `#[cfg(test)] mod tests`, so a large crate interleaves tests with implementation instead of collecting them in one place. Integration tests grow horizontally: add one file per feature area under `tests/`, and run a single file with `cargo test --test <name>`.

```text
my-crate/
├── src/
│   ├── lib.rs          # #[cfg(test)] mod tests for crate-level items
│   └── parser.rs       # #[cfg(test)] mod tests for the parser module
└── tests/
    ├── common/
    │   └── mod.rs      # shared helpers; not a test target
    ├── arithmetic.rs   # one test binary
    └── parser_api.rs   # another test binary
```

Cargo compiles every `.rs` file directly in `tests/` as a separate test binary, and files in subdirectories join a test binary only when that binary declares them with `mod`. A helper file such as `tests/common.rs` would become its own (empty) test target and appear in the output, so put shared code in a subdirectory like `tests/common/mod.rs`, which Cargo never treats as a target.

File: *tests/common/mod.rs*

```rust,ignore
/// Builds the fixture every integration test starts from.
pub fn sample_numbers() -> Vec<i32> {
    vec![1, 2, 3]
}
```

File: *tests/arithmetic.rs*

```rust,ignore
mod common;

use my_crate::add;

#[test]
fn adds_the_fixture() {
    let sum: i32 = common::sample_numbers().into_iter().fold(0, add);
    assert_eq!(sum, 6);
}
```

`mod common;` inside a test file resolves to the `common/` subdirectory next to it. Each test binary declares its own `mod common;`; only helpers used by that binary get compiled into it.
