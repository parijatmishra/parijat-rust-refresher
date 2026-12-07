# Memory and Ownership

## Stack and Heap

```rust
#![allow(unused)]
fn main() {
  let a: i32 = 10;
  let b: [i32; 3] = [1,2,3];
  let c: (i32, bool) = (10, true);
  // L1
}
```

![Stack frame for main with i32, array, and tuple values](diagrams/ch10-01-stack.svg)

```rust
#![allow(unused)]
fn main() {
    let a = 10;
    // L1
    let b = plus_one(a);
    // L3
}

fn plus_one(x: i32) -> i32 {
    x + 1
    // L2
}
```

![Stack frames of main and plus_one before, during, and after the call](diagrams/ch10-01-plus-one.svg)

```rust
#![allow(unused)]
fn main() {
    let a = Box::new(10); // L1
    let b = *a + 1;       // L2
}                         // L3
```

![Box a on the stack points to 10 on the heap; b = *a + 1 stores 11 on the stack; at } the heap value is freed](diagrams/ch10-01-box.svg)

## Ownership

**Single Ownership Principle.** Every value has a one, and only one, *owner*
(variable). When the owner goes out of scope, the value is *dropped*.

For example:

```rust,ignore
{{#include ../examples/ch10-ownership/src/main.rs}}
```

The output is:

```text
{{#include ../examples/ch10-ownership/expected/ch10-ownership.stdout}}
```

## Ownership: Move

## Ownership: Copy

## Clone

## Owernship and Arrays
