# parijat-rust-refresher

A refresher for the Rust programming language and ecosystem, for personal use,
built using mdbook, graphviz (for diagrams), and mdbook-quiz (for tests).

## Project structure

| Path                  | Purpose                                                                     |
| --------------------- | --------------------------------------------------------------------------- |
| `book.toml`           | mdBook configuration.                                                       |
| `rust-toolchain.toml` | Selects the `stable` Rust toolchain.                                        |
| `.shellcheckrc`       | ShellCheck configuration for project build and check scripts.               |
| `src/`                | Book source.                                                                |
| `diagrams/`           | Graphviz DOT sources for the book’s diagrams.                               |
| `src/diagrams/`       | SVGs rendered from `diagrams/` by `scripts/build_book.sh`.                  |
| `quizzes/`            | `mdbook-quiz` TOML files.                                                   |
| `examples/`           | Non-inline [code examples](CODE_EXAMPLES.md) included in lessons.           |
| `compile-fail/`       | Standalone [compile-fail examples](CODE_EXAMPLES.md#compile-fail-examples). |
| `scripts/`            | [Build and check](BUILD.sh) scripts                                         |
| `book/`               | Build output (ignored by Git).                                              |

Note:

1. Building: after changing `src/`, `quizzes/`, `examples/': run
   `scripts/build_book.sh`. HTML in `book/html/`, link-check cache in
   `book/linkcheck2/`.
1. `src/*.md` files: any `.md` file in `src/` that is NOT linked to from
   `SUMMARY.md` will NOT be included in the book output. Such files are
   orphans---temporary files or leftovers from a re-org of a book source, and
   should be removed.
2. `src/diagrams`: lessons link to `diagrams/<stem>.svg`

## Quizzes

1. Put a TOML file under `quizzes/`. Use a `[[questions]]` entry per question.
   Copy a starter of the same type: `Tracing` for program behavior,
   `MultipleChoice` for distinctions, or `ShortAnswer` for an exact, unambiguous
   result. Explain the answer in `context`.
2. Preserve an existing question’s `id` when editing it. For a **new** question,
   delete any copied `id`; the plugin writes a new UUID on build. Commit newly
   generated IDs with the quiz. The starters already have IDs.
3. Place `{{#quiz ../quizzes/your-topic.toml}}` below the lesson or section
   heading. Use standalone, deterministic, edition-independent tracing programs:
   this plugin invokes `rustc` without an edition flag. Put edition-sensitive
   examples and open-ended repairs in Markdown instead. Hide sample solutions
   and rubrics in `<details>` and test the Rust fences with
   `scripts/build_book.sh`.
4. Build, check, and try the quiz in a browser. Confirm you can find its review
   links before answering.

## Code Examples

Small code snippets and even single file code examples that don't require
external crates should be included **in-line** in the mdbook source. Sometimes,
we need multi-file code examples or standalone snippets with captured compiler
errors/program outputs. See [CODE EXAMPLES](CODE_EXAMPLES.md) for instructions
on how to create and test code in `examples/` and `compile-fail/`, and how to
include them.

## Illustrations

Draft Graphviz DOT by hand or with an LLM. Put each file directly in
`diagrams/`, with a topic prefix, such as `ownership-move.dot`. Always use a
white background and dark text: set `graph [bgcolor="white"]` and keep text and
lines black or dark gray, so the diagram stays readable in dark themes. Use
readable labels and clear arrows.

In a lesson, link to the rendered SVG:
`![Description](diagrams/ownership-move.svg)`. Run `scripts/build_book.sh`: it
renders every DOT file to `src/diagrams/`, then builds the book. `mdbook serve`
does not render diagrams. Preview the chapter at reading width in both light
and dark themes. Commit only the DOT file; the SVGs are generated.
