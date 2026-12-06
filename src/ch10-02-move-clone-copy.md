# Move, Clone, and Copy

{{#quiz ../quizzes/ch10-02-move-clone-copy.toml}}

## Move

Moving transfers ownership of a value from one place to another. For a
heap-owning type, Rust copies the small stack representation (such as a
pointer) and marks the source as moved out. The source is no longer dropped,
and the compiler rejects any later use of it (`E0382`).

`String` works like `Box`: it holds a pointer, length, and capacity on the
stack, and owns its UTF-8 bytes on the heap (see [String](ch15-string.md)).
When a `String` or `Box` moves, the heap bytes stay where they are.

### Binding and Assignment

Initializing a binding with `let` moves a non-`Copy` value:

```rust
let a = Box::new([1, 2]); // L1
let b = a;                // L2: moves `a` into `b`
// assert_eq!(a[0], 1);   // ERROR E0382: borrow of moved value: `*a`
assert_eq!(b[0], 1);
```

![At L1, a points to a heap array; at L2, a is moved and b points to the array](diagrams/ownership-move.svg)

Reassigning an existing variable (`b = a;`) drops `b`'s old value before
moving `a` into `b` (see [When Values
Drop](ch10-01-stack-heap-drop.md#when-values-drop)). Assigning a new value to
a moved-out `mut` variable makes it valid again:

```rust
let mut a = String::from("one");
let mut b = String::from("two");
b = a;                   // drops "two", moves "one" into `b`
a = String::from("new"); // reinitializes `a`
assert_eq!(a, "new");
assert_eq!(b, "one");
```

### Function Arguments and Return Values

Passing a non-`Copy` argument to a function moves it into the parameter, just
like `let`. Returning a value moves ownership back out to the caller:

```rust
fn consume(s: String) {
    assert_eq!(s.len(), 2);
} // drops `s`: frees its heap bytes

fn give() -> String {
    let s = String::from("ok");
    s // moves `s` out to the caller
}

fn round_trip(s: String) -> String {
    s
}

let s1 = give();
consume(s1);
// println!("{}", s1); // ERROR E0382: borrow of moved value: `s1`

let s2 = String::from("hi");
let s3 = round_trip(s2);
assert_eq!(s3, "hi");
```

### Tuples, Arrays, and Loops

Moving a tuple or array moves all of its elements. Destructuring moves every
field or element into its own binding:

```rust
let t = (String::from("a"), String::from("b"));
let (x, y) = t;           // moves both fields out of `t`
// println!("{:?}", t);   // ERROR E0382: borrow of partially/fully moved `t`
assert_eq!((x.as_str(), y.as_str()), ("a", "b"));

let a = [String::from("one"), String::from("two")];
let [p, q] = a;           // moves every element out of `a`
assert_eq!((p.as_str(), q.as_str()), ("one", "two"));
```

**Partial moves from a tuple.** Moving one field (`t.0`) leaves the other
fields (`t.1`) owned and usable, and Rust still drops those remaining fields
at `}`. Neither `t.0` nor `t` as a whole can be used until `t.0` is replaced
(if `t` is `mut`):

```rust
let mut t = (String::from("a"), String::from("b"));
let first = t.0;          // moves `t.0` only
assert_eq!(first, "a");
assert_eq!(t.1, "b");     // `t.1` is still valid
// let whole = t;         // ERROR E0382: use of partially moved value: `t`
t.0 = String::from("c");  // restores `t`
assert_eq!(t.0, "c");
```

**Moving out of an array element.** Indexing a non-`Copy` array (`a[0]`)
cannot move one element out, because the compiler cannot track moved-out
elements per run-time index:

```rust,compile_fail
let a = [String::from("one"), String::from("two")];
let first = a[0]; // ERROR E0508: cannot move out of type `[String; 2]`, a non-copy array
```

To move elements out of an array, destructure it (`let [x, y] = a;`), loop
over it by value, or replace an element (see [Fixing Ownership
Errors](ch10-05-fixing-ownership-errors.md)).

**Looping over a non-`Copy` array.** `for x in a` moves every element out of
`a` one by one and consumes `a`:

```rust
let a = [String::from("one"), String::from("two")];
let mut total_len = 0;
for s in a {              // moves each `String` into `s`, then drops `s`
    total_len += s.len();
}
// println!("{}", a[0]);  // ERROR E0382: borrow of moved value: `a`
assert_eq!(total_len, 6);
```

To read or mutate elements without consuming `a`, iterate over `&a` or
`&mut a` (see [References and
Borrowing](ch10-03-references-borrowing.md); for `into_iter`, see
[Iterators](ch22-iterators.md)).

## Why Rust Moves

A heap allocation must be freed exactly once, and never used after it is freed
(see [Ownership and Borrowing](ch10-ownership-borrowing.md)). Each program
below breaks this rule in a hypothetical Rust, and shows what would happen in
memory. Then it shows how real Rust prevents it.

| UB                       | Hypothetical cause                                     | Rule that prevents it                                        |
| ------------------------ | ------------------------------------------------------ | ------------------------------------------------------------ |
| Use after free           | a manual `free`, then a read through the pointer       | no manual `free`: only dropping the owner frees memory       |
| Double free              | `let b = a;` copies the pointer: two owners            | one owner at a time: `let b = a;` moves; only `b` is dropped |
| Use after free, via move | reading a moved-out variable after the new owner frees | a moved-out variable can't be used (E0382)                   |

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
`a` can't be used after the move.

## Clone

When you want two independent owners of the same data, call `.clone()`. It
performs an explicit *deep copy*: it allocates new heap memory and copies the
data there, so both variables own separate allocations and both remain usable:

```rust
let a = Box::new([1, 2]); // L1
let b = a.clone();        // L2: allocates a second heap array
assert_eq!(a[0] + b[0], 2);

let s1 = String::from("hi");
let mut s2 = s1.clone();
s2.push('!');
assert_eq!((s1.as_str(), s2.as_str()), ("hi", "hi!"));
```

![At L1, a points to one heap array; at L2, a and b point to two separate heap arrays](diagrams/ownership-clone.svg)

Because cloning can allocate memory and copy arbitrary amounts of data, Rust
never calls `.clone()` implicitly. A `.clone()` call marks where a heap copy
happens. How types implement `Clone` is covered in [Traits](ch18-traits.md).

## Copy

Types that own nothing needing cleanup (no heap pointer, no file handle) do
not risk double free when their stack bytes are copied. For a `Copy` type,
`let b = a;`, assignment, and passing to a function copy the bits and **leave
the source usable**:

```rust
let x = 5;
let y = x;               // copies `x`, does not invalidate it
assert_eq!(x + y, 10);

let p = (1, true);
let q = p;               // tuples of `Copy` types are `Copy`
assert_eq!(p, q);
```

Which types are `Copy`:

| Category                    | `Copy`? | Examples                                         |
| --------------------------- | ------- | ------------------------------------------------ |
| Scalars and unit            | yes     | `i32`, `f64`, `bool`, `char`, `()`               |
| Shared references (`&T`)    | yes     | `&i32`, `&String`                                |
| Mutable references (`&mut`) | no      | `&mut i32` (at most one active alias at a time)  |
| Tuples and arrays           | if all  | `(i32, bool)`, `[u8; 4]`; not `(i32, String)`    |
| Heap or resource owners     | no      | `Box<T>`, `String`, `Noisy` (`impl Drop`)        |

**`Copy` excludes `Drop`.** A type cannot implement both `Copy` and `Drop`:
anything with cleanup logic cannot simply be duplicated by copying bytes.
Every `Copy` type is also `Clone` (`.clone()` just copies the bits). How to
opt your own structs and enums into `Copy` with `#[derive(Copy, Clone)]` is
covered in [Traits](ch18-traits.md).

| Operation | Syntax        | Source usable? | Copies heap data? | Applies to         |
| --------- | ------------- | -------------- | ----------------- | ------------------ |
| Move      | `let b = a;`  | no             | no                | non-`Copy` types   |
| Clone     | `a.clone()`   | yes            | yes               | `Clone` types      |
| Copy      | `let b = a;`  | yes            | n/a (stack-only)  | `Copy` types       |

## Borrowing Instead of Moving

Passing ownership into a function and returning it back lets the caller keep
using the value, and `.clone()` avoids moving altogether:

```rust
fn len_and_back(s: String) -> (String, usize) {
    let n = s.len();
    (s, n)
}

let s = String::from("hello");
let (s, len) = len_and_back(s);
assert_eq!((s.as_str(), len), ("hello", 5));
```

Returning ownership in tuples is tedious, and cloning copies heap data when
you only want to read or modify it in place. To lend access without moving
ownership, pass a *reference* (see [References and
Borrowing](ch10-03-references-borrowing.md)).
