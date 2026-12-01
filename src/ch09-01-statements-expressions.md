# Statements and Expressions

{{#quiz ../quizzes/ch09-01-statements-expressions.toml}}

Rust is *expression-oriented*: almost everything that does work, including
`{ … }` blocks and control flow such as `if`, `match`, and `loop` (see [Basic
Control Flow](ch09-05-basic-control-flow.md)), is an expression with a value.
There are only a few kinds of statement, and they mostly exist to sequence
expressions.

|            | Has a value         | Examples                                            |
| ---------- | ------------------- | --------------------------------------------------- |
| Expression | yes: maybe `()`/`!` | `5`, `x + 1`, `f(x)`, `y = 2`, `{ let t = 1; t }`   |
| Statement  | no                  | `let x = 5;`, `fn f() {}`, `x + 1;`, `;`            |

## Expressions

An expression evaluates to a value of some type:

```rust
let n = 2 + 3 * 4;                                    // operators
let len = "hello".len();                              // method call
let parsed: i32 = " 123 ".trim().parse().expect("a number"); // chained calls
# let _ = (n, len, parsed);
```

Some expressions run only for their effect and have type `()` ("unit"):
assignment `x = 2`, compound assignment `x += 1`, calls to functions with no
return type, and `println!(…)`. For why `let x = y = 2` binds `x` to `()`, and
for place and value expressions, see [Bindings, Constants, and
Statics](ch09-02-bindings-constants-statics.md).

## Statements

A statement is executed for its effect and has no value. There are four kinds:

| Kind                 | Example                                        | Notes                                                   |
| -------------------- | ---------------------------------------------- | ------------------------------------------------------- |
| `let` declaration    | `let x = 5;`                                   | The `;` is part of `let`. `let` is not an expression.   |
| Item declaration     | `fn helper() {}`, `struct P;`, `use std::fmt;` | Visible in the whole enclosing block, even before it.   |
| Expression statement | `x += 1;`, `v.push(3);`, `println!("hi");`     | Evaluates the expression and discards its value.        |
| Empty statement      | `;`                                            | Does nothing.                                           |

**Block-like expressions need no `;`.** Blocks and control-flow expressions
(`if`, `match`, `loop`, `while`, `for`) can be statements without a trailing
`;`, but only if their type is `()`:

```rust
let mut n = 0;
{ n += 1 }      // type `()`: no `;` needed
// { n + 1 }    // ERROR E0308 here: expected `()`, found integer
assert_eq!(n, 1);
```

**Discarding values.** An expression statement discards its value silently,
unless the type is marked `#[must_use]`, as `Result` is:

```rust
"42".parse::<i32>();          // warning: unused `Result` that must be used
let _ = "42".parse::<i32>();  // explicit discard: no warning
```

For when `let _ = …` drops the value, see [Bindings, Constants, and
Statics](ch09-02-bindings-constants-statics.md).

## Block Expressions

A block `{ … }` holds zero or more statements, followed by an optional *tail
expression*: a final expression with no `;`. The block's value is the tail
expression, or `()` if there is none. A block is also a scope (see [Bindings,
Constants, and Statics](ch09-02-bindings-constants-statics.md)).

```rust
let y = {
    let x = 10;
    x + x          // tail expression: no `;`
};                 // this `;` ends the `let`
assert_eq!(y, 20);
```

**Gotcha: a trailing `;` removes the tail expression.** The block then
evaluates to `()`, which is rarely what you want. The compiler usually reports
it only later, where `y` is used as a number:

```rust
let y = {
    let x = 10;
    x + x;         // a statement now: the block has no tail expression
};
assert_eq!(y, ());
```

**Function bodies are blocks.** The tail expression is the return value. Use
`return` only to leave early:

```rust
fn double(x: i32) -> i32 {
    x * 2          // returned
}
# assert_eq!(double(2), 4);
```

```rust,compile_fail
fn double(x: i32) -> i32 {
    x * 2;         // ERROR E0308: mismatched types; hint: remove this semicolon
}
```
