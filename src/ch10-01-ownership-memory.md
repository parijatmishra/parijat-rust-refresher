# Ownership and Memory

## Stack

When a function is called, Rust allocates a "frame" on the stack, and creates
"slots" in the frame to hold the values of the function's parameters and all
local variables.

LISTING-01:

```rust
#![allow(unused)]
struct Point2D(f32, f32);
fn main() {
  let a: i32 = 10;
  let b: [i32; 3] = [1,2,3];
  let c: (i32, bool) = (10, true);
  let d: Point2D = Point2D(-1.0, 2.0);
  // L1
}
```

![Memory layout of LISTING-01](diagrams/ownership-stack.svg)

*Note*: `b` is an array, `c` is a tuple, `d` is a struct, with elements that are
of fixed size known at compile time, and they are allocated on the stack.

### Reclaiming Memory

When all values are on the stack, no special code is needed to free the memory
allocated to them; popping the stack will reclaim memory.

LISTING-02:

```rust
#![allow(unused)]
fn main() {
  let a: i32 = 10;
  let b: i32 = plus_one(a);
  // L2
}

fn plus_one(x: i32) -> i32 {
  x + 1
  // L1
}
```

![Memory layout of LISTING-02](diagrams/ownership-stack-frames.svg)

*Note*: in `plus_one`, the expression `x + 1` is a "temporary": space on the
stack may or may not be allocated for it, depending on the optimization level.

## Heap

Sometimes, we want to store our values on the heap. Standard library types like
`String`, `Vec`, and `HashMap` do so behind the scenes.

The `Box` type allows us to put data on the heap that would otherwise be
allocated on the stack. `Box::new(v)` allocates memory for `v` on the *heap*,
moves `v` there, and returns a **box**: a pointer to the heap value. If `x` is a
box pointing to some value on the heap, `*x` reads the data on the heap.

LISTING-03:

```rust
#![allow(unused)]
fn main() {
  let mut x: Box<i32> = Box::new(1);
  let a: i32 = *x;         // *x reads the heap value, so a = 1
  *x += 1;                 // *x on the left-side modifies the heap value,
                           //     so x points to the value 2
  // L1
}
```

![Memory layout of LISTING-03](diagrams/ownership-box.svg)

*Note*: the box `x` itself is on the stack: it's value is a pointer to the data
on the heap.

### Reclaiming Memory: `Drop`

Types that allocate memory on the heap also implement the `Drop` trait (which
requires a method `drop`, which is supposed to free up the heap allocation and
any other resources that might have been allocated). Rust generates code to call
`.drop` on the value when it can no longer be used/referenced, so the programmer
does not have to remember to do so.

LISTING-04:

```rust
#![allow(unused)]
fn main() {
  let a: Box<i32> = Box::new(10);
  {
    let b: Box<i32> = Box::new(20);
    // L1
  } // L2: `b` dropped
} // L3: `a` dropped
```

![Memory layout of LISTING-04](diagrams/ownership-drop.svg)

## Single Owner Rule and Ownership Moves

Consider the code below.

LISTING-05:

```rust
#![allow(unused)]
fn main() {
  let a: Box<i32> = Box::new(10); // L1
  {
    let b = a; // L2
  } // L3
} // L4
```

![Memory layout of LISTING-05](diagrams/ownership-move.svg)

At L2, the "pointer" value of `a` is copied into `b`, so that `b` points to the
same memory as `a`. Now, at L3, `b` is dropped and it frees the memory on the
heap allocated for `10`. What should happen L4? Should Rust generate code to
drop `a`? If it did, it would try to clean up the memory allocated to `10`
*again*---a "double-free" error---which could corrupt the memory allocator.

To avoid this situation, Rust **moves** ownership of the box from `a` to `b` at
line L2: `a` no longer owns the value. At L4, `a` is not an owner and is *not*
dropped, so the double free error does not occur.

**Important.** When an owernship move occurs, the original owner can not be used
at all, even for reads.

LISTING-06:

```rust,compile_fail
#![allow(unused)]
fn main() {
    let a: Box<i32> = Box::new(10);
    {
        let b = a;
    }
    println!("a={a}"); // ERROR
}
```

If we try to compile the above code, the compiler will emit an error like this:

```text
error[E0382]: borrow of moved value: `a`
 --> <file:line>
  |
3 |     let a: Box<i32> = Box::new(10);
  |         - move occurs because `a` has type `Box<i32>`, which does not implement the `Copy` trait
4 |     {
5 |         let b = a;
  |                 - value moved here
6 |     }
7 |     println!("a={a}");
  |                  ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
5 |         let b = a.clone();
  |                  ++++++++

For more information about this error, try `rustc --explain E0382`.
```

## `Clone`

In the error message for LISTING-06, the compiler suggested "cloning". Some Rust
types implement the `Clone` trait, which provides the `clone` method: this
method is supposed to do a "deep-copy" of the value, including memory allocated
on the heap. We can bind a new owner to the copy, leaving the original one
alone. When a `clone` is called, Rust does not move ownership out from the
original owner. `Box<i32>` does implement `Clone`.

LISTING-07:

```rust
#![allow(unused)]
fn main() {
    let a: Box<i32> = Box::new(10);
    {
        let b = a.clone();
        // L1
    }
    // L2
    println!("a={a}");
}
```

![Memory layout of LISTING-07](diagrams/ownership-clone.svg)

## `Copy`

Some Rust types implement the `Copy` trait. This signals to the compiler that
their values can be duplicated by a simple, shallow, bitwise copy (`memcpy`),
and no custom code is required to be run to copy additional data or modify what
is copied.

Basic types like integers, floats, `bool`, `char` implement `Copy`. So do
[references](ch10-02-references.md) and [slices](ch10-03-slices.md). We will
discuss array types below.

LISTING-08:

```rust
#![allow(unused)]
fn main() {
  let mut x: i32 = 1;
  let mut y = x;
  // L1
  x += 10;
  y += 20;
  // L2
}
```

![Memory layout of LISTING-08](diagrams/ownership-copy.svg)

At line `let y = x`, Rust determines that `: i32` implements `Copy`, so
generates code to do a bitwise copy and put it in `y`. Ownership does not move
from `x` to `y`: `x` and `y` are owners of their own value.

### `Clone` and `Copy`

In the Rust standard library, `Copy` is defined as:

```rust,ignore
pub trait Copy: Clone {}
```

If you try to derive or implement Copy without Clone, the code will not compile:

```rust,compile_fail
#[derive(Copy)] // ERROR: the trait `Clone` is not implemented for `Point`
struct Point { x: i32, y: i32 }
```

You must explicitly implement or derive both:

```rust
#[derive(Copy, Clone)] // Works
struct Point { x: i32, y: i32 }
```

### `Copy` XOR `Drop`

Any type that owns heap memory (like `Box<T>`, `Vec<T>`, `String`, or
`HashMap<K, V>`) must implement the `Drop` trait to free that memory when the
value goes out of scope. Rust strictly forbids a type that implements `Drop`
from implementing `Copy`. If it were allowed, a bitwise copy would create two
owners of the same heap pointer, getting around the single owner rule and
causing a double-free bug when both went out of scope.

## Ownership and Arrays

Array implement `Copy` if their element type implmenets `Copy`. An array
assignment either copies or moves ownership depending on the element type.

LISTING-09:

```rust
#![allow(unused)]
fn main() {
    let a1 = [1, 1, 1];
    let b1: [String; 3] = [String::from("a"), String::from("b"), String::from("c")];
    // L1
    let a2 = a1;
    let b2 = b1;
    // L2
    println!("a1={a1:?}");
    // println!("b1={b1:?}");
}
```

![Memory layout of LISTING-09](diagrams/ownership-arrays.svg)

## Explicit `drop`

When a type implements `Drop`, we cannot call `.drop` on it explicitly: the
compiler prohibits that. The compiler itself arranges for `.drop` to be called
at points it determines.

LISTING-10:

```rust
{{#include ../examples/ch10-ownership/src/bin/noisy_implicit_drop.rs}}
```

Output:

```text
{{#include ../examples/ch10-ownership/expected/noisy_implicit_drop.stdout}}
```

However, if we want to, we can call `drop(x)` to force the compiler to generate
`.drop` on `x` at a certain point.

LISTING-11:

```rust
{{#rustdoc_include ../examples/ch10-ownership/src/bin/noisy_explicit_drop.rs:8:12}}
```

Output:

```text
{{#include ../examples/ch10-ownership/expected/noisy_explicit_drop.stdout}}
```

## Gotcha with `Box::new`

`Box::new` is an ordinary function, and Rust evaluates its arguments *before*
the call, just like any other function. This means that for `Box::new(v)`, space
for `v` is allocated on the *stack* first as a temporary on the stack, then the
`Box::new` code runs which allocated memory on the heap and copied the value of
`v` to it.

For example, for `Box::new([0u8; 16 << 20])` the argument is an array of `16 <<
20` bytes, that is 16 MiB: it does not fit in the main thread's default 8 MiB
stack. This program *will* compile since it is syntactically correct. When we
run it in debug profile, it will abort with:

```text
thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

*Note:* A stack overflow abort is not a *panic* and cannot be caught.

In a release build, the optimizer *usually* removes the copy and writes the
array directly to the heap, but Rust does not guarantee this.

To avoid the above problem, use `Vec<u8>` and similar: `vec![0u8; n]` allocates
on the heap first, then fills it, so it never puts the array on the stack.
