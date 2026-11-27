# Modules

{{#quiz ../quizzes/ch04-modules.toml}}

Rust crates contain many identifiers that name constants, static variables, functions, types, traits, and methods. Programmers like to group identifiers in hierarchical namespaces, and to make some identifiers private within the namespace or the crate. Rust modules provide both.

## Cheat sheet

1. When compiling a crate, the compiler starts with a crate *root* file (usually `src/lib.rs` for a library crate, and `src/main.rs` for a binary crate)
2. In the crate root file, you can declare a module `foo` with `mod foo;`. The compiler looks for the module's code in these places:
   - inline, in curly brackets in place of the semicolon: `mod foo { /* module code */ }`
   - in the file `src/foo.rs`
   - in the file `src/foo/mod.rs`
3. In the module `foo`, you can declare a submodule `bar` with `mod bar;`. The compiler looks for the submodule's code:
   - inline, in curly brackets in place of the semicolon after `mod bar`
   - in the file `src/foo/bar.rs`
   - in the file `src/foo/bar/mod.rs`
4. You can refer to code in a module from anywhere within the same crate using paths. Suppose module `bar` defines a type `Baz`. Then code elsewhere in the crate can refer to it using:
   - the absolute path `crate::foo::bar::Baz`
   - a relative path, starting with `self` or `super` if needed
5. Within a scope, the `use` and `as` keywords create shortcuts to items. For example, in a scope, `use crate::foo::bar::Baz` lets you write `Baz`, and `use crate::foo::bar::Baz as Zab` lets you refer to it as `Zab`.
   - `use crate::foo::*` creates shortcuts to all items in `foo` visible from that scope
   - `use crate::foo::{self, bar::Baz}` creates shortcuts to `foo` and to `Baz`
6. Items in a module are *private* by default: only that module and its descendants (submodules, their submodules, and so on) can use them. So a module can use its ancestors' private items, but a parent module cannot use its children's private items. A path or shortcut to an item compiles only if the item and every module on the path are visible where the path is used: public, or private but declared in the current module or one of its ancestors. A top-level module is declared in the crate root, so the whole crate can use it even when it is private; mark it `pub` only for other crates.
   - The keyword `pub` makes an item *public*: usable outside its module and even by other crates
   - The keyword `pub(crate)` makes an item public to other code in the same crate

## Example

> [!NOTE]
> If a Rust crate has a name containing a hyphen (e.g., 'ch04-modules'), in Rust code we must replace the hyphens with underscores (e.g., 'ch04_modules').

Consider the library crate `ch04_modules`:

File: *ch04-modules/src/lib.rs*

```rust
{{#include ../examples/ch04-modules/src/lib.rs}}
# fn main() {}
```

Notes:

1. `eat_at_restaurant` can call `seat_at_table` using both an absolute and a relative path; `fix_incorrect_order` can call `serve_order` using a relative path starting with `super::`.
2. `seat_at_table` can call the private `add_to_waitlist` because both are in the same module. Code outside `front_of_house::hosting` cannot call `add_to_waitlist`. `fix_incorrect_order` can call `front_of_house::serving::serve_order` because the latter is declared `pub(crate)`. `take_order` in `front_of_house::hosting` can name `crate::back_of_house::Breakfast` although `back_of_house` is private, because `back_of_house` is declared in the crate root, an ancestor of `hosting`.
3. In `fix_incorrect_order`, a local closure `cook_order` shadows the function of the same name, so `self::cook_order()` names the function.
4. The declaration `pub use back_of_house::{Breakfast, current_breakfast}` (a) lets `eat_at_restaurant` refer to `Breakfast` and `current_breakfast` directly, and (b) with the extra `pub`, lets external crates use them as if they were declared at the top of the crate, and even though `back_of_house` is private.
5. The struct `Breakfast` is pub, but even then by default, all its fields are private. We have declared the `toast` field to be public, so external code can refer to it; its other field remains private. In contrast, declaring an enum `pub` makes all its variants public.

