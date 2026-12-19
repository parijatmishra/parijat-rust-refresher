# Single Owner Principle

Memory management is the process of allocating memory and deallocating memory.
Rust does not allow programmers to manually allocate or deallocate memory.
*Ownership* is Rust's rules for when (and where) to allocate memory and when to
deallocate it. In can be summarized like this:

- Every value in Rust has one, and *only one*, owner (variable/parameter)
- If the owner goes out of scope, the value is *dropped*

The rest of the section is about the ramifications of this principle.

## Function Frames

When a function is called, a **frame** is allocated on the stack. The frame is a
mapping from the function's parameters and local variables to their values.
Frames are organized in a **stack** of currently-called functions. When an
expression reads a variable, the variable's value is looked up from its slot in
the function's frame. After a function returns, Rust pops the function's frame,
reclaiming its memory.

LISTING-01:

```rust
#![allow(unused)]
fn main() {
  let a = 1;
  some_fn();
  // L2
} // L3

fn some_fn() {
  let x: i32 = 10;
  let y = x + 1;
  // L1
}
```

![Memory layout of LISTING-01](diagrams/ownership-function-frames.svg)

> [!NOTE]
> Caveat: the Rust compiler and optimizer may place some values directly into
> CPU registers and never on the stack; this is an implementation detail and
> does not change the conceptual model of memory management.

## The Stack and The Heap

What happens when we write `let x = ...`? Rust computes the size (in bytes) of
the expression `...`, allocates that amount of bytes on the *stack*, and assigns
the name `x` to that area of memory.

Most basic Rust types have sizes known entirely at compile time. These include
integers, floats, bools, chars, [references](ch10-02-references.md) and
[slices](ch10-03-slices.md). Tuples, arrays, structs and enums whose fields are
of such types (recursively) are also stored entirely on the stack.

However, sometimes we want to or need to store values on the *heap*. It may be
because:

- we want to valye to survive beyond the function call in which it is allocated


Sometimes, we want to allocate values on the heap; we incur the responsibility
of deallocating them when they are no longer needed.  In C, we would use
`malloc` and `free` to do this. Rust provides the equivalent APIs in the
`std::alloc` module, but marks them as **unsafe**: a programmer using them must
mark their code as `unsafe`. The problem with these APIs that the programmer
could make the mistakes mentioned earlier.

Rust provides a safe API to allocate memory on the heap: the `Box<T>` type.


## Ownership Moves



## Move vs Shadow



## The `Drop` Trait



## The `Copy` Trait



## The `Clone` Trait



## Gotcha: `Box::new`


