# Basic Data Types

{{#quiz ../quizzes/ch09-03-basic-data-types.toml}}

This lesson covers the built-in types and how to write their literals.
Operations on them (arithmetic, comparison, `as` casts, overflow) are in
[Basic Operations](ch09-04-basic-operations.md).

| Kind    | Types                                          | Literals                             | Default type  |
| ------- | ---------------------------------------------- | ------------------------------------ | ------------- |
| Boolean | `bool`                                         | `true`, `false`                      |               |
| Integer | `i8` … `i128`, `isize`, `u8` … `u128`, `usize` | `42`, `0xFF`, `1_000`, `5u8`, `b'a'` | `i32`         |
| Float   | `f32`, `f64`                                   | `1.0`, `1.`, `1e3`, `2.5f32`         | `f64`         |
| Char    | `char`                                         | `'a'`, `'\n'`, `'\u{1F600}'`         |               |
| String  | `&str`, `&[u8; N]`, `&CStr`                    | `"hi"`, `r"C:\x"`, `b"hi"`, `c"hi"`  | set by prefix |
| Tuple   | `(T, U, …)`, `()`                              | `(1, "a")`, `(5,)`, `()`             |               |
| Array   | `[T; N]`                                       | `[1, 2, 3]`, `[0; 5]`                |               |

*Default type* is the type a literal gets when nothing else fixes it.

Slices (`&[T]`, `&str`) are references into arrays and strings; see
[Vec](ch14-vec.md), [String](ch15-string.md), and [Dynamically Sized
Types](ch27-dynamically-sized-types.md).

## Booleans

`bool` has two values, `true` and `false`, and is 1 byte. Integers do not
convert to `bool` implicitly:

```rust
let ok = true;
let done: bool = false;
// if 1 { }            // ERROR E0308: expected `bool`, found integer
# let _ = (ok, done);
```

## Integers

| Size          | Signed  | Unsigned | Range of the signed type |
| ------------- | ------- | -------- | ------------------------ |
| 8 bits        | `i8`    | `u8`     | `-128..=127`             |
| 16 bits       | `i16`   | `u16`    | `-32_768..=32_767`       |
| 32 bits       | `i32`   | `u32`    | about ±2.1 × 10⁹         |
| 64 bits       | `i64`   | `u64`    | about ±9.2 × 10¹⁸        |
| 128 bits      | `i128`  | `u128`   | about ±1.7 × 10³⁸        |
| pointer width | `isize` | `usize`  | platform-dependent       |

An unsigned type of n bits holds `0` to 2ⁿ − 1. All integer types export their
bounds as constants, such as `i32::MIN` and `u8::MAX`.

Use `usize` for lengths and indexes: `len()` returns it and indexing requires
it.

**Literal syntax.** Write a number in one of four bases, add `_` anywhere after
the first digit as a separator, and add an optional type suffix (with or
without a `_` before it):

```rust
let dec = 1_000_000;     // decimal
let hex = 0xFF;          // hexadecimal: 255
let oct = 0o777;         // octal: 511
let bin = 0b1111_0000;   // binary: 240
let byte = b'a';         // byte literal: a `u8`, 97 (ASCII only)
let a = 5u8;             // suffix sets the type
let b = 5_u8;            // same; `_` often makes the suffix easier to read
let big = 1_000_i64;
# let _ = (dec, hex, oct, bin, byte, a, b, big);
```

**Gotcha: no C-style octal.** A leading `0` is ignored: `010` is ten, not
eight. Write octal as `0o10`.

**Inference.** An unsuffixed literal has a pending type `{integer}`, which is
fixed by how the value is used. If nothing fixes it, it becomes `i32`:

```rust
let x = 5;          // `{integer}` for now...
let y: u8 = x;      // ...this use makes `x` a `u8`
let z = 7;          // never constrained: `i32`
# let _ = (y, z);
```

A typed value never converts implicitly. Use `as`, `From`, or `TryFrom` (see
[Basic Operations](ch09-04-basic-operations.md)):

```rust,ignore
let a: i32 = 5u8;       // ERROR E0308: mismatched types
```

**Out-of-range literals are errors** (lint `overflowing_literals`, which
denies by default), including hex literals with a signed suffix:

```rust,ignore
let a: u8 = 256;        // ERROR: literal out of range for `u8`
let b = 0xFF_i8;        // ERROR: literal out of range for `i8`
let c = -128i8;         // OK
```

**Gotcha: `-` is not part of the literal.** `-128i8` is unary `-` applied to
`128i8`, and the lint allows that case. A method call binds tighter than unary
`-`, so `-5i32.pow(2)` is `-(5i32.pow(2))`, which is `-25`. For precedence, see
[Basic Operations](ch09-04-basic-operations.md).

**Gotcha: calling a method on an unsuffixed literal.** The compiler needs a
concrete type to find the method:

```rust,ignore
let a = 2.pow(10);      // ERROR E0689: can't call method `pow` on ambiguous numeric type `{integer}`
let b = 2_i32.pow(10);  // OK
let c: i32 = 2;
let d = c.pow(10);      // OK
```

## Floats

`f32` and `f64` are IEEE 754 binary floats of single and double precision.
An unconstrained float literal is `f64`. (`f16` and `f128` exist, but are
unstable.)

```rust
let a = 1.0;          // f64
let b = 1.;           // f64: no digit is needed after the `.`
let c = 1e3;          // f64: 1000.0; an exponent makes it a float
let d = 2.5e-3_f32;   // f32
let e = 1f32;         // f32: a float suffix makes an integer-looking literal a float
let f = 1_000.5;
# let _ = (a, b, c, d, e, f);
```

Special values are associated constants, not literals: `f64::NAN`,
`f64::INFINITY`, `f64::NEG_INFINITY`, `f64::MAX`, `f64::EPSILON`.

Gotchas:

```rust,ignore
let a = .5;             // ERROR: float literals must have an integer part
let b = 1.e3;           // ERROR E0610: reads as field `e3` of integer `1`
let c = 0x1.8;          // ERROR: hexadecimal float literal is not supported
let d = 0x1f32;         // OK, but an i32 (7986): `f32` is hex digits here
let e = 1.max(2);       // OK, but an integer method: `1.` is not taken as a float here
let f = 1.0_f64.max(2.0); // float method
```

## Characters

`char` is a *Unicode scalar value*: any code point except the surrogates
`U+D800`–`U+DFFF`. It is always 4 bytes. It is not a byte; the ASCII byte
literal `b'a'` is a `u8` (see [Integers](#integers)).

```rust
let a = 'a';
let e = 'é';            // any Unicode scalar value, written directly
let smile = '\u{1F600}'; // 😀: 1 to 6 hex digits
let cap_a = '\x41';     // 'A': `\x` is limited to 00–7F in a `char`
let quote = '\'';
let dq = '"';           // `"` needs no escape here
assert_eq!(size_of::<char>(), 4);
# let _ = (a, e, smile, cap_a, quote, dq);
```

Gotchas:

```rust,ignore
let a = 'ab';           // ERROR: character literal may only contain one codepoint
let b = '\u{D800}';     // ERROR: invalid unicode character escape (a surrogate)
let c = '\x80';         // ERROR: out of range hex escape
let d = "a";            // OK, but a `&str`, not a `char`
```

Some characters that look like one character are several code points, such
as `é` written as `e` plus a combining accent (`U+0301`). Such a character
cannot be written as a `char` literal.

## String Literals

| Literal          | Type               | Contents                                       |
| ---------------- | ------------------ | ---------------------------------------------- |
| `"…"`            | `&'static str`     | UTF-8 text, with escapes                       |
| `r"…"`, `r#"…"#` | `&'static str`     | UTF-8 text, no escapes                         |
| `b"…"`           | `&'static [u8; N]` | ASCII and `\x` escapes, as bytes               |
| `br"…"`          | `&'static [u8; N]` | ASCII bytes, no escapes                        |
| `c"…"`           | `&'static CStr`    | NUL-terminated bytes for C FFI; no `\0` inside |
| `cr"…"`          | `&'static CStr`    | as `c"…"`, no escapes                          |

All literals are stored in the binary, hence `'static`. For the growable
`String`, and for `&str` operations, see [String](ch15-string.md).

**Escapes** allowed in each kind of literal (raw literals allow none):

| Escape                        | `'…'`, `"…"` | `b'…'`, `b"…"` | `c"…"`         |
| ----------------------------- | ------------ | -------------- | -------------- |
| `\n` `\r` `\t` `\\` `\'` `\"` | yes          | yes            | yes            |
| `\0`                          | yes          | yes            | no             |
| `\x41`                        | `00`–`7F`    | `00`–`FF`      | `01`–`FF`      |
| `\u{e9}`                      | yes          | no             | yes (as UTF-8) |

In the string forms (`"…"`, `b"…"`, `c"…"`), a `\` at the end of a line skips
the newline and the next line's leading whitespace.

```rust
let s = "tab:\there, quote: \", unicode: \u{e9}";
let multi = "line one
line two";                     // the newline is part of the string
let joined = "one, \
              two";            // `\` + newline: "one, two"
assert_eq!(joined, "one, two");
# let _ = (s, multi);
```

**Raw strings** turn escapes off. To put `"` in a raw string, add `#`s: the
string ends at a `"` followed by the same number of `#`s:

```rust
let path = r"C:\temp\new";             // backslashes are literal
let json = r#"{"name": "rust"}"#;       // contains `"`
let both = r##"a "# b"##;               // contains `"#`
assert_eq!(path, "C:\\temp\\new");
# let _ = (json, both);
```

**Byte and C strings.**

```rust
use std::ffi::CStr;

let bytes = b"GET \xFF";             // &[u8; 5]: an array reference, not a slice
assert_eq!(bytes, &[71, 69, 84, 32, 255]);
let c: &CStr = c"hello";             // a NUL byte is appended
assert_eq!(c.to_bytes_with_nul(), b"hello\0");
```

Gotchas:

```rust,ignore
let a = b"é";           // ERROR: non-ASCII character in byte string literal
let b = c"a\0b";        // ERROR: null characters in C string literals are not supported
let c = 'hello';        // ERROR: character literal may only contain one codepoint
```

## Tuples

A tuple groups a fixed number of values, which may have different types. The
type is written like the value:

```rust
let t: (i32, &str, f64) = (1, "a", 2.0);
let one = (5,);          // a 1-tuple needs the trailing comma...
let not_tuple = (5);     // ...this is just `5` in parentheses (warning: unnecessary parentheses)
let nested = ((1, 2), 3);
assert_eq!(t.0, 1);      // fields by position: `.0`, `.1`, …
assert_eq!(nested.0.1, 2);
# let _ = (one, not_tuple);
```

**Unit.** The empty tuple `()` is both a type and its only value, and has size
0. Expressions with no useful value have type `()` (see [Statements and
Expressions](ch09-01-statements-expressions.md)).

```rust
let u: () = ();
assert_eq!(size_of::<()>(), 0);
# let _ = u;
```

**Gotcha: most standard traits stop at 12 elements.** `Debug`, `PartialEq`,
`Ord`, `Hash`, `Default`, and others are implemented only for tuples of up to
12 elements (`Clone` and `Copy` work for any length). `println!("{:?}", t)` fails with E0277 for a 13-tuple. Use a struct
instead (see [Structs](ch11-structs.md)).

The index after `.` must be a literal: there is no `t[i]` or `t.i`. To unpack
a tuple, use a pattern: `let (x, y) = t;` (see [Patterns](ch13-patterns.md)).

## Arrays

An array `[T; N]` holds exactly `N` values of one type `T`, stored inline (on
the stack, for a local). The length `N` is part of the type, so `[i32; 3]` and
`[i32; 4]` are different types. `N` must be a compile-time `usize` constant: a
literal, a `const`, or a const generic parameter.

```rust
const N: usize = 4;

let a = [1, 2, 3];               // [i32; 3]: list form
let b: [u8; 3] = [1, 2, 3,];     // trailing comma allowed
let zeros = [0; N];              // [i32; 4]: repeat form `[value; length]`
let grid = [[0.0; 3]; 2];        // [[f64; 3]; 2]: 2 rows of 3
let empty: [i32; 0] = [];        // an empty array needs its type spelled out
assert_eq!(a[0], 1);             // index type is `usize`; starts at 0
assert_eq!(grid[1][2], 0.0);
# let _ = (b, zeros, empty);
```

**Repeat operand.** `[x; N]` copies `x` `N` times, so `x` must be `Copy`, or
a constant (a `const` item or a `const { … }` block):

```rust
// let names = [String::new(); 3];        // ERROR E0277: `String: Copy` is not satisfied
let names = [const { String::new() }; 3]; // OK: evaluated once per element
assert_eq!(names.len(), 3);
```

**Out-of-bounds indexing** panics at run time. If the compiler can see the
index is out of bounds, compilation fails instead (lint `unconditional_panic`):

```rust,ignore
let a = [1, 2, 3];
let x = a[5];           // ERROR: this operation will panic at runtime
```

```rust,should_panic
let a = [1, 2, 3];
let i = a.len() + 2;    // not a constant the lint can see
let x = a[i];           // panics: index out of bounds: the len is 3 but the index is 5
# let _ = x;
```

An array is a value, not a pointer: `let b = a;` copies the whole array if `T`
is `Copy`, and moves it otherwise (see [Ownership](ch10-memory-management.md)). For a
size known only at run time, use a `Vec` (see [Vec](ch14-vec.md)). To view
part of an array, use a slice such as `&a[1..]` (see [Dynamically Sized
Types](ch27-dynamically-sized-types.md)).
