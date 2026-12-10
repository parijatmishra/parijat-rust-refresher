# References and Borrowing

## References

A **reference** is a non-owning pointer to a **place**. There are two kinds:

1. Immutable references, introduced by the `&` operator.
2. Mutable references, introduced by the `&mut` operator.

If `v` is a reference, then `*v` is the place it points to.

Example 1:

```rust
#![allow(unused)]
# fn main() {
    let m1 = String::from("abc");
    let r1: &String = &m1;
    // L1
# }
```

<!-- TODO:
1. memory layout diagram
-->

Example 2:
```rust
#![allow(unused)]
# fn main() {
    let mut m1 = String::from("abc");
    let r1: &mut String = &mut m1;
    // L1
# }
```

<!-- TODO:
1. memory layout diagram
-->

Example 3:

```rust
#![allow(unused)]
fn main() {
    let m1 = String::from("Hello");
    let m2 = String::from("world");
    // L1
    greet(&m1, &m2); // note the ampersands
}

fn greet(g1: &String, g2: &String) { // note the ampersands
    println!("{} {}!", *g1, *g2);
    // L2
}
```

<!-- TODO:
1. memory layout diagram
-->

Example 4:

```rust
let mut x: Box<i32> = Box::new(1);
let a: i32 = *x;         // *x reads the heap value, so a = 1
*x += 1;                 // *x on the left-side modifies the heap value,
                         //     so x points to the value 2

let r1: &Box<i32> = &x;  // r1 points to x on the stack
let b: i32 = **r1;       // two dereferences get us to the heap value

let r2: &i32 = &*x;      // r2 points to the heap value directly
let c: i32 = *r2;    // so only one dereference is needed to read it
// L1
```

Observe the difference between r1 pointing to x on the stack, and r2 pointing to
the heap value 2.

<!-- TODO:
1. memory layout diagram
-->

### Auto (De)referencing

Writing `&` and `*` all the time is tedious and can make the code unreadable.
So, Rust automatically inserts `&` and `*` in some cases.

Example 5:

```rust
let x: Box<i32> = Box::new(-1);
let x_abs1 = i32::abs(*x); // explicit dereference
let x_abs2 = x.abs();      // implicit dereference
assert_eq!(x_abs1, x_abs2);

let r: &Box<i32> = &x;
let r_abs1 = i32::abs(**r); // explicit dereference (twice)
let r_abs2 = r.abs();       // implicit dereference (twice)
assert_eq!(r_abs1, r_abs2);

let s = String::from("Hello");
let s_len1 = str::len(&s); // explicit reference
let s_len2 = s.len();      // implicit reference
assert_eq!(s_len1, s_len2);
```

Note:
1. The `i32::abs` function expects an input of type `i32`. To call abs with a
   `Box<i32>`, you can explicitly dereference the box like i32::abs(*x). You can
   also implicitly dereference the box using method-call syntax like x.abs().
   The dot syntax is syntactic sugar for the function-call syntax.
2. This implicit conversion works for multiple layers of pointers. For example,
   calling `abs` on a reference to a box `r: &Box<i32>` will insert two
   dereferences.
3. This conversion also works the opposite direction. The function `str::len`
   expects a reference &str. If you call `len` on an owned String, then Rust
   will insert a single borrowing operator. (In fact, there is a further
   conversion from `&String` to `str`!)

Example 6: we could have written the code in Example 3 like this:

```rust
fn main() {
    let m1 = String::from("Hello");
    let m2 = String::from("world");
    // L1
    greet(&m1, &m2); // note the ampersands
    // L3
    let s = format!("{} {}", m1, m2); // Rust inserts `*`
}

fn greet(g1: &String, g2: &String) { // note the ampersands
    println!("{} {}!", g1, g2); // Rust inserts `**`
    // L2
}
```

## Borrowing Rules

<!-- TODO: borrowing rules
1. (repeated from ch10-01) Single Ownership: Every value has one owner at a time and is dropped when that owner goes out of scope. Assigning or passing a non-Copy value moves ownership, invalidating the previous variable.
2. Aliasing XOR Mutability: At any given time, you can have either any number of immutable (shared) references (&T) or exactly one mutable (exclusive) reference (&mut T)—never both at once.
2. References Must Always Be Valid: A reference cannot outlive the value it points to (preventing dangling pointers).
3. Owner Restrictions While Borrowed: While a value is actively borrowed, its owner cannot move or drop it, cannot mutate it while immutable borrows exist, and cannot even read it while a mutable borrow exists.
-->

<!--
The Rust compiler has a "borrow checker"---a piece of code that enforces the
borrowing rules. To understand how, it helps to think of *permissions* on
places.
-->

### Permissions

<!-- TODO: describe RWO permissions on places -->

Consider the code:

```rust
let mut v: Vec<i32> = vec![1, 2, 3];
let num: &i32 = &v[2];
println!("Third element is {}", *num);
v.push(4);
```

<!-- TODO: permission annotations at each line -->

<!-- TODO: explanation, per line -->

Manipulating a reference is not the same as accessing data through the
reference. For example:

```rust
let x = 0;
let mut x_ref = &x;
```

<!-- TODO: permission annotations at each line -->

Notice that x_ref has the W permission, while *x_ref does not. That means we can
assign a different reference to the x_ref variable (e.g. x_ref = &y), but we
cannot mutate the data it points to (e.g. *x_ref += 1).

#### Permission Changes due to Immutable References

Consider the code:

```rust,compile_fail
let mut v: Vec<i32> = vec![1, 2, 3];
let num: &i32 = &v[2];
v.push(4);
println!("Third element is {}", *num); // ERROR
```

The compile message is something like:

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
   --> <file:line>
    |
206 | let num: &i32 = &v[2];
    |                  - immutable borrow occurs here
207 | v.push(4);
    | ^^^^^^^^^ mutable borrow occurs here
208 | println!("Third element is {}", *num);
    |                                 ---- immutable borrow later used here
```

<!-- TODO: permission annotations at each line -->

<!-- TODO: explanation of the error, referring to the borrowing rules -->

<!-- TODO: show what UB would happen if this was allowed -->

#### Permission Changes due to Mutable References

Now, consider the code:

```rust
let mut v: Vec<i32> = vec![1, 2, 3];
let num: &mut i32 = &mut v[2];
*num += 1;
println!("Third element is {}", *num);
println!("Vector is now {:?}", v);
```

<!-- TODO: permission annotations at each line -->

A mutable reference is created with the `&mut` operator. Compared to immutable
references, you can see two important differences in the permissions:

1. Mutable references have *exclusive* access to the data they point to. When
   `num` was an immutable reference, `v` still had the R permission. Now that
   `num` is a mutable reference, `v` has lost all permissions while `num` is in
   use.
2. Mutable references can mutate the data they point to. For example, `*num +=
   1` mutates `v[2]`. Note: `*num` has the W permission, but `num` does not.


Mutable references can be "downgraded" to immutable permissions temporarily.
Consider the code:

```rust
let mut v: Vec<i32> = vec![1, 2, 3];
let num: &mut i32 = &mut v[2];
let num2: &i32 = &*num;
println!("{} {}", *num, *num2);
```

<!-- TODO: permission annotations at each line -->

The borrow `&*num` removes the W permission from `*num` but not the R
permission, so `println!(..)` can read both `*num` and `*num2`.

### Permission Restoration / Lifetime

