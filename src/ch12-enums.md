# Enums

> [!NOTE]
> Placeholder. Planned scope below.
>
> This chapter owns `Option`, `Result` (basics), `match` on enums, and the
> pattern-conditional forms. [Basic Control
> Flow](ch09-05-basic-control-flow.md) keeps `match` on primitive types.
> [Patterns](ch13-patterns.md) owns the full pattern syntax.

Planned sections:

- Defining enums: unit, tuple, and struct variants; `impl` on enums.
- `Option<T>`: `Some`, `None`; no null.
- `Result<T, E>` basics (error handling in depth: [Error
  Handling](ch16-error-handling.md)).
- `match` on enums: exhaustiveness, binding variant data.
- Pattern-conditional forms: `if let`, `let … else`, `while let`, let chains.

## `if let`, `while let`, and Let Chains

Draft, moved from [Basic Control Flow](ch09-05-basic-control-flow.md).

The `let` in `if let`, `while let`, and let chains (edition 2024) is part of the
`if`/`while` syntax, not an expression:

```rust
let a = Some(3);
if let Some(x) = a && x > 0 {
    assert_eq!(x, 3);
}
```
