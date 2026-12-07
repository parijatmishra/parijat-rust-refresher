# Memory and Ownership

## Stack and Heap

```rust
#![allow(unused)]
fn main() {
  let a: i32 = 10;
  let b: [i32; 3] = [1,2,3];
  let c: (i32, bool) = (10, true);
}
```

<!-- TODO: memory layout diagram -->

```rust
#![allow(unused)]
fn main() {
    let a = 10;
    // L1
    let b = plus_one(x);
    // L3
}

fn plus_one(x: i32) -> i32 {
    x + 1
    // L2
}
```

<!-- TODO: memory layout diagram -->

```rust
#![allow(unused)]
fn main() {
    let a = Box::new(10);
    let b = *a
}
```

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
