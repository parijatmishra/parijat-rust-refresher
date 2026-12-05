# Ownership and Borrowing

<!-- TODO motivation:
1. Safety means no undefined behavior (UB). Memory corruption is one kind of UB.
2. Causes of memory corruption: uninitialized memory (link back to E0381 in
   ch09-05), use after free, double free.
3. Mutation through aliases. C: a pointer into a buffer, then `realloc`
   (undefined behavior). Python: `b = a; b.append(x)`, or changing a list while
   looping over it (defined, but surprising).
4. Table: manual `free`, garbage collector, ownership; run time or compile
   time; cost.
5. Table: problem -> mechanism that prevents it (names, not links).
-->
