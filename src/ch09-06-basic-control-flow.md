# Basic Control Flow

Control-flow constructs are expressions: they produce values. See [Statements
and Expressions](ch09-01-statements-expressions.md).

## `if`

```rust
let n = 12;
let size = if n > 10 { "big" } else { "small" };      // `if` is an expression
let parity = if n % 2 == 0 { "even" } else { "odd" }; // branches: same type
assert_eq!((size, parity), ("big", "even"));
```

An `if` without `else` has type `()`. Used as a statement, an `if` needs no `;`,
but only if its type is `()`:

```rust
let mut n = 0;
if n == 0 { n += 1 }         // type `()`: no `;` needed
// if n > 0 { 1 } else { 2 } // ERROR E0308 here: expected `()`, found integer
assert_eq!(n, 1);
```

## `match`

```rust
let n = 7;
let name = match n { 1 => "one", 7 => "seven", _ => "many" };
assert_eq!(name, "seven");
```

## `loop`, `while`, `for`

`break value` gives a `loop` its value:

```rust
let mut i = 0;
let square = loop {
    i += 1;
    if i * i > 20 { break i * i; }
};
assert_eq!(square, 25);
```

`while` and `for` always have type `()`:

```rust
let mut n = 0;
for i in 0..3 { n += i }     // type `()`: no `;` needed
assert_eq!(n, 3);
```

## Labeled Blocks

`break 'label value` leaves a labeled block early with a value:

```rust
let n = 7;
let sign = 'check: {
    if n < 0 { break 'check "negative"; }
    "non-negative"
};
assert_eq!(sign, "non-negative");
```

## `if let`, `while let`, and Let Chains

The `let` in `if let`, `while let`, and let chains (edition 2024) is part of the
`if`/`while` syntax, not an expression:

```rust
let a = Some(3);
if let Some(x) = a && x > 0 {
    assert_eq!(x, 3);
}
```

## Diverging Expressions: `!`

`return`, `break`, `continue`, `panic!(…)`, `std::process::exit(…)`, and a
`loop` without `break` never produce a value. Their type is `!` ("never"),
which coerces to any type, so they fit in any branch:

```rust
fn tens(s: &str) -> i32 {
    let n: i32 = match s.parse() {
        Ok(n) => n,
        Err(_) => return 0, // type `!`, accepted where an `i32` is expected
    };
    n * 10
}
# assert_eq!(tens("4"), 40);
# assert_eq!(tens("x"), 0);
```
