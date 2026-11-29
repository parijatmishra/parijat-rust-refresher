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
that follows the attribute. In [Testing](/src/ch06-testing.md) we saw the
`#[test]`, `#[cfg(test)]` and `#[ignore]` attributes. Other important ones are:

- `#[cfg(...)]`: controls conditional compilation
- `#[derive(...)]`: automatic trait implementations
- `#[allow(...)]`: controls linting level
