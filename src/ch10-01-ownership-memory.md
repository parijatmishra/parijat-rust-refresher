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

## The Stack, Heap and `Drop`

What happens when we write `let x = ...`? Rust computes the size (in bytes) of
the expression `...`, allocates that amount of bytes on the *stack*, and assigns
the name `x` to that area of memory.

Most basic Rust types have sizes known entirely at compile time. These include
integers, floats, bools, chars, [references](ch10-02-references.md) and
[slices](ch10-03-slices.md). Tuples, arrays, structs and enums whose fields are
of such types (recursively) are also stored entirely on the stack.

However, sometimes we want to or need to store values on the *heap*. It may be
because:

- we want to value to survive beyond the function call in which it is allocated
- the size of the data may grow or shrink during the life of program
- the size of the data exceeds what can be stored on the stack

Several Rust library types, like `Vec`, `HashMap` and `String` provide
constructors that, behind the scenes, interacts with the memory allocator to
allocate some memory on the heap, and return a small data structure with a
pointer to the memory (and some additional bookkeeping fields) that is stored on
the stack. When we want to allocate data on the heap but don't need a `Vec`,
`String`, etc., we can use the `Box<T>` type's `Box::new` constructor.

Now, when a function returns, somehow the memory on the heap has to be free'ed.
The Rust compiler guarantees that if the type of a value implements the `Drop`
trait (with a `drop` method), it will call that method when the variable owning
that value goes out of scope.  Types that allocate values on the heap implement
the `Drop` trait, and their `drop` method interacts with the memory allocator to
free heap memory.

LISTING-02:

```rust
#![allow(unused)]
fn main() {
    let a = 1;
    some_fn();
}

fn some_fn() {
    let x: i32 = 10; // int; similarly for float, bool, char
    let y = (x, 20i32); // tuple with values of known sizes
    let z = [1; 3]; // array with three elements, all 1
    {
        let w = Box::new(1);
        // L1
    }
    // L2: w.drop() called
}
```

![Memory layout of LISTING-02](diagrams/ownership-stack-heap.svg)

> The `drop` method cannot be called directly: the compiler forbids it.  If we
> want to ensure that some value `v` is dropped at a certain point in the
> program, we can call `drop(v)`.

LISTING-03:

```rust,compile_fail
#![allow(unused)]
fn main() {
    let v = Box::new([1; 1_000_000]); // L1
    drop(v); // L2: `v` cannot be referred to from this point
    println!("v={v:?}"); // ERROR: value borrowed here after move
}
```

![Memory layout of LISTING-03](diagrams/ownership-drop.svg)

The Rust compiler correctly and helpfully refuses to read `v` in the line
`println!...`, because it would be reading memory that has been deallocated (and
is possibly being used for some other value). But why does the error message say
"after *move*"? Let us understand ownership moves in the next section.


> [!CAUTION]
>
> `Box::new` is an ordinary function. As with all functions, its arguments are
> computed before the function call. This means that `[1; 1_000_000]` is
> allocated on the stack *first*, and *then* moved into the heap.  This
> duplicates memory and is wasteful. The idiomatic way is to use the `vec!`
> macro, which ensures that is argument is alloated directly on the heap.

## Ownership Moves

Consider the following code.

LISTING-04:

```rust
#![allow(unused)]
fn main() {
    let x = Box::new(1);
    let y = x; // L2
}
```

What should the memory layout be at L2? C, Java, and Python programmers may
think it would be like this:

![Incorrect memory layout of LISTING-04 at L2](diagrams/ownership-move-incorrect.svg)

But there is a problem with this picture. When `main` returns, first `y` will be
dropped, which will free the box. Then `x` will be dropped, which will free the
same box again (a double-free) which can corrupt the memory allocator's data
structures.

The Single Owners Principle says: *every value has only one owner, and then
that owner goes out of scope, Rust drop the value.*

Above, to uphold this principle, Rust **moves** ownership of the box from `x` to
`y` at L2. The correct memory layout looks like this:

![Memory layout of LISTING-04 at L2](diagrams/ownership-move.svg)

Ownership moves can happen when a function is called with arguments.

LISTING-05:

```rust
fn main() {
    let a = String::from("Hello");
    let b = String::from("world");
    // L1
    greet(a, b); // `a` and `b` moved into `greet`
    // L3
    // println!("a={a}, b={b}"); // ERROR: `a` and `b` moved
}

fn greet(what: String, who: String) {
    // L2
    println!("{what}, {who}!");
}
```

![Memory layout of LISTING-05](diagrams/ownership-move-call.svg)

Ownership moves can happen when a function returns a value.

LISTING-06:

```rust
fn main() {
    let a = String::from("world");
    // L1
    let greeting = greet(a); // `a` moved into `greet`
    // L3
    println!("{greeting}");
}

fn greet(who: String) -> String {
    let ret = String::from("Hello, ") + &who + "!";
    // L2
    ret // `ret` moved OUT of greet
}
```

![Memory layout of LISTING-06](diagrams/ownership-move-return.svg)

Now we can understand the `drop` function. It is not magical. It is defined as:

```rust
pub fn drop<T>(_x: T) {}
```

So, when we write:

```rust,compile_fail
let v = Box::new([1; 1_000_000]); // L1
drop(v); // L2
println!("v={v:?}"); // L3
```

what happens is this:

1. On L1, `v` is a box pointing to a an array on the heap with 1-million elements.
2. On L2, the box `v` is moved into `drop`; Rust marks `v` as non-usable from
   that point; when `drop` returns, Rust deallocates the box.
3. On L3, Rust points out that `v` cannot be referred to anymore.


## Move vs Shadow



## The `Copy` Trait



## The `Clone` Trait

