# Basic Control Flow

{{#quiz ../quizzes/ch09-05-basic-control-flow.toml}}

Control-flow constructs are expressions: they produce values (see [Statements
and Expressions](ch09-01-statements-expressions.md)). This lesson uses them
with primitive types. For `if let`, `let … else`, `while let`, and let chains,
see [Enums](ch12-enums.md).

| Construct                           | Type                                        | Value                         |
| ----------------------------------- | ------------------------------------------- | ----------------------------- |
| `if c { a } else { b }`             | the type of both branches                   | the branch taken              |
| `if c { a }`                        | `()`                                        |                               |
| `match x { … }`                     | the type of all arms                        | the arm taken                 |
| `loop { … }`                        | the type of its `break` values; `!` if none | `break value`                 |
| `while c { … }`, `for p in e { … }` | `()`                                        |                               |
| `'a: { … }` (labeled block)         | the type of the tail and `break 'a` values  | the tail, or `break 'a value` |

## `if`

The condition takes no parentheses (they trigger the warning `unused_parens`).
The braces are required, even around a single statement:

```rust
let n = -3;
let sign = if n < 0 {
    "negative"
} else if n == 0 {
    "zero"
} else {
    "positive"
};
assert_eq!(sign, "negative");
```

**The condition must be a `bool`.** No integer is "truthy" (see
[Booleans](ch09-03-basic-data-types.md#booleans)):

```rust,ignore
let mut n = 3;
if n {}           // ERROR E0308: expected `bool`, found integer
if n != 0 {}      // OK
if n = 5 {}       // ERROR E0308: expected `bool`, found `()`; hint: compare with `==`
```

**`if` is an expression, so Rust has no `?:`.** Both branches must have the
same type:

```rust
let n = 12;
let size = if n > 10 { "big" } else { "small" }; // C: `n > 10 ? "big" : "small"`
assert_eq!(size, "big");
```

```rust,ignore
let a = if n > 10 { 1 } else { "one" }; // ERROR E0308: `if` and `else` have incompatible types
let b = if n > 10 { 1 };                // ERROR E0317: `if` may be missing an `else` clause
```

An `if` without `else` has type `()`, so its block must have type `()` too. As
a statement, such an `if` needs no `;` (see
[Statements](ch09-01-statements-expressions.md#statements)):

```rust
let mut n = 0;
if n == 0 { n += 1 }         // type `()`: no `;` needed
// if n > 0 { 1 } else { 2 } // ERROR E0308 here: expected `()`, found integer
assert_eq!(n, 1);
```

## `match` on Primitive Types

`match` tests a value against patterns from top to bottom and evaluates the
first arm that matches. Unlike C's `switch`, it has no fallthrough and needs no
`break`. All arms must have the same type:

```rust
let n = 7;
let name = match n {
    0 => "zero",
    1 | 2 => "one or two",   // `|`: either pattern
    3..=9 => "a few",        // inclusive range
    _ => "many",             // `_`: anything
};
assert_eq!(name, "a few");
```

A `,` ends each arm. It is optional after the last arm, and after an arm whose
body is a block `{ … }`.

Patterns for primitive types:

| Pattern         | Matches                        | Example                     |
| --------------- | ------------------------------ | --------------------------- |
| Literal         | that value                     | `0`, `'a'`, `"yes"`, `true` |
| `p \| q`        | `p` or `q`                     | `1 \| 2`                    |
| `a..=b`, `..=b` | a range, end included          | `'a'..='z'`, `..=0`         |
| `a..b`, `..b`   | a range, end excluded          | `0..10`, `..0`              |
| `a..`           | `a` or more                    | `10..`                      |
| `_`             | anything; binds nothing        | `_`                         |
| Name            | anything; binds it to the name | `n`                         |
| Tuple           | element by element             | `(0, _)`                    |

Range bounds must be literals or constants. A variable fails with E0080
("runtime values cannot be referenced in patterns"); use a guard instead.

**Guards.** `pattern if condition =>` matches only if the condition is also
true. A name pattern binds the value, for use in the guard and the body:

```rust
let n = -4;
let kind = match n {
    0 => "zero",
    x if x < 0 && x % 2 == 0 => "negative even",
    x if x < 0 => "negative odd",
    _ => "positive",
};
assert_eq!(kind, "negative even");
```

**Exhaustiveness.** The arms must cover every possible value, or compilation
fails with E0004. Arms with guards do not count: the compiler does not evaluate
guards. An integer `match` usually needs a `_` arm:

```rust,ignore
let a = match n { 0 => 0, 1 => 1 };                    // ERROR E0004: `i32::MIN..=-1_i32` and `2_i32..=i32::MAX` not covered
let b = match n { x if x < 0 => 0, x if x >= 0 => 1 }; // ERROR E0004: guards don't count
```

```rust
let byte: u8 = 200;
let half = match byte { 0..=127 => "low", 128..=255 => "high" }; // all of `u8`: no `_` needed
assert_eq!(half, "high");
```

**Gotcha: a name in a pattern binds; it does not compare.** In the commented
line, `limit` is a new binding that matches anything and shadows the outer
`limit`. The compiler warns ("unreachable pattern", "unused variable"). To
compare, use a `const` or a guard. A misspelled `const` name binds too:

```rust
const LIMIT: i32 = 5;
let limit = 5;
let n = 3;
let a = match n { LIMIT => "at limit", _ => "other" };           // `const`: compares
let b = match n { x if x == limit => "at limit", _ => "other" }; // guard: compares
// let c = match n { limit => "at limit", _ => "other" };        // binds: always "at limit"
assert_eq!((a, b), ("other", "other"));
```

**Matching a tuple** tests several values at once:

```rust
let (x, y) = (0, 5);
let place = match (x, y) {
    (0, 0) => "origin",
    (0, _) => "on the y axis",
    (_, 0) => "on the x axis",
    _ => "elsewhere",
};
assert_eq!(place, "on the y axis");
```

**`matches!(value, pattern)`** returns whether the pattern matches. The pattern
may use `|` and a guard:

```rust
let c = 'q';
assert!(matches!(c, 'a'..='z' | 'A'..='Z'));
assert!(matches!(c, 'a'..='z' if c != 'x'));
```

For patterns that take apart enums, structs, and references, see
[Enums](ch12-enums.md) and [Patterns](ch13-patterns.md).

## Loops

| Loop                    | Runs                    | `break value` | Type                                        |
| ----------------------- | ----------------------- | ------------- | ------------------------------------------- |
| `loop { … }`            | until `break`           | yes           | the type of its `break` values; `!` if none |
| `while cond { … }`      | while `cond` is `true`  | no            | `()`                                        |
| `for pat in expr { … }` | once per item of `expr` | no            | `()`                                        |

`break` leaves the innermost loop. `continue` skips to its next iteration.

### `loop`

```rust
let mut i = 0;
let square = loop {
    i += 1;
    if i * i > 20 { break i * i; }   // the loop's value
};
assert_eq!(square, 25);
```

`while` and `for` can end without a `break`, so they cannot have a value:

```rust,ignore
let a = for i in 0..3 { break i; }; // ERROR E0571: `break` with value from a `for` loop
```

### `while`

```rust
let mut n = 27;
let mut steps = 0;
while n != 1 {
    n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
    steps += 1;
}
assert_eq!(steps, 111);
```

**No `do … while`.** Test at the end of a `loop`:

```rust
let mut n = 0;
loop {
    n += 1;                // the body runs at least once
    if n >= 3 { break; }
}
assert_eq!(n, 3);
```

**Gotcha: write `loop`, not `while true`.** Besides the warning (`while_true`:
"denote infinite loops with `loop { ... }`"), the compiler ignores the value of
a `while` condition, so it assumes that the body may not run. It rejects code
that `loop` accepts:

```rust
let x;
loop { x = 1; break; }       // the body certainly runs
assert_eq!(x, 1);
```

```rust,ignore
let x;
while true { x = 1; break; }
assert_eq!(x, 1);            // ERROR E0381: used binding `x` is possibly-uninitialized
```

### `for`

`for pattern in expression` runs the body once per item of an iterator, or of
a value that converts into one (see [Iterators](ch22-iterators.md)). There is
no C-style `for (init; cond; step)`: use a range (see [Ranges](#ranges)) or
`while`.

```rust
let mut sum = 0;
for i in 1..=4 { sum += i }  // 1, 2, 3, 4; type `()`: no `;` needed
assert_eq!(sum, 10);
```

### Labels

A label `'name:` before a loop lets `break` and `continue` in inner loops
target it:

```rust
let mut found = (0, 0);
'outer: for i in 1..10 {
    for j in 1..10 {
        if i * j == 42 {
            found = (i, j);
            break 'outer;              // leaves both loops
        }
    }
}
assert_eq!(found, (6, 7));

let mut primes = 0;
'next: for n in 2..20 {
    for d in 2..n {
        if n % d == 0 { continue 'next; } // not prime: try the next `n`
    }
    primes += 1;
}
assert_eq!(primes, 8);                 // 2, 3, 5, 7, 11, 13, 17, 19
```

`break 'label value` works when `'label` names a `loop` or a block (see
[Labeled Blocks](#labeled-blocks)).

## Ranges

| Syntax  | Type               | Contains    | Iterable in `for` |
| ------- | ------------------ | ----------- | ----------------- |
| `a..b`  | `Range`            | `a ≤ x < b` | yes               |
| `a..=b` | `RangeInclusive`   | `a ≤ x ≤ b` | yes               |
| `a..`   | `RangeFrom`        | `a ≤ x`     | yes, with no end  |
| `..b`   | `RangeTo`          | `x < b`     | no                |
| `..=b`  | `RangeToInclusive` | `x ≤ b`     | no                |
| `..`    | `RangeFull`        | everything  | no                |

The types are in `std::ops`. The module `std::range` has newer versions that
are `Copy`, but in edition 2024 the syntax still produces the `std::ops` types.

Only integer and `char` ranges are iterable; a float range fails with E0277
("`Range<{float}>` is not an iterator"). For a step or the reverse order, call a
method on the range:

```rust
let mut evens = 0;
for i in (0..10).step_by(2) { evens += i }  // 0, 2, 4, 6, 8
let mut order = 0;
for i in (1..=3).rev() { order = order * 10 + i } // 3, 2, 1
let mut letters = 0;
for _ in 'a'..='z' { letters += 1 }
assert_eq!((evens, order, letters), (20, 321, 26));
assert!((1..=5).contains(&5));             // `&5`: see Ownership
assert!(!(1..5).contains(&5));
```

Gotchas:

```rust,ignore
for i in 10..0 {}          // runs 0 times: empty, not reversed; write `(0..10).rev()`
for i in 0..10.rev() {}    // ERROR E0689: `0..(10.rev())`; write `(0..10).rev()`
for i in ..5 {}            // ERROR E0277: `RangeTo<{integer}>` is not an iterator
for b in 0..256 {          // ERROR: range endpoint is out of range for `u8`
    let x: u8 = b;         //        write `0..=255` or `0..=u8::MAX`
}
```

Ranges also select part of an array or a string, as in `&a[1..3]` (see
[Slices](ch10-03-slices.md)), and serve as
patterns (see [`match`](#match-on-primitive-types)). For the other iterator
methods, see [Iterators](ch22-iterators.md).

## Looping Over Arrays

```rust
let a = [10, 20, 30];
let mut sum = 0;
for x in a { sum += x }                 // each element, by value
assert_eq!(sum, 60);
// println!("{a:?}"); // ERROR: a cannot be used anymore
let mut weighted = 0;
for (i, x) in a.iter().enumerate() {    // index and element; `x` is a `&i32`
    weighted += i as i32 * x;
}
assert_eq!(weighted, 80);
```

Prefer these to `for i in 0..a.len() { … a[i] … }`: indexing checks bounds, and
Clippy flags the loop (`needless_range_loop`).

Note:
1. For what `for x in a` does to a non-`Copy` array, see [Memory and
Ownership](ch10-01-ownership-memory.md).
2. For `for x in &a` and `for x in &mut a`, see [References and
Borrowing](ch10-02-references.md).
3. For `iter`, `iter_mut`, and `into_iter`, see [Iterators](ch22-iterators.md).

## Labeled Blocks

`break 'label value` leaves a labeled block early with a value. Use it to exit
early without writing a function or a `loop`:

```rust
let n = 7;
let sign = 'check: {
    if n < 0 { break 'check "negative"; }
    "non-negative"
};
assert_eq!(sign, "non-negative");
```

Gotchas:

```rust,ignore
loop {
    'a: {
        if done { break; }  // ERROR E0695: unlabeled `break` inside of a labeled block
    }
}
'b: { continue 'b; }        // ERROR E0696: `continue` pointing to a labeled block
```

## Diverging Expressions: `!`

`return value`, or `return` in a function that returns `()`, leaves the
enclosing function from anywhere in its body. Prefer a tail expression for the
normal result (see [Block
Expressions](ch09-01-statements-expressions.md#block-expressions)), and
`return` for early exits.

These expressions never produce a value. Their type is `!` ("never"):

| Expression                   | Effect                                                 |
| ---------------------------- | ------------------------------------------------------ |
| `return`, `return value`     | leaves the function                                    |
| `break`, `continue`          | leaves a loop or block, or skips to the next iteration |
| `loop { … }` with no `break` | runs forever                                           |
| `panic!("…")`                | panics with the message                                |
| `unreachable!()`             | panics: "internal error: entered unreachable code"     |
| `todo!()`                    | panics: "not yet implemented"                          |
| `unimplemented!()`           | panics: "not implemented"                              |
| `std::process::exit(code)`   | ends the process with exit status `code`               |

`!` coerces to any type, so these fit in any branch or arm:

```rust
fn tens(c: char) -> u32 {
    let d = match c {
        '0'..='9' => c as u32 - '0' as u32,
        _ => return 0,          // type `!`, accepted where a `u32` is expected
    };
    d * 10
}
assert_eq!((tens('4'), tens('x')), (40, 0));
```

```rust,should_panic
let n = 5;
let half = if n % 2 == 0 { n / 2 } else { panic!("odd: {n}") }; // panics: "odd: 5"
# let _ = half;
```

A function that never returns declares the return type `-> !` (see [Basic
Functions](ch09-06-basic-functions.md)).

For `?`, which returns early on an error, and for what a panic does, see [Error
Handling](ch16-error-handling.md). For `return` inside a closure, see
[Closures](ch21-closures.md).
