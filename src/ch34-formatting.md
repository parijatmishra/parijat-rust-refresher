# Formatting

> [!NOTE]
> Placeholder. Planned scope below.
>
> This chapter owns the format-string syntax and implementing `Display`.
> [Debugging](ch07-debugging.md) keeps only how to see a value while debugging
> (`println!`, `eprintln!`, `dbg!`, `{:?}`, `{:#?}`, `#[derive(Debug)]`) and
> links here.

Planned sections:

- **Macro family:** `format!`, `print!`, `println!`, `eprint!`, `eprintln!`,
  `write!`, `writeln!`, `panic!`/`assert!` messages, `format_args!` (one line).
- **Arguments:** positional `{0}`, named `{name}`, inline `{x}`; `{{` and `}}`
  escapes.
- **Format spec:** `{:[fill][align][sign][#][0][width][.precision][type]}`.
  - Width and precision from arguments: `{:>w$}`, `{:.*}`.
  - Types: `?`, `x`, `X`, `o`, `b`, `e`, `E`; the `#` flag (`0x` prefix,
    pretty `Debug`).
- **`Display` vs `Debug`;** implementing `Display` (`fmt::Formatter`,
  `write!`).
- **Gotcha:** no `Display` for tuples, arrays, or `Option`: use `{:?}`.
- **Gotcha:** inline arguments take identifiers only: `{x.y}` and `{f()}` are
  errors.
- **Writing to a `String` (`fmt::Write`) vs an I/O stream (`io::Write`);** see
  [Files and I/O](ch35-files-and-io.md).
