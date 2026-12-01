# Debugging

{{#quiz ../quizzes/ch07-debugging.toml}}

> [!NOTE]
> Out-of-scope of this chapter: step-by-step/interactive debugging.

> [!NOTE]
> - `std` macro documentation at <https://doc.rust-lang.org/std/macros.html>
> - The `dbg!` macro at <https://doc.rust-lang.org/std/macro.dbg.html>

## Printing

| Macro       | Stream | Use for                                   |
| ----------- | ------ | ----------------------------------------- |
| `println!`  | stdout | The program's regular output              |
| `eprintln!` | stderr | Errors, warnings, and diagnostic messages |

Both take a format string like `format!`. For its syntax (width, precision,
hex, named arguments), see [Formatting](ch34-formatting.md).

```rust
fn main() {
    let count = 3;
    println!("processed {count} items");        // program output
    eprintln!("warning: {count} items remain"); // diagnostic
}
```

## Assertions

| Macro                  | Panics when             | Failure message shows      |
| ---------------------- | ----------------------- | -------------------------- |
| `assert!(cond)`        | `cond` is `false`       | The condition text          |
| `assert_eq!(a, b)`     | `a != b`                | Both values, via `Debug`    |
| `assert_ne!(a, b)`     | `a == b`                | Both values, via `Debug`    |

A failed assertion panics, unwinding the current thread. All three accept extra format arguments for a custom message. `assert_eq!` and `assert_ne!` require both operands to implement `Debug` and `PartialEq`.

```rust
fn main() {
    let width = 4;
    assert!(width > 0, "width must be positive, got {width}");
    assert_eq!(width * 2, 8);
    assert_ne!(width, 0);
}
```

Assertions double as tests (see [Testing](ch06-testing.md)) and as invariant checks in regular code. Use `debug_assert!` and its variants for checks that release builds should skip entirely.

## `dbg!`

`dbg!(expr)` prints the source location, the expression text, and its `Debug` value to stderr, then returns the value. Because it returns the value, you can wrap an expression in place without restructuring the code.

```rust
fn main() {
    let numbers = [1, 2, 3];
    let total = dbg!(numbers.iter().sum::<i32>()) * 2;
    println!("{total}");
}
```

This prints something like `[src/main.rs:3:17] numbers.iter().sum::<i32>() = 6` to stderr, then `12` to stdout. `dbg!` takes ownership of its argument and gives it back; write `dbg!(&value)` to only borrow it.

## Debug formatting

The `{}` format specifier prints the value of an expression, if the `Display` trait is defined for the type of the expression. Sometimes, we want to see the internal structure of a value, whether or not it implements the `Display` trait.  If the type of the value implements the `Debug` trait, we can use the following format specifiers:

| Specifier | Output                                    |
| --------- | ----------------------------------------- |
| `{:?}`    | Compact, one line                         |
| `{:#?}`   | Pretty-printed, one field per line        |

Most built-in types already implement `Debug`. For your own types, use `#[derive(Debug)]` to implement it painlessly. For example:

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let point = Point { x: 3, y: 4 };
    println!("{point:?}");  // Point { x: 3, y: 4 }
    println!("{point:#?}"); // one field per line
}
```

For the rest of the format syntax, and for implementing `Display` for your own
types, see [Formatting](ch34-formatting.md).

## Test output

The test harness captures the stdout and stderr of each test. Output of *passing* tests is hidden; output of *failing* tests is printed with the failure report, so `println!`, `eprintln!`, and `dbg!` inside a test appear only when it fails. To see the output of passing tests, run `cargo test -- --nocapture`; see [Testing](ch06-testing.md#commands).
