# Basic Functions

{{#quiz ../quizzes/ch09-06-basic-functions.toml}}

A function is an item declared with `fn`. Its body is a block, whose tail
expression is the return value (see [Block
Expressions](ch09-01-statements-expressions.md#block-expressions)). This lesson
uses only parameters of simple types such as integers, `bool`, and `char`. For
reference parameters (`&T`, `&mut T`), see [References and
Borrowing](ch10-03-references-borrowing.md). For what passing a `String` does,
see [Move, Clone, and Copy](ch10-02-move-clone-copy.md).

| Form                          | Meaning                                                     |
| ----------------------------- | ----------------------------------------------------------- |
| `fn f() { … }`                | no parameters, returns `()`                                 |
| `fn f(x: i32, y: i32) -> i32` | two parameters, returns an `i32`                            |
| `fn f() -> (u32, u32)`        | returns several values as a tuple                           |
| `fn f() -> !`                 | never returns                                               |
| `const fn f(x: u32) -> u32`   | can also be called at compile time                          |
| `pub fn f()`                  | visible outside its module (see [Modules](ch04-modules.md)) |

Naming: `snake_case`. The compiler warns otherwise.

## Signatures

Every parameter type is required, and so is the return type, unless it is `()`.
Type inference works only inside a function body. It never crosses the
signature, so callers and body are checked separately against it, and a change
in the body cannot change the types its callers see:

```rust,ignore
fn double(x) -> i32 { x * 2 }  // ERROR: expected one of `:`, `@`, or `|`
fn double(x: i32) { x * 2 }    // ERROR E0308: expected `()`, found `i32`
fn zero() -> i32 {}            // ERROR E0308: implicitly returns `()`
fn unit() -> () {}             // OK, but Clippy flags it (`unused_unit`)
```

Leaving out `->` means `-> ()`. A function that ends in `x * 2;` has no tail
expression, and fails like the third line (see [Block
Expressions](ch09-01-statements-expressions.md#block-expressions)).

## Parameters

A parameter is a local variable, initialized by the caller. It is immutable
unless declared `mut`. `mut` affects only the function's own copy: the caller
cannot see it, and it is not part of the function's type:

```rust
fn countdown(mut n: u32) -> u32 {
    let mut steps = 0;
    while n > 0 {
        n -= 1;                // changes the parameter, not the caller's `start`
        steps += 1;
    }
    steps
}

let start = 3;
assert_eq!(countdown(start), 3);
assert_eq!(start, 3);
```

Like `let`, a parameter can be shadowed: `let x = x.abs();`.

**Parameters are patterns.** As with `let` (see [Bindings, Constants, and
Statics](ch09-02-bindings-constants-statics.md)), the left side of `name: T` is
a pattern. It must be *irrefutable*: it matches every value of the type:

```rust
fn sum((a, b): (i32, i32)) -> i32 { a + b }  // destructures the tuple
fn ignore(_: i32) {}                         // `_`: required by the signature, unused
fn unused(_x: i32) {}                        // `_x`: unused, no warning
# assert_eq!(sum((1, 2)), 3);
# ignore(0);
# unused(0);
```

```rust,compile_fail
fn zero(0: i32) {}          // ERROR E0005: refutable pattern in function argument
fn twice(x: i32, x: i32) {} // ERROR E0415: identifier `x` is bound more than once
fn warn(x: i32) {}          // warning: unused variable: `x`
```

For the full pattern syntax, see [Patterns](ch13-patterns.md).

## Calling

`f(a, b)` evaluates the arguments from left to right, then calls `f`. The number
of arguments must match the signature (E0061: "this function takes 2 arguments
but 1 argument was supplied").

**No implicit conversion.** Each argument must have the parameter's exact type.
An unsuffixed literal such as `4` takes its type from the parameter, but a
variable whose type is already fixed is never converted:

```rust
fn area(w: i64, h: i64) -> i64 { w * h }

let w: i32 = 3;
assert_eq!(area(3, 4), 12);             // literals: inferred as `i64`
assert_eq!(area(w.into(), 4), 12);      // explicit, lossless conversion
assert_eq!(area(i64::from(w), 4), 12);
// area(w, 4);                          // ERROR E0308: expected `i64`, found `i32`
```

For `into`, `from`, and `as`, see [Numeric
Conversions](ch09-04-basic-operations.md#numeric-conversions).

**Evaluation order is defined.** Unlike in C, the order in which side effects in
arguments happen is guaranteed:

```rust
fn sub(a: i32, b: i32) -> i32 { a - b }

let mut n = 1;
let r = sub({ n += 1; n }, { n *= 10; n }); // first 2, then 20
assert_eq!(r, -18);
```

## Returning Several Values

Return a tuple, and destructure it at the call site:

```rust
fn div_rem(a: u32, b: u32) -> (u32, u32) {
    (a / b, a % b)
}

let (q, r) = div_rem(17, 5);
assert_eq!((q, r), (3, 2));
```

For named results, return a struct (see [Structs](ch11-structs.md)). For a
result that may be missing or an error, return an `Option` or a `Result` (see
[Enums](ch12-enums.md) and [Error Handling](ch16-error-handling.md)).

## Diverging Functions: `-> !`

A function with return type `!` never returns to its caller: every path through
its body must end in an expression of type `!` (see [Diverging
Expressions](ch09-05-basic-control-flow.md#diverging-expressions-)). A call to
it then has type `!`, so it fits in any branch or arm:

```rust
fn die(code: i32) -> ! {
    std::process::exit(code)
}

fn digit(c: char) -> u32 {
    if c.is_ascii_digit() {
        c as u32 - '0' as u32
    } else {
        die(2)              // type `!`, accepted where a `u32` is expected
    }
}
assert_eq!(digit('7'), 7);
```

Other common bodies: `panic!(…)` with a formatted message, and a `loop` with no
`break`, such as a server's main loop.

**Gotcha: every path must diverge.** An `if` without `else` can finish
normally, with type `()`:

```rust,compile_fail
fn stop(n: i32) -> ! {
    if n > 0 { panic!("{n}") }   // ERROR E0317: `if` may be missing an `else` clause
}
```

## Functions Are Items

A `fn` is an item, like `const`, `static`, `struct`, and `use`. Items are
visible in their whole module or block, even before their declaration, so
declaration order does not matter (see
[Statements](ch09-01-statements-expressions.md#statements)):

```rust
fn main() {
    assert_eq!(twice(4) + inner(1), 108);

    fn inner(n: i32) -> i32 { n * 100 }  // nested: visible only inside `main`
}

fn twice(n: i32) -> i32 { n * 2 }
```

A nested function is a private helper, not a closure. It can use other items,
but not the local variables of the enclosing function:

```rust,compile_fail
fn main() {
    let base = 10;
    fn add(n: i32) -> i32 { n + base } // ERROR E0434: can't capture dynamic environment in a fn item
}
```

To capture `base`, write a closure: `let add = |n: i32| n + base;` (see
[Closures](ch21-closures.md)).

A private function that is never called triggers the warning `dead_code`
("function `f` is never used").

## `const fn`

A `const fn` can be called where the compiler needs a value at compile time:
`const` and `static` initializers, and array lengths (see [Constants:
`const`](ch09-02-bindings-constants-statics.md#constants-const)). It is also an
ordinary function: called from ordinary code, with run-time arguments, it runs
at run time.

```rust
const fn square(x: u32) -> u32 { x * x }

const AREA: u32 = square(4);           // evaluated at compile time
let grid = [0_u8; square(3) as usize]; // array length: compile time
let n = grid.len() as u32;
assert_eq!(square(n), 81);             // run-time argument: run time
assert_eq!(AREA, 16);
```

Only `const fn` calls are allowed in compile-time contexts:

```rust,ignore
fn plain(x: u32) -> u32 { x * x }
const B: u32 = plain(4); // ERROR E0015: cannot call non-const function `plain` in constants
```

A `const fn` body may use `let`, `if`, `match`, and loops, but may call only
other `const fn`s, so it cannot allocate on the heap or do I/O. `String::new()`
is a `const fn`; `String::from` is not, which is why `const NAME: String =
String::from("rust");` fails (see [Bindings, Constants, and
Statics](ch09-02-bindings-constants-statics.md#constants-const)). Marking a
public function `const fn` is a promise: removing `const` later breaks callers
that use it at compile time.

## Recursion

Functions can call themselves, directly or through each other:

```rust
fn fact(n: u64) -> u64 {
    if n == 0 { 1 } else { n * fact(n - 1) }
}
assert_eq!(fact(20), 2_432_902_008_176_640_000);
```

**Rust does not guarantee tail-call elimination.** Each call may use a stack
frame. The main thread's stack is typically 8 MiB; threads that the program
spawns get 2 MiB by default (see [Threads](ch28-threads.md)). When the stack
runs out, the process aborts:

```text
thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

A stack overflow is not a panic: it cannot be caught, and destructors do not
run. Whether a deep recursion overflows can depend on the profile: a recursion
like `fact`, 100 million calls deep, overflowed in `dev`, while in `release` the
optimizer turned it into a loop. Do not rely on either. For unbounded depth, use
a loop.

## Features Rust Doesn't Have

| Missing                                 | Error or effect                   | Instead                                               |
| --------------------------------------- | --------------------------------- | ----------------------------------------------------- |
| Overloading: `fn f(a)` and `fn f(a, b)` | ERROR: `f` defined multiple times | different names                                       |
| Default arguments                       | every argument is required        | `Option` parameters; `Default` and builders           |
| Named arguments                         | arguments are positional          | a struct parameter                                    |
| Variadic functions                      | the number of arguments is fixed  | an array or slice parameter; macros                   |
| Implicit conversion of arguments        | ERROR E0308                       | `.into()` at the call site; `impl Into<T>` parameters |

Only `extern "C"` declarations of foreign functions, such as C's `printf`, can
be variadic.

## `main`

A binary crate's entry point is `fn main()`. It takes no parameters (E0580:
"`main` function has wrong type"); read program arguments with
`std::env::args()` (see [Program Arguments](ch32-program-arguments.md)). It may
return `()`, a `Result<(), E>`, or a `std::process::ExitCode` (see [Error
Handling](ch16-error-handling.md)), but not an integer:

```rust,compile_fail
fn main() -> i32 { 0 } // ERROR E0277: `main` has invalid return type `i32`
```

To exit with a status from anywhere, call `std::process::exit(code)`, which
does not run destructors.

## Qualifier Order

Qualifiers come before `fn`, in this order. The compiler rejects any other order
("`const` must come before `unsafe`").

| Qualifier              | Meaning                       | See                                                                                       |
| ---------------------- | ----------------------------- | ----------------------------------------------------------------------------------------- |
| `pub`, `pub(crate)`, … | visibility                    | [Modules](ch04-modules.md)                                                                |
| `const`                | callable at compile time      | [`const fn`](#const-fn)                                                                   |
| `async`                | returns a future              | [Async](ch29-async.md)                                                                    |
| `unsafe`               | caller owns memory safety     | [Rust Reference: `unsafe`](https://doc.rust-lang.org/reference/unsafe-keyword.html)       |
| `extern "C"`           | uses the C calling convention | [Rust Reference: ABI](https://doc.rust-lang.org/reference/items/external-blocks.html#abi) |

```rust
pub const unsafe extern "C" fn f() {}
pub async unsafe fn g() {}
# fn main() {}
```

`const` and `async` cannot be combined. For other function-like constructs, see:

- Methods, `self`, and associated functions such as `Type::new`:
  [Structs](ch11-structs.md).
- Generic functions `fn f<T>`: [Generics](ch17-generics.md); `impl Trait`
  parameters and return types: [Traits](ch18-traits.md); lifetime parameters
  `fn f<'a>`: [Lifetimes](ch19-lifetimes.md).
- Closures: [Closures](ch21-closures.md), [Returning
  Closures](ch25-returning-closures.md).
- Functions as values, and `fn` pointer types: [Function
  Pointers](ch26-function-pointers.md).
- Attributes on functions, such as `#[must_use]` and `#[inline]`:
  [Attributes](ch08-attributes.md).
