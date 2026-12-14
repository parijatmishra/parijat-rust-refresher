# Code Examples

Small code snippets and even single file code examples that don't require
external crates are included in-line in the mdbook source. The instructions
below DO NOT APPLY to inline code examples.

Larger code examples live in `examples/`. Single-file `std`-only examples that
deliberately fail compilation live in `compile-fail/` (see [Compile-fail
examples](#compile-fail-examples)). The `examples/` instructions below do not
apply to inline snippets or `compile-fail/`.

## Add or change example code

Lessons include code from the `examples/` workspace. To add a package:

1. From the repository root, run `cargo new --vcs none examples/my-demo`. Cargo
   adds `my-demo` to `members` in `examples/Cargo.toml` (tidy the formatting)
   and makes the package inherit `edition` and `publish` from the workspace.
2. Run `cargo build --manifest-path examples/Cargo.toml` to update
   `examples/Cargo.lock`. The scripts pass `--locked`, so they never update it.
   Repeat after changing dependencies.
3. If a binary should exit with a non-zero status (for example, a demo that
   panics exits with `101`), write that number to
   `examples/my-demo/expected/<binary>.status`.
4. Run `scripts/update_example_outputs.sh` to create
   `examples/my-demo/expected/<binary>.stdout`, and check its content.
5. Include the code in a lesson (see below), and its output with `{{#include
   ../examples/my-demo/expected/my-demo.stdout}}` in a ` ```rust ` block.
6. Run `scripts/check_examples.sh` and `scripts/build_book.sh`. Commit the
   package (including `expected/`), `examples/Cargo.toml`, and
   `examples/Cargo.lock` together.

To remove a package: delete its directory, its entry in `members`, and its
`{{#include}}` lines, then repeat step 2.

After changing code in `examples/`, run `scripts/check_examples.sh`. If a lesson
includes the changed code, also run `scripts/build_book.sh`.

### Expected output

The scripts find every binary in the workspace through `cargo metadata`; there
is no list to maintain. Each binary runs without arguments, with stdin from
`/dev/null`, and must terminate on its own. For a binary `<binary>` in package
directory `<package>`:

| File                                          | Content                                                      | Required                                   |
| --------------------------------------------- | ------------------------------------------------------------ | ------------------------------------------ |
| `examples/<package>/expected/<binary>.stdout` | Its expected stdout. Written by `update_example_outputs.sh`. | Yes: `check_examples.sh` fails without it. |
| `examples/<package>/expected/<binary>.status` | Its expected exit status, such as `101`.                     | No: the default is `0`.                    |

### Include example code in a lesson

Wrap `{{#include ../examples/my-demo/src/main.rs}}` in a plain ` ```rust `
block. The code may use workspace libraries and external crates; no hidden
`extern crate` lines are needed. Rules:

- **One version per crate.** Use the same (current) version of an external crate
  in every package. A code block cannot name a crate that the `examples/` build
  contains more than once; see [Duplicate crates](#duplicate-crates).
- **Dev profile only.** All code in `examples/` and every ` ```rust ` block is
  built with the dev profile: debug assertions and overflow checks are on. To
  show release-only behavior (such as integer overflow wrapping), write the
  block inline with ` ```rust,ignore ` (or ` ```rust,should_panic ` to show the
  dev-profile panic), and paste the release output into the lesson by hand; no
  script reproduces it.
- **Single-file binaries.** `mdbook test` compiles the included text on its own,
  so an included `main.rs` cannot use `mod foo;` from another file.
- **Libraries need a hidden `main`.** `rustdoc` wraps a block without `fn main`
  in `fn main() { … }`, so an included `lib.rs` lands inside a function body.
  Paths through the crate root (`crate::foo`, `super::foo` from a top-level
  module) then fail with `E0433` ("could not find `foo` in the crate root"),
  although `cargo build` and `check_examples.sh` pass. Fix: add the hidden line
  `# fn main() {}` after the `{{#include}}` line, inside the block.

### How `build_book.sh` tests code blocks

`mdbook test` runs `rustdoc` from `PATH` on each chapter and accepts only `-L`
search directories. `-L examples/target/debug/deps` fails with `E0464` (multiple
candidates for an `rlib`) once that directory holds several builds of a crate,
which happens after dependency or feature changes. So `build_book.sh`:

1. Runs `cargo build --workspace` and reads, with `jq`, the exact file of every
   library in the current build from Cargo’s JSON messages.
2. Puts a temporary `rustdoc` wrapper first on `PATH` for `mdbook test`. It adds
   `--extern <crate>=<file>` for each library built exactly once, and `-L
   dependency=examples/target/debug/deps` for their dependencies.

This relies on mdbook (pinned at 0.5.4) running `rustdoc` by name; recheck after
upgrading mdbook.

### Duplicate crates

`build_book.sh` prints this warning when the `examples/` build contains a crate
more than once:

```text
Warning: Crate(s) built more than once in examples/: <names>. Code blocks cannot use them directly; see README.md (Duplicate crates).
```

Usually there are two versions of the crate, often pulled in indirectly by
external crates; sometimes one version is built twice with different features
(for example, once for a build script). `build_book.sh` passes no `--extern` for
these crates and continues. Libraries that depend on them still work, so the
warning is harmless unless a code block names one of them directly; that block
fails with `E0433` (cannot find module or crate).

To find out which packages pull in each copy, run these from the repository
root:

```bash
cargo tree --manifest-path examples/Cargo.toml --duplicates
cargo tree --manifest-path examples/Cargo.toml --invert <crate>@<version>
```

If `--duplicates` lists nothing for the crate, it is one version with two
feature sets; `cargo tree --manifest-path examples/Cargo.toml --invert <crate>
--edges features` shows which features each dependent enables.

To fix a failing code block:

- If your own packages require different versions, use the same requirement in
  each `Cargo.toml`, then run `cargo update --manifest-path examples/Cargo.toml
  -p <crate>` and commit `examples/Cargo.lock`.
- If an external crate pulls in another version that you cannot align, do not
  name the crate in the code block: use it through a workspace library that
  re-exports it (`pub use <crate>;`), or mark the block ` ```rust,ignore `.

## Compile-fail examples

Single-file `std`-only snippets whose compiler diagnostics should be captured
and shown in lessons live in `compile-fail/` (outside `examples/`, so
`cargo build --workspace` and `scripts/check_examples.sh` ignore them).

### Add or update a compile-fail example

1. Create `compile-fail/<name>.rs` using Rust edition 2024. Include `fn main()`
   (unless the file sets `#![crate_type = "lib"]`) so diagnostic line numbers
   match the source file; unlike `rustdoc`, `rustc` does not wrap snippets or
   strip `# ` lines.
2. Run `scripts/update_compile_errors.sh`. It runs `rustc --edition 2024
   --emit=metadata` on each `compile-fail/*.rs` file (skipping codegen and
   linking), fails if any file compiles without error, and writes plain-text
   diagnostics with relative paths to `compile-fail/<name>.stderr`.
3. Review `compile-fail/<name>.stderr` and commit both `<name>.rs` and
   `<name>.stderr`.

### Include a compile-fail example in a lesson

Include the source in a ` ```rust,ignore ` block (so `scripts/build_book.sh`
does not spend time compiling it during `mdbook test`) and the captured output
in a ` ```text ` block:

````markdown
```rust,ignore
{{#include ../compile-fail/my-error.rs}}
```

```text
{{#include ../compile-fail/my-error.stderr}}
```
````

Capturing errors is on-demand: `scripts/check_examples.sh` and
`scripts/build_book.sh` do not recompile `compile-fail/*.rs` or diff `.stderr`
files. Re-run `scripts/update_compile_errors.sh` after editing a `.rs` file or
upgrading the Rust toolchain when updated diagnostics are desired.
