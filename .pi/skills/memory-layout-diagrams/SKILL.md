---
name: memory-layout-diagrams
description: Draft, revise, and verify Graphviz memory layout diagrams (stack frames, heap allocations, pointers at chosen program points) for Rust Refresher lessons.
---

# Memory layout diagrams

A memory layout diagram shows the stack frames, heap allocations, and pointers
of a program at chosen points. It makes visible what a move, copy, borrow, or
drop does to memory.

## Draft

- Read `README.md` (section "Illustrations" for general DOT rules) and the
  lesson. Ask if the target code or points are unclear.
- Propose the points and what each shows. Refine in chat; write only when asked.
- Use only concepts the lesson has taught so far.

## Conventions

1. In the code block, mark each point with a comment `// L1`, `// L2`, … at
   the end of a line. The diagram shows the state after that line.
2. Draw one `cluster` per point, labelled with the point and its line of code.
   Order clusters left to right with `rankdir=LR` and an invisible edge
   (`[style=invis]`) from each cluster to the next.
3. Draw each stack frame and each heap allocation as one node with an
   HTML-like table label (`shape=plain`). A frame has a header `Stack: <fn>`
   and one row per variable: name, then value. A pointer value is `●`. A heap
   node has a header `Heap` and one cell per element.
4. Draw a pointer as an edge between table cells, using `port`s:
   `f1:s1 -> h1:start`.
5. Show a moved variable in gray, with its name struck out and value `moved`.
   Show freed heap memory as a gray, dashed table headed `Heap (freed)`.
   Show a variable that went out of scope as a blank row with no border, in its
   old position (see below).
6. Keep each diagram to two or three points and a few variables.
7. Always use a white background (`graph [bgcolor="white"]`) and black or dark
   gray text and lines.

One point:

```dot
digraph ownership_move {
    graph [rankdir=LR, bgcolor="white", fontname="Helvetica"];
    node  [shape=plain, fontname="Helvetica", fontsize=11];
    edge  [arrowsize=0.7];

    subgraph cluster_l1 {
        label=<<b>L1</b> <font face="Courier">let s1 = String::from("hi");</font>>;
        labeljust=l; style=dashed; color="gray60";
        f1 [label=<<table border="0" cellborder="1" cellspacing="0" cellpadding="4">
            <tr><td colspan="2" bgcolor="gray90"><b>Stack: main</b></td></tr>
            <tr><td>s1</td><td port="s1">●</td></tr></table>>];
        h1 [label=<<table border="0" cellborder="1" cellspacing="0" cellpadding="4">
            <tr><td colspan="2" bgcolor="lightyellow"><b>Heap</b></td></tr>
            <tr><td port="start">h</td><td>i</td></tr></table>>];
        f1:s1 -> h1:start;
    }
}
```

Moved variable row:
`<tr><td><font color="gray40"><s>s1</s></font></td><td><font color="gray40">moved</font></td></tr>`.

Freed heap table:
`<table border="1" style="dashed" cellborder="0" cellspacing="0" cellpadding="4" color="gray40">`.

Out-of-scope variable row (keeps a port for the freed heap table):
`<tr><td border="0" port="a"></td><td border="0"></td></tr>`. Link it with
`f2:a -> h2a [style=invis];`. An invisible edge from the whole frame
(`f2 -> h2a`) lets Graphviz put the freed table above live ones; `ordering=out`
and `rank=same` do not fix this.

Several frames (a call in progress): draw one stack table, with a gray header
row per frame, caller first (`Stack: main`, then `Stack: plus_one`). Separate
frame nodes in one cluster are laid out side by side or in either order.

Several points on one line, such as the drops at a `}`: mark the line
`// L2: … ; L3: …`, and say in each cluster label what happens at that step,
for example `L2 } first: drop b`.

If a cluster has no pointer edge, add an invisible edge from the frame to the
heap node to keep the heap to the right of the stack.

## Place

- Save as `diagrams/<topic>-<name>.dot`, such as `diagrams/ownership-move.dot`.
- Link from the lesson, after the code block:
  `![Description](diagrams/<topic>-<name>.svg)`.
- Commit only the DOT file; SVGs are generated.

## Verify

- Render to PNG in `/tmp` (`dot -Tpng <file> -o /tmp/<name>.png`) and view it.
  Check cluster order, arrow routing, and legibility; fix and re-render.
- Run `scripts/build_book.sh` from the root. Report the build result.
