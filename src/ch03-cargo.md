# Rust Build System

{{#quiz ../quizzes/ch03-cargo.toml}}

Cargo (`cargo`) is Rust's package manager, and it is included in Rust
installations by default.

> [!NOTE]
> - Cargo terminology at <https://doc.rust-lang.org/cargo/appendix/glossary.html>
> - Cargo reference at <https://doc.rust-lang.org/cargo/>

## Common Cargo Commands

Run these commands in a package directory or a workspace root. The sections
below explain the concepts.

| Command                          | Effect                                                              |
| -------------------------------- | ------------------------------------------------------------------- |
| `cargo new demo`                 | Create binary package `demo/` (`src/main.rs`) and a Git repository. |
| `cargo new --lib demo`           | Same, but a library package (`src/lib.rs`).                         |
| `cargo init`                     | Make the current directory a binary package.                        |
| `cargo init --lib`               | Make the current directory a library package.                       |
| `cargo check`                    | Find errors without code generation; faster than `cargo build`.     |
| `cargo build`                    | Build the *lib* and *bin* targets.                                  |
| `cargo run`                      | Build and run the binary. Put program arguments after `--`.         |
| `cargo run --bin second`         | Build and run binary `second`, if there are several.                |
| `cargo run --example one`        | Build and run example `one`.                                        |
| `cargo test`                     | Build and run unit, integration, and doc tests.                     |
| `cargo test --test one`          | Build and run only integration test `one`.                          |
| `cargo bench`                    | Build and run benchmarks.                                           |
| `cargo bench --bench one`        | Build and run only benchmark `one`.                                 |
| `cargo build --release`          | Build with the `release` profile into `target/release/`.            |
| `cargo build --profile <name>`   | Build with profile `<name>`.                                        |
| `cargo add foobar`               | Add `foobar` to `[dependencies]`, requiring its latest version.     |
| `cargo add foobar@0.1.12`        | Add `foobar` with version requirement `0.1.12`.                     |
| `cargo add --dev foobar`         | Add `foobar` to `[dev-dependencies]`.                               |
| `cargo add foobar --git <url>`   | Add a Git dependency; `--rev 9f9f693` pins a commit.                |
| `cargo remove foobar`            | Remove `foobar` from the manifest.                                  |
| `cargo tree`                     | Show the dependency graph.                                          |
| `cargo tree --duplicates`        | List crates resolved to more than one version.                      |
| `cargo update`                   | Update `Cargo.lock` within the requirements in `Cargo.toml`.        |
| `cargo update foobar`            | Update only `foobar` in `Cargo.lock`.                               |
| `cargo build --locked`           | Fail instead of creating or changing `Cargo.lock`.                  |
| `cargo build --offline`          | Build without network access, using only downloaded crates.         |
| `cargo build --frozen`           | Same as `--locked --offline`.                                       |
| `cargo new adder_lib`            | In the workspace root: create a package and add it to `members`.    |
| `cargo build --workspace`        | Build all members.                                                  |
| `cargo build -p adder_lib`       | Build only member `adder_lib`.                                      |
| `cargo build -vv`                | Build with very verbose output, including build script output.      |
| `cargo install ripgrep`          | Install the binaries of crate `ripgrep` into `~/.cargo/bin/`.       |
| `cargo install --locked ripgrep` | Same, but use the crate's published `Cargo.lock`.                   |
| `cargo install --path .`         | Install the binaries of the current package.                        |
| `cargo install --list`           | List installed crates and their binaries.                           |
| `cargo uninstall ripgrep`        | Remove the binaries of `ripgrep`.                                   |
| `cargo --list`                   | List built-in and custom commands.                                  |

`cargo new` and `cargo init` skip the Git repository when run inside an existing
one; `--vcs none` disables it.

## Crates

A Rust **crate** is a unit of compilation in Rust. There are two kinds:
**library** and **binary** (i.e., executable).

## Packages

A Cargo package (aka project) is a directory containing source files and a
`Cargo.toml` *manifest* file with some build configuration. A Cargo package
contains one or more Cargo **targets** (not to be confused with the `target/`
directory, or *target triples*). A target is a build configuration that
corresponds to a *crate*. Cargo understands five types of targets:

| Type      | What it builds                 |
| --------- | ------------------------------ |
| *lib*     | A library.                     |
| *bin*     | An executable program.         |
| *test*    | An integration test.           |
| *example* | An example program or library. |
| *bench*   | A benchmark.                   |

A package has at most one *lib* target and any number of other targets. Cargo
also compiles a [build script](#build-scripts), if present, as a separate
target.

Cargo uses conventions heavily to reduce the amount of configuration required in
the manifest. Only the package `name` is required; `version` defaults to
`0.0.0`. Without `edition`, Cargo uses the 2015 edition and warns, so set it
too. Cargo can auto-discover the targets.

File: *Cargo.toml*

```toml
[package]
name = "demo"
version = "0.1.0"
edition = "2024"
```

Directory tree:

```text
.
|-- Cargo.toml                 # The manifest
|-- Cargo.lock                 # The dependency lockfile
|-- src/
|   |-- lib.rs                 # A library crate named "demo"
|   |-- main.rs                # A binary crate named "demo"
|   `-- bin/
|       |-- second.rs          # A binary crate named "second"
|       `-- third/
|           `-- main.rs        # A binary crate named "third"
|-- tests/
|   |-- one.rs                 # A test crate named "one"
|   `-- two/
|       `-- main.rs            # A test crate named "two"
|-- examples/
|   |-- one.rs                 # An example crate named "one"
|   `-- two/
|       `-- main.rs            # An example crate named "two"
`-- benches/
    |-- one.rs                 # A benchmark crate named "one"
    `-- two/
        `-- main.rs            # A benchmark crate named "two"
```

## Targets, Crates, Artifacts

*Generally*, one target corresponds to one crate, and one crate corresponds to
one artifact. For example, if we run `cargo build`, then:

- target `src/lib.rs` -> library crate `demo` -> artifact `target/debug/libdemo.rlib`
- target `src/main.rs` -> binary crate `demo` -> artifact `target/debug/demo`

**Nuance #1: One target can be compiled in different ways.** For example, if
`lib.rs` has a submodule annotated with `#[cfg(test)]`:

- `cargo build` compiles the library without that submodule.
- `cargo test` builds and runs a test harness for the library with `#[cfg(test)]`
  code enabled. It does not extract the test modules into a separate crate.

**Nuance #2: One crate can produce multiple artifacts.** For example, if we put
the following in `Cargo.toml`:

```toml
[lib]
crate-type = ["rlib", "cdylib"]
```

then the *lib* target, corresponding to the *lib* crate, will produce two
artifacts: a Rust library (`.rlib`), and a C-compatible dynamic library
(`.so`/`.dylib`/`.dll`).

## Profiles

> [!NOTE]
> More information: <https://doc.rust-lang.org/cargo/reference/profiles.html>

When compiling a crate with `rustc`, one can configure several aspects, such as
the level of debug symbols and the optimization level. A Cargo **profile** is a
collection of compiler settings.

Cargo has 4 built-in profiles: `dev`, `release`, `test`, and `bench`. The
profile is automatically chosen based on which command is being run if a
profile is not specified on the command line. For example:

- `cargo build` uses the `dev` profile.
- `cargo build --profile release` uses the `release` profile.
- `cargo test` uses the `test` profile.
- `cargo bench` uses the `bench` profile.

We can customize a built-in profile or create a new one. See the reference above.

## Dependencies

Most non-trivial Rust projects use third-party libraries (aka dependencies).
[crates.io](https://crates.io/) is Rust's default package registry. To add a
library crate such as `foobar` from crates.io, add it to `Cargo.toml`:

```toml
[dependencies]
foobar = "0.1.12"
```

To use a Git repository instead, specify its URL. Optionally select a commit
with `rev` (or a `branch` or `tag`); without one, Cargo uses the default branch
and records the commit in `Cargo.lock`:

```toml
[dependencies]
foobar = { git = "https://github.com/owner/foobar.git", rev = "9f9f693" }
```

Run `cargo build` to resolve and compile the dependencies.

A version in `Cargo.toml` is a **version requirement**. A bare version is a
*caret* requirement: Cargo may select any semver-compatible version. For
example, `0.1.12` means `>=0.1.12, <0.2.0`, and `1.2.3` means `>=1.2.3, <2.0.0`.
Other forms are *tilde* (`~1.2.3`), *wildcard* (`1.*`), and *comparison*
(`>=1.2, <1.5`) requirements. See [Specifying Dependencies][cargo-deps].

[cargo-deps]: <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>

### The `Cargo.lock` file

> [!NOTE]
> [Why have `Cargo.lock` in version control](https://doc.rust-lang.org/cargo/faq.html#why-have-cargolock-in-version-control)

Cargo commands that perform dependency resolution generally create `Cargo.lock`
if it is missing and update it when needed to reflect changes to `Cargo.toml`.

`Cargo.lock` records resolved dependency versions and sources, helping others
reproduce the same dependency resolution. Check it into version control.

- Change version requirements in `Cargo.toml` when needed.
- Use `cargo update` or `cargo update <package>` to update the lockfile within
  those requirements.
- Test the result and commit the updated `Cargo.lock`.

Build and test commands normally use the versions recorded in `Cargo.lock`, but
may update it if needed. Use `--locked` to fail instead if the lockfile is missing
or needs to change. `--offline` stops Cargo from using the network; `--frozen`
combines both.

## Workspaces

A Cargo **workspace** is a set of packages that share a `Cargo.lock` and
`target` output directory. We use them when we want to develop multiple related
packages in tandem. A Cargo workspace has a `Cargo.toml` workspace *manifest*,
typically:

File: *workspace/Cargo.toml*

```toml
[workspace]
resolver = "3"
members = ["adder_lib", "adder_bin"]
```

Only `[workspace]` is required. This is a *virtual* workspace: its manifest has
no `[package]` section, so no edition implies a resolver. Set `resolver`
explicitly; otherwise Cargo uses resolver `"1"` and warns. Resolver `"3"` is the
default for edition 2024.

The workspace manifest can set some metadata that member packages can inherit:

File: *workspace/Cargo.toml*

```toml
[workspace.package]
version = "0.1.0"
edition = "2024"
```

File: *workspace/adder_lib/Cargo.toml*

```toml
[package]
name = "adder_lib"
version.workspace = true
edition.workspace = true
```

One member package can depend on another:

File: *workspace/adder_bin/Cargo.toml*

```toml
[package]
name = "adder_bin"
version.workspace = true
edition.workspace = true

[dependencies]
adder_lib = { path = "../adder_lib" }
# ^--- must match the dependency package's "name" field
```

To use a different key, rename the dependency:
`adder = { path = "../adder_lib", package = "adder_lib" }`. The code then refers
to it as `adder`.

File: *workspace/adder_bin/src/main.rs*

```rust,ignore
fn main() {
    let x: u32 = 100;
    let y: u32 = adder_lib::add_some(x);
    println!("x={x}; y={y}");
}
```

When run from the workspace root, commands such as `cargo build` and `cargo test`
operate on the workspace's default members. Without an explicit
`workspace.default-members`, a virtual workspace defaults to all members; a
workspace with a root package defaults to that package. Use `--workspace` to
select all members. For example:

```sh
$ cargo build --workspace
   Compiling adder_lib v0.1.0 (/Users/parijat/tmp/workspace/adder_lib)
   Compiling adder_bin v0.1.0 (/Users/parijat/tmp/workspace/adder_bin)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.37s
```

From any directory in the workspace, we can restrict commands to a specific
package:

```sh
$ cargo build -p adder_lib # or, --package adder_lib
   Compiling adder_lib v0.1.0 (/Users/parijat/tmp/workspace/adder_lib)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.36s
```

## External Dependencies

Multiple member packages can depend on the same external crate. Cargo unifies
dependency versions when their requirements permit it. Otherwise, it selects
one version per semver-compatible range; it never selects two versions from the
same range.

For example, suppose one package specifies `rand = "0.8.0"` and another
specifies `rand = "0.8.1"`. Cargo can select one version satisfying both
requirements, such as `0.8.1` or a later compatible release. If one specifies
`rand = "0.7.0"` and the other `rand = "0.8.0"`, their requirements are
incompatible, so Cargo uses a different version for each package.

To keep one requirement for all members, declare it once in the workspace
manifest and inherit it in each member:

File: *workspace/Cargo.toml*

```toml
[workspace.dependencies]
rand = "0.8.5"
```

File: *workspace/adder_bin/Cargo.toml*

```toml
[dependencies]
rand.workspace = true
# or, to add features: rand = { workspace = true, features = ["small_rng"] }
```

## Build Scripts

> [!NOTE]
> Reference: <https://doc.rust-lang.org/cargo/reference/build-scripts.html>

If there is a `build.rs` file in the package root directory, Cargo will compile
and execute it just before building a package, and re-run it if any of the files
in the package change (by default). This code can then do tasks such as:

- compile third-party non-Rust code;
- perform platform-specific configuration (e.g., choosing a C library to link
  to depending on the OS);
- generate code from specs (e.g., parser generators)

See the reference above on how to create build scripts.

## Installing binaries with `cargo install`

The `cargo install` command allows you to install and use **binary** crates
locally. This isn’t intended to replace system packages; it’s meant to be a
convenient way for Rust developers to install tools that others have shared on
[crates.io](<https://crates.io>).

By default, `cargo install` ignores the crate's published `Cargo.lock` and
resolves the newest compatible dependencies. A new dependency release can then
break the build or change behavior. Use `cargo install --locked <crate>` to
build with the versions the author tested.

## Custom Cargo Commands

If a binary in `$PATH` is named `cargo-something`, it can be run as
`cargo something`. Custom commands like this are also listed by `cargo --list`.
