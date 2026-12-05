---
name: permission-annotations
description: Draft, revise, and verify borrow-checker permission annotation tables (R/W/O per place, per line) for Rust Refresher lessons.
---

# Permission annotations

Permissions describe what the borrow checker allows on a place (a variable, or
a path such as `*num`) at each point in a program:

- `R` (read): copy or read the data.
- `W` (write): change the data.
- `O` (own): move or drop the data.

A permission annotation is a Markdown table that shows how each line of a code
block changes these permissions. It explains why the compiler accepts or
rejects the code.

## Draft

- Read `README.md` and the lesson. Ask if the target code is unclear.
- Propose the code and table. Refine in chat; write only when asked.
- Use only concepts the lesson has taught so far.
- Derive each cell from borrow-checker rules (including non-lexical
  lifetimes: a borrow ends after its last use). Flag doubtful cells instead of
  guessing.

## Table structure

Put the Rust code block first, then the table:

1. One row per line that changes a permission, in program order. Put the code
   of the line in the first column, in backticks.
2. One column per place, headed with the place in backticks.
3. In a cell, list the place's permissions after the line, in the order
   `R W O`. Mark a gained permission in bold (`**+R**`), a lost one struck out
   (`~~W~~`). Leave an unchanged permission plain.
4. Leave a cell empty if the line does not change that place's permissions.
5. For a line the compiler rejects, add a final column `Needs` with the
   missing permission and `✗`, such as `v: W ✗`. Mark the code block
   `compile_fail` with the error code, such as `compile_fail,E0502`.

Example:

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let num = &v[2];
    println!("{}", *num);
    v.push(4);
}
```

| Line                         | `v`                  | `num`         | `*num` |
| ---------------------------- | -------------------- | ------------- | ------ |
| `let mut v = vec![1, 2, 3];` | **+R** **+W** **+O** |               |        |
| `let num = &v[2];`           | R ~~W~~ ~~O~~        | **+R** **+O** | **+R** |
| `println!("{}", *num);`      | R **+W** **+O**      | ~~R~~ ~~O~~   | ~~R~~  |
| `v.push(4);`                 | ~~R~~ ~~W~~ ~~O~~    |               |        |

## Verify

- Run `scripts/build_book.sh` from the root: it tests that the code block
  compiles, or fails with the stated error code. Report the build result.
