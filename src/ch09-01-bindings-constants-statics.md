# Bindings, Constants, and Statics

{{#quiz ../quizzes/ch09-01-variables-constants-statics.toml}}

Rust has three ways to give a value a name. The choice depends on two questions:
does the name refer to a *place* in memory, and how long does it live?

| Declaration        | The name refers to          | Allowed in      | Type     | Initializer               | Mutable               |
| ------------------ | --------------------------- | --------------- | -------- | ------------------------- | --------------------- |
| `let x = …;`       | a local place (a variable)  | function bodies | inferred | any expression, run time  | `let mut`             |
| `const X: T = …;`  | a value, with no place      | anywhere        | required | evaluated at compile time | never                 |
| `static X: T = …;` | one place for the whole run | anywhere        | required | evaluated at compile time | `static mut` (unsafe) |

All three are immutable unless you say otherwise. Choose:

- `let` for anything local. This is almost every name you write.
- `const` for named constants: magic numbers, array lengths, values matched in
  patterns. Use it by default for module-level names.
- `static` only when you need *one shared address*, usually global state.

Naming: `snake_case` for variables, `SCREAMING_SNAKE_CASE` for `const` and
`static`. The compiler warns otherwise.

## Bindings: `let`

`let` *binds* a name to a value. It creates a variable: a named slot, usually on
the stack. The left side is a pattern, so one `let` can bind several names.

```rust
let x = 5;               // type inferred: i32
let y: u8 = 5;           // type annotated
let (a, mut b) = (1, 2); // a pattern; `mut` applies to each name separately
b += a;
let z;                   // declared now...
if y > 3 { z = "big" } else { z = "small" } // ...assigned once on every path
// x = 6;                // ERROR E0384: cannot assign twice to immutable variable
# let _ = (x, z);
```

`let mut` allows a new value, but not a new type:

```rust
let mut count = 0;
count += 1;
// count = "one";        // ERROR E0308: mismatched types
# let _ = count;
```

**Shadowing.** A later `let` with the same name creates a *new* variable. It hides
the old one and does not change it. Use it to change the type, or to make a
variable immutable once setup is done:

```rust
let input = " 42 ";
let input = input.trim();                // &str
let input: i32 = input.parse().unwrap(); // i32: `mut` cannot change the type

let mut v = Vec::new();
v.push(input);
let v = v;                               // immutable from here on
# let _ = v;
```

Shadowing is not assignment. The old variable still exists, and a shadow inside
a block ends at the closing brace:

```rust
let x = 1;
let r = &x;
let x = 2;           // a new variable; the old `x` is still alive
assert_eq!(*r, 1);
{
    let x = 3;       // shadows only inside this block
    assert_eq!(x, 3);
}
assert_eq!(x, 2);
```

`let` is allowed only in a function: at module level, use `const` or `static`.

## Constants: `const`

A `const` names a value computed at compile time. It has no fixed address: the
compiler pastes the value in wherever the name is used, like a typed, scoped
`#define`. Use it wherever the compiler needs a value at compile time:

```rust
const SECONDS_PER_DAY: u32 = 24 * 60 * 60; // evaluated at compile time
const BUF_LEN: usize = 4096;

fn main() {
    let buf = [0u8; BUF_LEN];   // array lengths must be known at compile time
    // let n = 4096;
    // let buf = [0u8; n];      // ERROR E0435: `n` is a run-time value
    # let _ = (buf, SECONDS_PER_DAY);
}
```

Gotchas:

```rust,ignore
const N = 5;                      // ERROR: missing type for `const` item
const NAME: &str = "rust";        // OK
const NAME: String = String::from("rust"); // ERROR E0015: not a `const fn`
const X: u8 = 255 + 1;            // ERROR E0080: overflow found at compile time
```

## Statics: `static`

A `static` names *one* place in memory that lives for the whole program. As with
`const`, the type is required and the initializer must be computable at compile
time. Unlike `const`, every use refers to the same address:

```rust
static PRIMES: [u32; 5] = [2, 3, 5, 7, 11];

fn main() {
    let p: &'static [u32; 5] = &PRIMES; // valid for the whole program
    assert!(std::ptr::eq(p, &PRIMES));  // same address every time
}
```

A `static` can be used from any thread, so its type must be safe to share
(`Sync`): `static C: Cell<u32> = Cell::new(0);` fails with E0277.

**Changing a global.** Prefer a non-`mut` `static` of a type that can be changed
safely through a shared reference, such as an atomic or a `Mutex`:

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT_ID: AtomicU32 = AtomicU32::new(0);

fn next_id() -> u32 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

fn main() {
    assert_eq!(next_id(), 0);
    assert_eq!(next_id(), 1);
}
```

## Mutable Statics: `statuc mut`

`static mut` makes the static itself mutable. Every read and write needs
`unsafe`, because the compiler cannot rule out a data race. Since edition
2024, creating any reference to a `static mut` is a compile error; since
`println!` takes references, you can't safely `println!` a `static mut`.
>
```rust
static mut HITS: u32 = 0;
unsafe { HITS += 1; }         // OK: no reference taken
let n = unsafe { HITS };      // OK: copies the value out
// unsafe { println!("{HITS}"); } // ERROR: shared reference to mutable static
assert_eq!(n, 1);
```

## `const` vs `static`

**Gotcha:** a `const` is copied into each use, so writing to it changes a
temporary copy. The code compiles with only a warning. A `static mut` refers to
a *fixed* place, so writing to it modifies the value at that place.

```rust
const C: [i32; 2] = [0, 0];
static mut S: [i32; 2] = [0, 0];

C[0] = 1;                       // writes to a temporary copy, discarded
unsafe { S[0] = 1; }            // writes to the one place
assert_eq!(C[0], 0);            // a fresh copy: still 0
assert_eq!(unsafe { S[0] }, 1);
```

The same happens with a `const` atomic: every use is a fresh counter at 0.
