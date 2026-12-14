# Build

## Pre-requisites

Run `scripts/check_prereqs.sh` from the repository root first. It reports each
prerequisite and exits with status 1 if anything is missing or mismatched.

The development and build environment is **macOS** with
[Homebrew](https://brew.sh/) (`brew`) installed. Linux and Windows are not
supported. Homebrew requires the Xcode Command Line Tools, which provide `git`.
The scripts assume the macOS versions of standard command-line utilities
(`mktemp`, `diff`, `chmod`, …).

Install the tools. Use the mdbook, mdbook-quiz, and mdbook-linkcheck2 versions
pinned in `TOOL_VERSIONS` at the top of `scripts/common.sh`:

```bash
brew install bash rustup graphviz shellcheck jq # jq is also in macOS 15+
rustup toolchain install stable --profile minimal
cargo +stable install mdbook --version <version> --locked
cargo +stable install mdbook-quiz --version <version> --locked
cargo +stable install mdbook-linkcheck2 --version <version> --locked
```

Homebrew's `rustup` is keg-only: put `$(brew --prefix rustup)/bin` and
`~/.cargo/bin` on your `PATH`. The scripts run under `/usr/bin/env bash` and
need Bash 5 or newer, so Homebrew's `bash` must precede `/bin/bash` (Bash 3.2)
on your `PATH`.

Enable the repository's Git hooks once per clone, from the repository root:

```bash
git config core.hooksPath scripts/git-hooks
```

Other scripts first check the tools listed at the top of `scripts/common.sh`,
the single source of truth: `TOOL_VERSIONS` (exact versions) and
`REQUIRED_TOOLS` (any version). On failure it points here. After installing a
different mdbook, mdbook-quiz, or mdbook-linkcheck2 version, update
`TOOL_VERSIONS`; after upgrading mdbook, also recheck [how `build_book.sh` tests
code blocks](#how-build_booksh-tests-code-blocks).

## Build and check

All scripts live in `scripts/`, work from any directory, and take no arguments: one script per use case.

| Script                              | Use when                                                      | Effect                                                                                                                                                                                                                                                                              |
| ----------------------------------- | ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `scripts/build_book.sh`             | You changed `src/`, `examples/`, `compile-fail/`, `diagrams/`, `quizzes/` | Render `diagrams/` to `src/diagrams/`, build the `examples/` workspace (dev profile), test the book’s Rust code blocks (edition 2024), then build the book and check local links. Writes only `src/diagrams/`, `examples/target/`, and `book/`. |
| `scripts/check_prereqs.sh`          | Before setting up or using the project                                    | Check the required tools, their versions where pinned, and the active stable Rust toolchain; report every prerequisite.                                                                                                                                     |
| `scripts/check_examples.sh`         | You added or changed code in `examples/`                                  | Build every target of the `examples/` workspace, run its tests, then run every binary and compare its exit status and stdout with its [expected files](#expected-output). Compiler warnings do not fail it.                                                 |
| `scripts/update_example_outputs.sh` | You changed an example’s output on purpose, or added a binary             | Run every binary and write its stdout to its expected file, if it exits with the expected status. Review the diff.                                                                                                                                          |
| `scripts/update_compile_errors.sh`  | You added or changed code in `compile-fail/`                            | Compile every `compile-fail/*.rs` with `rustc --emit=metadata` and write its diagnostics to `<name>.stderr`, failing if any snippet compiles without error. Review the diff.                                                                                |
| `scripts/lint_scripts.sh`           | You added or changed a shell script                           | Run ShellCheck on every shell script in `scripts/`, including Git hooks. Fails on any finding. See [Edit a shell script](#edit-a-shell-script).                                                                                                                                     |
| `scripts/check_all.sh`              | Before committing or pushing                                  | Run `lint_scripts.sh`, `check_examples.sh`, and `build_book.sh`, stopping at the first failure.                                                                                                                                                                                     |
| `scripts/git-hooks/pre-commit`      | Not run directly: Git runs it on `git commit`                 | If the commit touches `scripts/` or `.shellcheckrc`, run `lint_scripts.sh`.                                                                                                                                                                                                         |
| `scripts/common.sh`                 | Not run directly: sourced by the other scripts                | Tool lists you edit by hand (`TOOL_VERSIONS`, `REQUIRED_TOOLS`), then shared setup: reject arguments, check tools, change to the repository root, create a temporary directory removed on exit. Also runs example binaries for `check_examples.sh` and `update_example_outputs.sh`. |

Build the book only with `scripts/build_book.sh`. Plain `mdbook build` or
`mdbook serve` does not render `diagrams/`, so on a fresh clone the images are
missing.

Open `book/html/index.html` in a browser (`open book/html/index.html`).

The link checker fails the build for missing local targets, including Markdown
files not listed in `src/SUMMARY.md`. It also checks local images. It does not
check external URLs or section fragments such as `#syntax`. HTML may already
have been written when link checking fails.

To preview while writing, run `mdbook serve --open`: it rebuilds and reloads on
every save, and builds even while code blocks fail. It skips the tool checks,
the diagrams, the examples build, and the tests: run `scripts/build_book.sh`
once first (so `src/diagrams/` exists) and again after changing a diagram, and
before committing.

## Shell Scripts for Build / Check Tasks

Keep shell scripts in `scripts/` and start each with:

```bash
#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
```

Keep Git hooks in `scripts/git-hooks/` and start each with:

```bash
#!/usr/bin/env bash
# <descript of hook>
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../common.sh"
```

`common.sh` rejects arguments, checks tools, changes to the repository root, and
provides `TMP_DIR`, so other scripts need not do these in their own code.

After adding or changing a script, run `scripts/lint_scripts.sh` and fix every
finding; the pre-commit hook enforces this, but `git commit --no-verify` skips
it. Do not pass flags to `shellcheck` on the command line; put project-wide
settings in `.shellcheckrc`. Suppress a finding only when it is a false
positive, with `# shellcheck disable=SCxxxx` on the line above the offending
command and a comment explaining why.
