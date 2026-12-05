# Ownership and Borrowing

Rust promises *safety*: a program without `unsafe` has no *undefined behavior*
(UB). UB is an operation whose result the language does not define. The
compiler assumes UB never happens, so a program with UB may crash, corrupt
data, or seem to work until it doesn't. Memory corruption is one kind of UB
(others: data races, invalid values such as a `bool` that is neither 0 nor 1).
Ownership and borrowing are the rules by which the compiler rules it out.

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

Not prevented: memory leaks (safe in Rust) and logic errors.
