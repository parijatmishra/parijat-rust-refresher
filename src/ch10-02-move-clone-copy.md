# Move, Clone, and Copy

{{#quiz ../quizzes/ch10-02-move-clone-copy.toml}}

<!-- TODO:
- Move: `let`, assignment, function arguments and return values, out of
  tuples and arrays, `for x in a` over a non-`Copy` array. Write these
  sections before "Why Rust Moves".
- Clone: an explicit deep copy.
- Copy: a move that leaves the source usable; Copy types own nothing that
  needs dropping. Forward reference to Traits (ch18).
- `String` in examples: a heap-owning value like `Box`; forward reference to
  ch15.
- Bridge: passing ownership in and back out is tedious.
- Memory layout diagrams.
-->

## Why Rust Moves

A heap allocation must be freed exactly once, and never used after it is freed
(see [Ownership and Borrowing](ch10-ownership-borrowing.md)). Each program
below breaks this rule in a hypothetical Rust, and shows what would happen in
memory. Then it shows how real Rust prevents it.

| UB                       | Hypothetical cause                                      | Rule that prevents it                                        |
| ------------------------ | ------------------------------------------------------- | ------------------------------------------------------------ |
| Use after free           | a manual `free`, then a read through the pointer        | no manual `free`: only dropping the owner frees memory       |
| Double free              | `let b = a;` copies the pointer: two owners             | one owner at a time: `let b = a;` moves; only `b` is dropped |
| Use after free, via move | reading a moved-out variable after the new owner frees  | a moved-out variable can't be used (E0382)                   |

The first row is covered in [Stack, Heap, and
Drop](ch10-01-stack-heap-drop.md#undefined-behavior-use-after-free). The other
two follow.

### Double Free: Two Owners

Suppose `let b = a;` copied the pointer and left `a` usable. Then `a` and `b`
would both own the array, and both would be dropped at `}`:

```rust,ignore
{
    let a = Box::new([1, 2, 3]);
    let b = a; // L1: hypothetical: copies the pointer, `a` still owns
}              // L2: drop `b`: frees the array; L3: drop `a`: UB: frees it again
```

![At L1, a and b point to one heap array; at L2, b is dropped and the array is freed; at L3, a frees it again](diagrams/ownership-ub-double-free.svg)

A double free corrupts the allocator's bookkeeping: a later allocation may
return memory that is still in use. In real Rust, `let b = a;` *moves* the
box: `b` becomes the only owner, `a` is not dropped, and any use of `a` is
rejected:

```rust
{
    let a = Box::new([1, 2, 3]);
    let b = a;               // moves: `b` is the only owner
    // assert_eq!(a[0], 1);  // ERROR E0382: borrow of moved value: `*a`
    assert_eq!(b[0], 1);
}                            // drops `b` only: frees the array once
```

### Use After Free: After a Move

Passing a box to a function moves it into the parameter. The function drops
the parameter when it returns, so the heap memory is freed:

```rust,compile_fail
fn sum(v: Box<[i32; 3]>) -> i32 {
    v[0] + v[1] + v[2]               // L1
}                                    // drops `v`: frees the array

fn main() {
    let a = Box::new([1, 2, 3]);
    let total = sum(a);              // L2
    assert_eq!(a[0] + total, 7);     // ERROR E0382: use of moved value: `*a`
}
```

![At L1, a is moved and v points to the heap array; at L2, the array is freed and a's stale address points to it](diagrams/ownership-ub-use-after-move.svg)

At L1, `a` is moved, but its stack slot may still hold the old address
(dashed). At L2, `sum` has returned and freed the array. If Rust allowed
`a[0]`, it would read freed memory. So the compiler rejects every use of a
moved-out variable.

**Moved heap data principle.** If `a` moves ownership of heap data to `b`,
`a` can't be used after the move. To keep using the array, pass a reference
instead of the box (see [References and
Borrowing](ch10-03-references-borrowing.md)).
