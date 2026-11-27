# Modules

Rust crates crates contain a number of identifiers, naming constants, static variables, functions, types, traits and methods. Programmers like to group identifiers in hierarchical namespaces, and to make some identifiers private within the namespace or the crate. A Rust module provides means for doing this.

## Cheatsheet

1. When compiling a crate, the compiler starts with a crate *root* file (usually `src/lib.rs` for a library crate, and `src/main.rs` for a binary crate)
2. In the crate root file, one can declare a module `foo` with `mod foo;`. The compiler will look for the module's code in these places:
  - inline, within curly brackets replacing the semi-colon immediately following `mod foo`. That is: `mod foo { /* module code */ }`
  - in the file `src/foo.rs`.
  - in the file `src/foo/mod.rs`
3. In the module `foo`, one can declare a sub-module `bar` with `mod bar;`. The compiler will look for the sub-module's code:
  - inline, within curly braces replacing the semi-colon immediately following `mod bar`.
  - in the file `src/foo/bar.rs`
  - in the file `src/foo/bar/mod.rs`
4. One can refer to code in a module from anywhere within the same crate using paths. Suppose `mod bar` has a type `Baz`. Then, code elsewhere in the crate can refer to it using:
  - the absolute path `crate::foo::bar::Baz`
  - a relative path, using the keywords `super` if needed.
5. Within a scope, the `use` and `as` keywords creates shortcuts to items. For e.g., in a scope, `use crate::foo::bar::Baz` allows referring to just `Baz`, and `use crate::foo::bar::Baz as Zab` allows referring to `Zab`.
  - `use crate::foo::*` creates shortcuts to all items in `foo`.
  - `use crate::foo::{self, bar::Baz}` creates shortcuts to `foo` and to `Baz`.
6. Code within a module is "private" from its parent modules by default. A path or shortcut to an item will fail to compile unless that item and the path to it has been made public.
  - The keyword `pub` makes an item "public": reusable outside its module and even by other crates.
  - The keyword `pub(crate)` makes an item public to other code in the same crate.

## Example

Consider a crate with the code:

```rust
{{#include ../examples/ch04-modules/src/lib.rs}}
# fn main() {}
```
