# References and Borrowing

<!-- TODO quiz: add ../quizzes/ch10-03-references-borrowing.toml, then the quiz directive, once the quiz has questions -->

<!-- TODO:
- `&` and `&mut`; `*` to dereference; reference parameters.
- Dereferencing a `Box` and a reference (linked from ch10-01): `*x`; method
  calls and indexing dereference automatically (`x.pow(2)`, `a[1]` on a
  `Box`), operators do not (`Box<i32> == 5` is E0308, `x + 1` is E0369).
  Quiz question moved from ch10-01: which expressions on `x: Box<i32>`
  compile.
- Many shared references or one mutable reference, never both.
- Places and R/W/O permission tables.
- A borrow ends at its last use (link back to ch09-02).
- A reference must not outlive its data; no lifetime syntax, forward reference
  to Lifetimes (ch19).
- `for x in &a` and `for x in &mut a` (linked from ch09-05).
-->
