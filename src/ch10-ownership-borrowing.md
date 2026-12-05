# Ownership and Borrowing

Rust promises *safety*: a program without `unsafe` code has no *undefined
behavior* (UB), that is, no operation whose result the language leaves
undefined. This assumes that the compiler, and the `unsafe` code inside the
libraries the program uses (including the standard library), have no bugs.
Such a program never reads uninitialized memory, never uses memory after it is
freed, never frees memory twice, and never follows a dangling reference. The
compiler rejects most violations at compile time. A few, such as an
out-of-bounds index, are checked at run time and *panic*: the program stops in
a defined way instead of corrupting memory. Ownership and borrowing are the
compile-time rules behind this promise.

The `unsafe` keyword unlocks five operations that the compiler cannot check:
dereferencing a raw pointer, calling an `unsafe` function (including C
functions through FFI), accessing a mutable `static`, accessing a field of a
`union`, and implementing an `unsafe` trait. Everything else is still checked:
the borrow checker still checks references inside an `unsafe` block. For the
five operations, the programmer takes over the compiler's job. For example, a
raw pointer that is dereferenced must point to live, initialized, aligned
memory, and must not alias a live `&mut`. A mistake is UB, and the damage can
appear far away, in safe code. The usual practice is to keep `unsafe` code
small and wrap it in a safe API, as `Vec` and `String` do.

Memory corruption is not the only kind of UB. A *data race* (two threads
access the same memory at the same time, at least one writes, and nothing
synchronizes them) is also UB. Safe Rust prevents it with the same ownership
rules plus the `Send` and `Sync` traits (see [Threads](ch28-threads.md)).

Some bugs are not UB in Rust, and safe Rust allows them. For example:

- memory leaks (for example, `Box::leak`, or a cycle of `Rc`s), deadlocks,
integer overflow (it panics in debug builds and wraps in release builds)
- logic errors: the program *implements* a different logic than what the
  programmer's intention was.

## Causes of Memory Corruption

| Cause                | C                         | What goes wrong                                               |
| -------------------- | ------------------------- | ------------------------------------------------------------- |
| Uninitialized memory | `int x; printf("%d", x);` | reads whatever bytes were left there                          |
| Use after free       | `free(p); *p = 1;`        | writes memory that the allocator may have given to other data |
| Double free          | `free(p); free(p);`       | corrupts the allocator's bookkeeping                          |

Rust already rejects the first: a variable must be assigned on every path
before it is read (E0381; see [`while`](ch09-05-basic-control-flow.md#while)).
This chapter covers the other two, and one more source of bugs: mutation
through aliases.

## Mutation Through Aliases

Two names for the same data are *aliases*. Aliasing alone is harmless, and so
is mutation alone. Together, one name can change or free data that another
still uses.

In C, this is UB. `realloc` frees the old buffer (it may move the data), but
`first` still points into it:

```c
int *buf = malloc(4 * sizeof *buf);
int *first = &buf[0];                    // an alias into the buffer
buf = realloc(buf, 1000 * sizeof *buf);  // frees the old buffer
*first = 1;                              // UB: use after free
```

In Python, a garbage collector keeps the memory valid, so the behavior is
defined, but surprising:

```python
a = [1, 2, 3]
b = a                    # an alias, not a copy
b.append(4)
assert a == [1, 2, 3, 4] # `a` changed too

xs = [2, 4, 6]
for x in xs:             # the iterator walks by index
    if x % 2 == 0:
        xs.remove(x)     # shifts the later items left
assert xs == [4]         # 4 was skipped
```

## Ways to Manage Memory

| Approach                             | Who frees memory                              | Decided at   | Cost                                                |
| ------------------------------------ | --------------------------------------------- | ------------ | --------------------------------------------------- |
| Manual `free` (C)                    | the programmer                                | run time     | nothing checks the calls: a mistake is UB           |
| Garbage collector (Python, Java, Go) | the runtime, once data is unreachable         | run time     | CPU, memory, pauses; aliased mutation still allowed |
| Ownership (Rust)                     | the compiler, at the end of the owner's scope | compile time | none at run time; rejects some correct programs     |

## Problem → Mechanism

| Problem                  | Mechanism that prevents it                                                       |
| ------------------------ | -------------------------------------------------------------------------------- |
| Uninitialized memory     | definite initialization: assigned on every path before use                       |
| Forgetting to free       | drop: a value is dropped when its owner goes out of scope                        |
| Double free              | single ownership: one owner per value; a move invalidates the source             |
| Use after free           | borrow checking: a reference must not outlive the data it points to              |
| Mutation through aliases | borrowing rules: many shared (`&`) or one mutable (`&mut`) reference, never both |
