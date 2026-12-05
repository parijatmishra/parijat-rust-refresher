# Basic Operations

{{#quiz ../quizzes/ch09-04-basic-operations.toml}}

This lesson covers the built-in operators on the types from [Basic Data
Types](ch09-03-basic-data-types.md), and conversions between numeric types.
Each operator calls a trait method from `std::ops` or `std::cmp`, so your own
types can support operators too (see [Traits](ch18-traits.md)).

| Category            | Operators                          | Operands                             | Result            |
| ------------------- | ---------------------------------- | ------------------------------------ | ----------------- |
| Arithmetic          | `+ - * / %`, unary `-`             | two numbers of the same type         | that type         |
| Comparison          | `== != < > <= >=`                  | two values of the same type          | `bool`            |
| Logical             | `&& \|\| !`                        | `bool`                               | `bool`            |
| Bitwise             | `& \| ^ !`                         | integers of the same type, or `bool` | that type         |
| Shift               | `<< >>`                            | an integer, shifted by any integer   | left operand type |
| Compound assignment | `+= -= *= /= %= &= \|= ^= <<= >>=` | a place and a value                  | `()`              |
| Cast                | `expr as T`                        | primitive types                      | `T`               |

Operators that appear in later chapters: `&` and `*` on references
([References and
Borrowing](ch10-03-references-borrowing.md)), `?` ([Error
Handling](ch16-error-handling.md)), and the ranges `..` and `..=` ([Basic
Control Flow](ch09-05-basic-control-flow.md), [Iterators](ch22-iterators.md)).

## Arithmetic

Integer `/` truncates toward zero. `%` is the remainder, and takes the sign of
the left operand. For a modulo that is never negative, use `rem_euclid`:

```rust
assert_eq!(7 / 2, 3);
assert_eq!(-7 / 2, -3);                 // toward zero, not toward −∞
assert_eq!(-7 % 2, -1);                 // sign of the left operand
assert_eq!(7 % -2, 1);
assert_eq!((-7_i32).div_euclid(2), -4); // toward −∞
assert_eq!((-7_i32).rem_euclid(2), 1);  // never negative
assert_eq!(7.0 / 2.0, 3.5);
assert_eq!(7.5 % 2.0, 1.5);             // `%` works on floats too
```

The parentheses in `(-7_i32).div_euclid(2)` matter: a method call binds
tighter than unary `-` (see [Precedence](#precedence-and-associativity)).

**Both operands must have the same type.** Rust never widens or converts
implicitly, not even integer to float:

```rust,ignore
let a = 1_u8 + 1_u32;   // ERROR E0308: mismatched types
let x: i32 = 1;
let b = x + 1.0;        // ERROR E0277: cannot add `{float}` to `i32`
let y = 2.0_f64;
let c = y / 2;          // ERROR E0277: cannot divide `f64` by `{integer}`
let d = y / 2.0;        // OK
let e = x as f64 / 2.0; // OK: convert explicitly (see Numeric Conversions)
```

**No `++`, `--`, or `**`.** Use `+= 1` and the power methods:

```rust
let mut i = 0;
i += 1;                     // no `i++` or `++i`
let a = 2_i32.pow(10);      // integer base, `u32` exponent
let b = 2.0_f64.powi(10);   // float base, `i32` exponent
let c = 2.0_f64.powf(0.5);  // float base, float exponent
assert_eq!((i, a, b), (1, 1024, 1024.0));
# let _ = c;
```

Other integer operations are methods too:

```rust
assert_eq!((-5_i32).abs(), 5);
assert_eq!((-5_i32).signum(), -1);
assert_eq!(3_u8.abs_diff(10), 7);   // no overflow, even for unsigned types
assert_eq!(17_u32.isqrt(), 4);      // integer square root
assert_eq!(1000_u32.ilog10(), 3);
```

**Gotcha: no unary `-` on unsigned types.**

```rust,ignore
let x: u32 = 1;
let y = -x;             // ERROR E0600: cannot apply unary operator `-` to type `u32`
```

**Division by zero.** Integer division (`/` or `%`) by zero panics with
"attempt to divide by zero", in every build profile. If the compiler can see
it, compilation fails instead ("this operation will panic at runtime", lint
`unconditional_panic`). Float division follows IEEE 754 and does not panic:

```rust
assert_eq!(1.0 / 0.0, f64::INFINITY);
assert_eq!(-1.0 / 0.0, f64::NEG_INFINITY);
assert!((0.0_f64 / 0.0).is_nan());
```

## Integer Overflow

When an integer result does not fit in its type, the behavior depends on the
build profile (see [Profiles](ch03-cargo.md#profiles)):

| Profile                      | On overflow                                |
| ---------------------------- | ------------------------------------------ |
| `dev` (`cargo build`)        | panics: "attempt to add with overflow"     |
| `release` (`cargo build -r`) | wraps around silently, in two's complement |

The profile setting `overflow-checks` controls this. If the compiler can see
the overflow, compilation fails in every profile ("this arithmetic operation
will overflow", lint `arithmetic_overflow`). It can see through simple local
variables, such as `let x: u8 = 255; x + 1`.

```rust,should_panic
let x: u8 = std::hint::black_box(255); // `black_box` hides the value from the lint
let y = x + 1;                         // dev: panics, "attempt to add with overflow"
# let _ = y;
```

The same code in a `release` build:

```rust,ignore
let x: u8 = std::hint::black_box(255);
let y = x + 1;                         // release: 0, no panic
```

**Say what you want on overflow.** Instead of `+`, call a method whose prefix
picks the overflow behavior: `checked_add`, `wrapping_add`, `saturating_add`, or
`overflowing_add`. Each prefix also covers most other operations, such as
`checked_sub`, `wrapping_mul`, and `saturating_pow`:

| Family          | `250_u8.…_add(10)` | Use when                                 |
| --------------- | ------------------ | ---------------------------------------- |
| `checked_*`     | `None`             | overflow is an error                     |
| `wrapping_*`    | `4`                | you want wrapping: hashes, ring counters |
| `saturating_*`  | `255`              | you want to stop at `MIN` or `MAX`       |
| `overflowing_*` | `(4, true)`        | you need the wrapped value and a flag    |

```rust
assert_eq!(250_u8.checked_add(10), None);     // `None`: no value
assert_eq!(250_u8.checked_add(1), Some(251)); // `Some(v)`: the result
assert_eq!(250_u8.wrapping_add(10), 4);
assert_eq!(250_u8.saturating_add(10), 255);
assert_eq!(250_u8.overflowing_add(10), (4, true));
```

`checked_*` returns an `Option`: `Some(v)` or `None` (see
[Enums](ch12-enums.md)).

For many operations, wrap the values in `Wrapping<T>` or `Saturating<T>`. Every
operator on the wrapper then wraps or saturates. The `.0` field is the plain
value:

```rust
use std::num::{Saturating, Wrapping};

let w = Wrapping(250_u8) + Wrapping(10);
let s = Saturating(250_u8) + Saturating(10);
assert_eq!((w.0, s.0), (4, 255));
```

Gotchas:

- **`MIN / -1` panics in every profile.** `i32::MIN / -1` and `i32::MIN % -1`
  would be 2³¹, which does not fit, and they panic even in `release`.
- **`i32::MIN.abs()` overflows.** It panics in `dev` and returns `i32::MIN` in
  `release`. `i32::MIN.unsigned_abs()` returns the `u32` value 2³¹.
- **Shifts by at least the bit width.** `x << n` overflows if `n` is at least
  the number of bits. It panics in `dev`. In `release`, `n` is reduced modulo
  the bit width, so `1_u32 << 33` is `2`.
- **Unsigned subtraction.** `v.len() - 1` panics in `dev` when `v` is empty.
  Use `checked_sub`, `saturating_sub`, or `abs_diff`.

## Floats

```rust
assert!(0.1 + 0.2 != 0.3);                    // binary floats are inexact
assert!((0.1_f64 + 0.2 - 0.3).abs() < 1e-9);  // compare with a tolerance
assert!(f64::NAN != f64::NAN);                // NaN equals nothing, even itself (warning)
assert!(f64::NAN.is_nan());                   // test with `is_nan`
assert!(-0.0 == 0.0);                         // they are equal
```

**Floats have no total order.** NaN is neither less than, greater than, nor
equal to any value. So floats implement only `PartialOrd`, not `Ord`, and
anything that requires `Ord` rejects them. `total_cmp` defines a total order:
`-0.0` sorts before `0.0`, and NaNs sort at the ends:

```rust
let mut v = [3.0, 1.0, 2.0];
// v.sort();                    // ERROR E0277: the trait bound `{float}: Ord` is not satisfied
v.sort_by(f64::total_cmp);
assert_eq!(v, [1.0, 2.0, 3.0]);
assert_eq!(f64::NAN.max(1.0), 1.0); // `min` and `max` ignore NaN
```

Common float methods:

| Methods                                       | Note                                                |
| --------------------------------------------- | --------------------------------------------------- |
| `abs`, `signum`, `min`, `max`, `clamp`        |                                                     |
| `floor`, `ceil`, `trunc`, `round`             | `round` rounds halves away from zero: `2.5` → `3.0` |
| `sqrt`, `powi`, `powf`, `exp`, `ln`, `sin`, … | see the [`f64` docs][f64-docs]                      |
| `mul_add`                                     | `a * b + c` with one rounding: more accurate        |
| `is_nan`, `is_finite`, `is_infinite`          |                                                     |

[f64-docs]: <https://doc.rust-lang.org/std/primitive.f64.html>

## Comparison

`==`, `!=`, `<`, `>`, `<=`, and `>=` return a `bool`. Both operands must have
the same type. Characters compare by code point, strings byte by byte, and
tuples and arrays element by element (lexicographically):

```rust
assert!('a' < 'b');
assert!("apple" < "banana");
assert!("Z" < "a");                 // uppercase ASCII sorts before lowercase
assert!((1, 9) < (2, 0));           // first elements decide
assert!([1, 2, 3] < [1, 3, 0]);     // arrays must have the same length
assert_eq!(5.min(3), 3);
assert_eq!(15.clamp(0, 10), 10);
```

`min`, `max`, and `clamp` come from the `Ord` trait, so unlike `pow` they work
on an unsuffixed literal.

```rust,ignore
let a = 1_u8 < 2_u32;   // ERROR E0308: mismatched types
let b = 1 < x < 3;      // ERROR: comparison operators cannot be chained
let c = 1 < x && x < 3; // OK
```

## Logical Operators

`&&`, `||`, and `!` take `bool` operands only: an integer is not a condition
(see [Booleans](ch09-03-basic-data-types.md#booleans)). `&&` and `||`
*short-circuit*: they evaluate the right operand only if it can change the
result:

```rust
fn positive_at(v: [i32; 3], i: usize) -> bool {
    i < v.len() && v[i] > 0     // `v[i]` runs only if `i` is in bounds
}
assert!(positive_at([1, 2, 3], 0));
assert!(!positive_at([1, 2, 3], 7)); // no panic
```

On `bool`, the bitwise operators also work: `&` and `|` evaluate both
operands, and `^` is XOR (as is `!=`):

```rust
assert_eq!(true ^ true, false);
assert_eq!(true & false, false); // both operands are always evaluated
```

## Bitwise and Shift Operators

```rust
let a = 0b1100_u8;
let b = 0b1010_u8;
assert_eq!(a & b, 0b1000);
assert_eq!(a | b, 0b1110);
assert_eq!(a ^ b, 0b0110);
assert_eq!(!a, 0b1111_0011);        // `!` is bitwise NOT on integers
assert_eq!(1_u8 << 3, 8);
assert_eq!(0x80_u8 >> 1, 0x40);     // unsigned: logical shift, fills with 0
assert_eq!(-8_i32 >> 1, -4);        // signed: arithmetic shift, copies the sign bit
assert_eq!(1_u64 << 3_u8, 8);       // the shift amount may have any integer type
```

**Gotcha: no `~`.** Write `!x`; `~x` fails with "`~` cannot be used as a unary
operator".

Shifts are the only binary operators that accept operands of different types.
For overflowing shifts, see [Integer Overflow](#integer-overflow).

Common bit methods:

```rust
assert_eq!(0b1011_u8.count_ones(), 3);
assert_eq!(1_u32.leading_zeros(), 31);
assert_eq!(8_u32.trailing_zeros(), 3);
assert_eq!(0b1000_0001_u8.rotate_left(1), 0b0000_0011);
assert!(64_u32.is_power_of_two());  // unsigned types only
```

## Compound Assignment

`x op= y` is `x = x op y`, evaluated once. It exists for every arithmetic,
bitwise, and shift operator, but not for `&&` or `||`. Like `=`, it needs a
place on the left and has type `()` (see [Bindings, Constants, and
Statics](ch09-02-bindings-constants-statics.md)). The operand rules are those
of the operator:

```rust
let mut n: u64 = 5;
n += 1;
n <<= 2_u8;             // shifts: any integer type on the right
n %= 7;
assert_eq!(n, 3);
// n += 1_u32;          // ERROR E0308: mismatched types
```

## Numeric Conversions

| Tool                | If the value does not fit                    | Example                 | Use for                                        |
| ------------------- | -------------------------------------------- | ----------------------- | ---------------------------------------------- |
| `From`/`Into`       | not possible: exists only for lossless pairs | `u32::from(5_u8)`       | widening                                       |
| `TryFrom`/`TryInto` | returns an error                             | `u8::try_from(300_i32)` | narrowing, with a check                        |
| `as`                | silently truncates, wraps, or saturates      | `300_i32 as u8` is `44` | float ↔ int, or when you want the lossy result |

Prefer `From` for widening: if a later change makes the conversion lossy, the
code stops compiling, while `as` silently starts truncating.

### `as`

`as` converts between primitive types. It never fails:

| From → to                  | Rule                                       | Examples                                               |
| -------------------------- | ------------------------------------------ | ------------------------------------------------------ |
| int → wider int            | sign-extends signed, zero-extends unsigned | `-1_i8 as i32` is `-1`; `255_u8 as i32` is `255`       |
| int → narrower int         | keeps the low bits                         | `300_i32 as u8` is `44`                                |
| int → int, other sign      | reinterprets the bits                      | `-1_i32 as u32` is `u32::MAX`; `200_u8 as i8` is `-56` |
| float → int                | rounds toward zero, saturates; NaN → `0`   | `-3.9 as i32` is `-3`; `300.0 as u8` is `255`          |
| int → float, `f64` → `f32` | rounds to the nearest value                | `16_777_217_i32 as f32` is `16_777_216.0`              |
| `bool` → int               | `false` → `0`, `true` → `1`                | `true as i32` is `1`                                   |
| `char` → int               | the code point, truncated                  | `'A' as u32` is `65`; `'é' as u8` is `233`             |
| `u8` → `char`              | the code point                             | `65_u8 as char` is `'A'`                               |

When both size and sign change, the source type decides: `-1_i8 as u32`
sign-extends first, giving `u32::MAX`.

```rust
assert_eq!(300_i32 as u8, 44);
assert_eq!(-1_i32 as u32, u32::MAX);
assert_eq!(-3.9_f64 as i32, -3);
assert_eq!(300.0_f64 as u8, 255);
assert_eq!(f64::NAN as i32, 0);
assert_eq!('é' as u8, 233);           // U+00E9, truncated to 8 bits
```

Gotchas:

```rust,ignore
let a = 65_u32 as char;   // ERROR E0604: only `u8` can be cast as `char`, not `u32`
let b = 1 as bool;        // ERROR E0054: cannot cast `i32` as `bool`; write `x != 0`
let c = -1 as u32;        // ERROR E0600: the cast makes the literal a `u32`
let d = 300 as u8;        // ERROR: literal out of range for `u8`, same reason
let e = -1_i32 as u32;    // OK: a suffix fixes the literal's type
let f = x as usize < y;   // ERROR: `<` is interpreted as a start of generic arguments
let g = (x as usize) < y; // OK
```

### `From` and `Into`

`T::from(x)` exists only if every value of the source type fits exactly in `T`,
on every platform. `x.into()` is the same conversion, written from the source
side; it needs the target type from context:

```rust
let a = u32::from(5_u8);
let b = i64::from(-1_i32);
let c = f64::from(1_i32);       // every `i32` fits exactly in an `f64`
let d = u32::from('A');         // 65
let e = char::from(65_u8);      // 'A'
let f = i32::from(true);        // 1
let g: u64 = 5_u8.into();       // target type from the annotation
assert_eq!((a, b, c, d, e, f, g), (5, -1, 1.0, 65, 'A', 1, 5));
```

Missing pairs fail with E0277 (`the trait bound … is not satisfied`):

```rust,ignore
let a = f32::from(1_i32);       // ERROR: large `i32` values do not fit exactly in `f32`
let b = i32::from(1.0_f32);     // ERROR: no float → int `From` at all; use `as`
let c = usize::from(1_u32);     // ERROR: `usize` may be 16 bits
let d = u64::from(1_usize);     // ERROR: `usize` may be 128 bits
```

### `TryFrom` and `TryInto`

`T::try_from(x)` and `x.try_into()` check the range. They return a `Result`:
`Ok(value)`, or `Err(error)` if the value does not fit (see [Error
Handling](ch16-error-handling.md)):

```rust
assert_eq!(u8::try_from(200_i32), Ok(200));
assert!(u8::try_from(300_i32).is_err());
assert!(u8::try_from(-1_i32).is_err());
let n: u8 = 200_i32.try_into().unwrap();   // `unwrap` panics on `Err`
let len: u32 = [1, 2, 3].len().try_into().unwrap(); // `usize` → `u32`
# let _ = (n, len);
```

### `char` Conversions

Only some `u32` values are valid `char`s (see
[Characters](ch09-03-basic-data-types.md#characters)), so the conversions
from `u32` return an `Option`:

```rust
assert_eq!(char::from_u32(0x41), Some('A'));
assert_eq!(char::from_u32(0xD800), None);    // a surrogate
assert_eq!(char::from_digit(7, 10), Some('7'));
assert_eq!('7'.to_digit(10), Some(7));
assert_eq!('z'.to_digit(10), None);
assert_eq!('f'.to_digit(16), Some(15));
```

## Precedence and Associativity

From highest to lowest:

| Operators                                                  | Associativity        |
| ---------------------------------------------------------- | -------------------- |
| Method call `a.f()`, field `a.b`, call `f()`, index `a[i]` | left to right        |
| `?`                                                        |                      |
| Unary `-`, `!`, `*`, `&`, `&mut`                           |                      |
| `as`                                                       | left to right        |
| `*`, `/`, `%`                                              | left to right        |
| `+`, `-`                                                   | left to right        |
| `<<`, `>>`                                                 | left to right        |
| `&`                                                        | left to right        |
| `^`                                                        | left to right        |
| `\|`                                                       | left to right        |
| `==`, `!=`, `<`, `>`, `<=`, `>=`                           | requires parentheses |
| `&&`                                                       | left to right        |
| `\|\|`                                                     | left to right        |
| `..`, `..=`                                                | requires parentheses |
| `=`, `+=`, `-=`, …                                         | right to left        |
| `return`, `break`, closures                                |                      |

*Requires parentheses* means that `a < b < c` and `a..b..c` do not compile.

Gotchas, especially for C programmers:

```rust
let n = 4;
assert!(n & 1 == 0);                  // `(n & 1) == 0`; in C, `n & (1 == 0)`
assert_eq!(1 << 2 + 1, 8);            // `1 << (2 + 1)`
assert_eq!(-2_i32.pow(2), -4);        // `-(2_i32.pow(2))`
assert_eq!((-2_i32).pow(2), 4);
assert_eq!(-1_i32 as u32, u32::MAX);  // `(-1_i32) as u32`
assert_eq!(7 as f64 / 2.0, 3.5);      // `(7 as f64) / 2.0`
```
