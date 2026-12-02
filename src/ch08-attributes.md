# Attributes

Attributes are metadata attached to code that the Rust compiler (and some other
tools) uses to change its default behavior.

> [!NOTE]
> Rust Reference: <https://doc.rust-lang.org/reference/attributes.html>

Attributes with the form `#![...]` are inner attributes: they apply to the form
that the attribute is declared *within*.

```rust,ignore
// General metadata applied to the enclosing module or crate.
#![crate_type = "lib"]

// Inner attribute applies to the entire function.
fn some_unused_variables() {
  #![allow(unused_variables)]

  let x = ();
  let y = ();
  let z = ();
}
```

Attributes of the form `#[...]` are outer attributes: they apply to the form
that follows the attribute. In [Testing](ch06-testing.md) we saw the
`#[test]`, `#[cfg(test)]` and `#[ignore]` attributes. Other important ones are:

- `#[cfg(...)]`: controls conditional compilation
- `#[derive(...)]`: automatic trait implementations
- `#[allow(...)]`: controls linting level

## Attributes on Functions

| Attribute                                            | Effect                                          |
| ---------------------------------------------------- | ----------------------------------------------- |
| `#[must_use]`, `#[must_use = "reason"]`              | warns when a caller ignores the return value    |
| `#[deprecated]`, `#[deprecated(since, note)]`        | warns at every use of the function              |
| `#[inline]`, `#[inline(always)]`, `#[inline(never)]` | hints whether to copy the body into each caller |

For functions in general, see [Basic Functions](ch09-06-basic-functions.md).

**`#[must_use]`.** Use it when ignoring the result is almost certainly a bug,
for example a function that returns a new value instead of changing its input.
The optional string is shown as a note. `let _ = …` discards the value without
a warning:

```rust
#[must_use = "returns a new value; the argument is unchanged"]
fn clamped(n: i32) -> i32 { n.clamp(0, 100) }

clamped(150);         // warning: unused return value of `clamped` that must be used
let _ = clamped(150); // explicit discard: no warning
assert_eq!(clamped(150), 100);
```

Putting `#[must_use]` on a type, as `Result` does, makes every function that
returns it must-use (see [Statements and
Expressions](ch09-01-statements-expressions.md#statements)).

**`#[deprecated]`.** Marks a function that callers should stop using. It still
compiles; every use, even in the same crate, triggers the warning
`deprecated`. `since` and `note` are optional:

```rust
#[deprecated(since = "1.2.0", note = "use `area` instead")]
fn old_area(w: u32, h: u32) -> u32 { w * h }

#[allow(deprecated)]  // silences the warning for this statement
let a = old_area(2, 3); // without it: use of deprecated function `old_area`: use `area` instead
assert_eq!(a, 6);
```

**`#[inline]`.** Only a hint: the optimizer decides by itself whether to inline,
and mostly does so only with optimizations on (`release`). Inlining a function
from another crate needs its body, which the compiler normally does not export
for a non-generic function. `#[inline]` exports it; generic functions and some
very small functions are exported anyway.

- `#[inline]`: on small, hot, non-generic functions of a library that other
  crates call.
- `#[inline(always)]` and `#[inline(never)]`: stronger hints. Use them only
  when profiling shows a benefit; they can make code larger and slower.

In a binary crate, or with link-time optimization (`lto` in a
[profile](ch03-cargo.md#profiles)), `#[inline]` rarely matters.
