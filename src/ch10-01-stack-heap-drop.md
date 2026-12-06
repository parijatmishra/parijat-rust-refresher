# Stack, Heap, and Drop

{{#quiz ../quizzes/ch10-01-stack-heap-drop.toml}}

## Ownership Rules

| Rule                                                     | Consequence                                                                                     |
| -------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Each value has one *owner*                               | the owner is a variable, or the value that contains it (a box, an array, a tuple)               |
| A value has one owner at a time                          | ownership can be moved to a new owner (see [Move, Clone, and Copy](ch10-02-move-clone-copy.md)) |
| When the owner goes out of scope, the value is *dropped* | its cleanup runs; for a heap-owning value, the heap memory is freed                             |

*Dropping* a value runs its cleanup. An `i32` has nothing to clean up. A `Box`
frees its heap allocation. Safe Rust has no `free`: the only way to free heap
memory is to drop its owner.

## Stack Frames

Each function call pushes a *frame* onto the stack. The frame holds the
function's local variables, including its parameters. The compiler knows the
size of each frame, so pushing and popping it is one change to the stack
pointer. When the function returns, its frame is popped and its locals are
gone:

```rust
fn plus_one(x: i32) -> i32 {
    x + 1                // L1
}

fn main() {
    let n = 5;
    let y = plus_one(n); // L2
    assert_eq!(y, 6);
}
```

![Stack frames of main and plus_one, at L1 and L2](diagrams/ownership-stack-frames.svg)

At L1, `x` is a copy of `n`, in the frame of `plus_one`. At L2, that frame is
gone, and the return value is in `y`. Every local lives on the stack, and the
stack is small: 8 MiB for the main thread, typically (see [Basic
Functions](ch09-06-basic-functions.md)).

## Heap Allocation with `Box`

`Box::new(v)` allocates memory on the *heap*, moves `v` there, and returns a
box: a pointer to the heap value. The box itself is a local on the stack. It
*owns* the heap value: when the box is dropped, it drops the value and frees
the heap memory. `*x` reads the heap value (for `*`, and where Rust applies
it automatically, see [References and
Borrowing](ch10-03-references-borrowing.md)):

```rust
let x: Box<i32> = Box::new(5);
assert_eq!(*x + 1, 6);                    // `*` reads the heap value
{
    let a: Box<[i32; 3]> = Box::new([1, 2, 3]); // L1
    assert_eq!(a[1], 2);
}                                         // L2: `a` is dropped: its heap memory is freed
assert_eq!(*x, 5);
```

![x and a point to heap values at L1; at L2, a's heap memory is freed](diagrams/ownership-box.svg)

Use a box for data too large for the stack. The value is on the heap; on the
stack, the box holds only its address. So a box is one pointer, whatever the
size of its value. A pointer is the size of a `usize`: 8 bytes on a 64-bit
target, 4 on a 32-bit one. `size_of::<T>()` gives the size of a `T` in bytes:

```rust
use std::mem::size_of;

assert_eq!(size_of::<[i32; 1000]>(), 4000);
assert_eq!(size_of::<Box<[i32; 1000]>>(), size_of::<usize>()); // one pointer
assert_eq!(size_of::<Box<[i32; 1000]>>(), size_of::<Box<u8>>());
```

`Vec`, `String`, and `HashMap` own heap memory in the same way: each holds a
pointer to its heap data, and frees it when dropped (see [Vec](ch14-vec.md),
[String](ch15-string.md), [Smart Pointers](ch23-smart-pointers.md)).

**Gotcha: `Box::new` builds its argument on the stack first.** `Box::new` is
an ordinary function, and Rust evaluates arguments before the call. So
`[0u8; 16 << 20]` is first built as a temporary on the stack, then copied
into the heap. 16 MiB does not fit in the main thread's 8 MiB stack, so a
debug build aborts:

```text
thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

A stack overflow is not a panic: it can't be caught (see
[Recursion](ch09-06-basic-functions.md#recursion)). The compiler does not
reject the code: the array type is valid, and the stack size is known only at
run time. In a release build, the optimizer usually removes the copy and
writes the array directly to the heap, but Rust does not guarantee this.
`vec![0u8; n]` allocates on the heap first, then fills it, so it never puts
the array on the stack (see [Vec](ch14-vec.md)):

```rust,no_run
let b = Box::new([0u8; 16 << 20]); // debug build: stack overflow
let v = vec![0u8; 16 << 20];       // OK: built directly on the heap
# let _ = (b, v);
```

## When Values Drop

| Event                          | What is dropped                                                                                                                              |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------- |
| End of a scope `}`             | the scope's variables, in *reverse* order of declaration, including shadowed ones                                                            |
| Function return                | the function's parameters and locals, like any scope                                                                                         |
| `drop(x)`                      | `x`'s value, now; `x` can't be used afterwards (E0382)                                                                                       |
| Assignment `x = v`             | `x`'s old value, when `v` is stored                                                                                                          |
| End of a statement `;`         | its temporaries, and a new value given to `let _ =` (see [Temporaries](ch09-02-bindings-constants-statics.md#places-values-and-temporaries)) |
| The value was moved out of `x` | nothing: the new owner drops it (see [Move, Clone, and Copy](ch10-02-move-clone-copy.md))                                                    |

Dropping a value drops what it owns: a box drops its heap value, an array its
elements, a tuple its fields.

Reverse order lets a later variable borrow an earlier one: the borrower is
dropped before the value it borrows (see [References and
Borrowing](ch10-03-references-borrowing.md)):

```rust
let total = 3;
{
    let a = Box::new(1);
    let b = Box::new(2);
    assert_eq!(*a + *b, total); // L1
}                               // L2: `b` is dropped first; L3: then `a`
```

![At L1, a and b point to heap values; at L2, b's is freed; at L3, a's too](diagrams/ownership-drop-order.svg)

`drop` is an ordinary function in the prelude, with an empty body:
`fn drop<T>(_x: T) {}`. It takes ownership of its argument, so the value is
dropped when `drop` returns. Calling the destructor directly is an error:

```rust,compile_fail
let x = Box::new(1);
x.drop(); // ERROR E0040: explicit destructor calls not allowed
```

All drop points in one program. `Noisy` (from [Scope and
Shadowing](ch09-02-bindings-constants-statics.md#scope-and-shadowing)) prints
its name when dropped:

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0) }
}

fn main() {
    let a = Noisy("a");
    let _b = Noisy("b");
    let mut c = Noisy("c1");
    assert_eq!(c.0, "c1");
    c = Noisy("c2");        // prints "drop c1": the old value
    drop(a);                // prints "drop a"
    // println!("{}", a.0); // ERROR E0382: borrow of moved value: `a`
    Noisy("t");             // prints "drop t" at `;`: a temporary
    let _ = Noisy("u");     // prints "drop u" at `;`: `_` binds nothing
    {
        let _d = Noisy("d");
    }                       // prints "drop d"
    assert_eq!(c.0, "c2");
}                           // prints "drop c2", then "drop b"
```

## Undefined Behavior: Use After Free

A heap allocation must be freed exactly once, and never used after it is freed
(see [Ownership and Borrowing](ch10-ownership-borrowing.md)). The program
below breaks this rule in a hypothetical Rust, and shows what would happen in
memory. Then it shows how real Rust prevents it.

Suppose safe Rust had a `free` function:

```rust,ignore
let b = Box::new([1, 2, 3]); // L1
free(b);                     // L2: hypothetical: safe Rust has no `free`
let x = b[0];                // UB: reads freed memory
```

![At L1, b points to a heap array; at L2, the array is freed but b still points to it](diagrams/ownership-ub-use-after-free.svg)

At L2, `b` still holds the address of the freed array: it is a *dangling*
pointer. The allocator may have reused that memory, so `b[0]` reads whatever
is there now. Real Rust has no `free`. To free early, call `drop(b)`: it moves
`b`, so the compiler rejects any later use of `b`:

```rust,compile_fail
let b = Box::new([1, 2, 3]);
drop(b);      // frees the array
let x = b[0]; // ERROR E0382: use of moved value: `*b`
```

**Box deallocation principle.** A box frees its heap memory only when it is
dropped, and only its owner drops it. No other code frees it.

Moves prevent two more kinds of UB, a double free and a use after a move (see
[Why Rust Moves](ch10-02-move-clone-copy.md#why-rust-moves)).
