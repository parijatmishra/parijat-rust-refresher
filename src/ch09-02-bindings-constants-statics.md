# Bindings, Constants, and Statics

{{#quiz ../quizzes/ch09-02-bindings-constants-statics.toml}}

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

**Binding is not assignment.** `let` creates a variable. Assignment (`=`)
stores a new value in an existing place, and is an expression of type `()`. So
C-style chaining compiles if `y` already exists, but binds `x` to `()`:

```rust
let y;
let x = y = 2;     // `y = 2` is an assignment expression of type `()`
assert_eq!(y, 2);
assert_eq!(x, ()); // not 2
```

`let` is a statement, not an expression: it has no value, so it cannot be used
where a value is expected (see [Statements and
Expressions](ch09-01-statements-expressions.md)):

```rust,ignore
let a = (let b = 1); // ERROR: expected expression, found `let` statement
```

`let` is allowed only in a function: at module level, use `const` or `static`.

## Scope and Shadowing

A name's *scope* is the region of code where the name can be used. Scopes are
lexical: each block opens one, and the names declared in it end at its closing
`}`. Blocks include a bare `{ … }`, a function body, each `if`/`else` branch, a
loop body, a `match` arm, an `unsafe { … }` block, and a labeled block.

| Name         | Declared by                              | Visible in                                               |
| ------------ | ---------------------------------------- | -------------------------------------------------------- |
| Variable     | `let`                                    | from *after* the `let` statement to the end of its block |
| Parameter    | `fn f(x: T)`                             | the whole function body                                  |
| Pattern name | a `match` arm, a `for` loop              | that arm or loop body                                    |
| Item         | `fn`, `const`, `static`, `struct`, `use` | the whole enclosing block or module, even before it      |

For `if let` and `while let`, see [Patterns](ch13-patterns.md).

```rust
let a = 1;
// let c = d;          // ERROR E0425: `d` is not declared yet
let d = 0;
{
    let b = a + 1;      // names from outer blocks are visible inside
    assert!(b < LIMIT); // LIMIT visible before its declaration...
    const LIMIT: i32 = 10; // ...but only inside this block
}                       // `b` and `LIMIT` end here
// assert_eq!(b, 2);    // ERROR E0425: cannot find value `b` in this scope
```

A nested `fn` is an item, not a closure: it can use items in scope, but not the
local variables of the enclosing function (see [Functions Are
Items](ch09-06-basic-functions.md#functions-are-items)).

**Shadowing.** A later `let` with the same name creates a *new* variable. It
hides the old one and does not change it. The new name is in scope only after
its `let`, so in `let x = x + 1;` the right side reads the old `x`. Use
shadowing to change the type, or to make a variable immutable once setup is
done:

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

**Drop at end of scope.** At the closing `}`, the block's variables are dropped
in *reverse* order of declaration, including shadowed ones. A variable whose
value was moved out is not dropped (see [Memory and
Ownership](ch10-01-ownership-memory.md)). For temporaries and `let _`, see
[Places, Values, and Temporaries](#places-values-and-temporaries). Here `impl
Drop` runs code when a value is dropped (see [Traits](ch18-traits.md)):

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0) }
}

fn main() {
    let _a = Noisy("a");
    let x = Noisy("x1");
    let x = Noisy("x2");  // shadows: "x1" is hidden, not dropped
    {
        let _c = Noisy("c");
    }                      // prints "drop c"
    println!("{}", x.0);   // prints "x2"
}                          // prints "drop x2", "drop x1", "drop a"
```

**Gotcha: a borrow can end before its scope does.** The borrow checker tracks
the last *use* of a reference, not the end of its scope:

```rust
let mut s = String::from("a");
let r = &s;
assert_eq!(r, "a"); // last use of `r`: the borrow ends here
s.push('b');        // OK, although `r` is still in scope
// assert_eq!(r, "a"); // with this use, `s.push` is ERROR E0502
assert_eq!(s, "ab");
```

For how long references may live, see [Lifetimes](ch19-lifetimes.md).

## Places, Values, and Temporaries

A *place expression* names a memory location:

- Variables, like `a`.
- Dereferences of places, like `*a`.
- Array accesses of places, like `a[0]`.
- Fields of places, like `a.0` for tuples or `a.field` for structs (discussed next chapter).
- Any combination of the above, like `*((*a)[0].1)`.

Every other expression is a *value expression*.

The left side of `=` must be a place. When a place is needed but a value
expression is given, Rust creates a *temporary*: an unnamed place that holds the
value. A temporary normally lives until the end of the statement that creates
it:

```rust
let len = String::from("abc").len(); // the temporary `String` is dropped at `;`
assert_eq!(len, 3);
```

**Discarding with `_`.** `let _ = expr;` binds nothing. If `expr` is a
variable, nothing happens: it is not moved or dropped. If `expr` creates a new
value, such as `m.lock()`, the value is dropped at the end of the statement.
`let _guard = m.lock();` binds it, so it lives until the end of the scope. This
matters for values whose drop does something, such as a `Mutex` guard.

**Temporaries in tail expressions (edition 2024).** A block's *tail
expression*, its final expression with no `;` (see [Statements and
Expressions](ch09-01-statements-expressions.md)), is not inside a statement of
that block, so the rule depends on the edition:

- **Edition 2021 and earlier:** temporaries in the tail expression live until
  the end of the statement *enclosing the block*. They are dropped *after* the
  block's local variables.
- **Edition 2024:** temporaries in the tail expression are dropped *before* the
  block's local variables.

The old rule rejected code like this, because the temporary `Ref` returned by
`borrow()` outlived `c`, which it borrows:

```rust
use std::cell::RefCell;

fn len() -> usize {
    let c = RefCell::new(String::from("abc"));
    c.borrow().len() // 2021: ERROR E0597, `c` does not live long enough
}                    // 2024: the `Ref` is dropped first, then `c`
# assert_eq!(len(), 3);
```

The change also moves drop order at run time. For example, a `Mutex` guard
created in a tail expression is now released before the block's locals are
dropped, not after.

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

## Mutable Statics: `static mut`

`static mut` makes the static itself mutable. Every read and write needs
`unsafe`, because the compiler cannot rule out a data race. Since edition
2024, creating any reference to a `static mut` is a compile error; since
`println!` takes references, you can't safely `println!` a `static mut`.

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
