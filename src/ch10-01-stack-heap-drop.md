# Stack, Heap, and Drop

<!-- TODO quiz: add ../quizzes/ch10-01-stack-heap-drop.toml, then the quiz directive, once the quiz has questions -->

<!-- TODO:
- Rules table: one owner per value; one owner at a time; owner leaves scope,
  value dropped.
- Stack frames.
- Heap allocation with `Box` (`Box<i32>`, `Box<[i32; N]>`); the owner frees.
- When values drop: end of scope, reverse declaration order, `drop(x)`,
  temporaries at `;` (link back to ch09-02). No `impl Drop` (traits).
- Memory layout diagrams.
-->
