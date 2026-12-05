# Move, Clone, and Copy

<!-- TODO quiz: add ../quizzes/ch10-02-move-clone-copy.toml, then the quiz directive, once the quiz has questions -->

<!-- TODO:
- Move: `let`, assignment, function arguments and return values, out of
  tuples and arrays, `for x in a` over a non-`Copy` array.
- Why Rust moves: to prevent a double free. A moved-out variable is not dropped.
- Clone: an explicit deep copy.
- Copy: a move that leaves the source usable; Copy types own nothing that
  needs dropping. Forward reference to Traits (ch18).
- `String` in examples: a heap-owning value like `Box`; forward reference to
  ch15.
- Bridge: passing ownership in and back out is tedious.
- Memory layout diagrams.
-->
