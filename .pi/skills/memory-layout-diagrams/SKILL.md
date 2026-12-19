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
2. Draw one `cluster` per point, labelled with the point ID only (`<b>L1</b>`,
   `<b>L2</b>`, …)—do not put code snippets or notes after the `Lx` header.
   Stack the clusters top to bottom, L1 first, in two aligned columns: stack
   frames on the left, heap allocations on the right (see "Vertical layout").
3. Draw each stack frame and each heap allocation as one node with an
   HTML-like table label (`shape=plain`). A frame has a header `Stack: <fn>`
   and one row per variable: name, then value. A pointer value is `●`. A heap
   node has a header `Heap` and one value row. By default, lay out tuples,
   arrays, strings, and `Vec` contents in a single cell---for example,
   `(10, false)`, `[1,1,1]`, `"Hello"`, and `[1,2,3]`. Split a collection or
   string into per-element cells only when an edge must point into an
   interior element (such as a slice).
4. Draw a pointer as an edge between table cells, using `port`s:
   `f1:s1 -> h1:start`.
5. Show a moved variable in gray, with its name struck out and value `moved`.
   Show freed heap memory as a gray, dashed table headed `Heap (freed)` with
   `—` in gray instead of stale prior values.
   Show a variable that went out of scope as a blank row with no border, in its
   old position (see below). Keep out-of-scope rows and their `Heap (freed)`
   tables in subsequent points to preserve a uniform grid across points.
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
        label=<<b>L1</b>>;
        labeljust=l; style=dashed; color="gray60";
        f1 [label=<<table border="0" cellborder="1" cellspacing="0" cellpadding="4">
            <tr><td colspan="2" bgcolor="gray90"><b>Stack: main</b></td></tr>
            <tr><td>s1</td><td port="s1">●</td></tr></table>>];
        h1 [label=<<table border="0" cellborder="1" cellspacing="0" cellpadding="4">
            <tr><td bgcolor="lightyellow"><b>Heap</b></td></tr>
            <tr><td port="start">"hi"</td></tr></table>>];
        f1:s1 -> h1:start;
    }
}
```

Moved variable row:
`<tr><td><font color="gray40"><s>s1</s></font></td><td><font color="gray40">moved</font></td></tr>`.

Freed heap table:
`<table border="1" style="dashed" cellborder="0" cellspacing="0" cellpadding="4" color="gray40">`,
with `<font color="gray40"><b>Heap (freed)</b></font>` and `<font color="gray40">—</font>` in the value cell(s).

Out-of-scope variable row (keeps a port for the freed heap table):
`<tr><td border="0" port="a"></td><td border="0"></td></tr>`. Link it with
`f2:a -> h2a [style=invis];`. An invisible edge from the whole frame
(`f2 -> h2a`) lets Graphviz put the freed table above live ones; `ordering=out`
and `rank=same` do not fix this.

Several frames (a call in progress): draw one stack table, with a gray header
row per frame, caller first (`Stack: main`, then `Stack: plus_one`). Separate
frame nodes in one cluster are laid out side by side or in either order.

Several points on one line, such as the drops at a `}`: mark the line
`// L2: … ; L3: …` in the code block, and label each cluster with its point ID
(`L2`, `L3`) only.

If a cluster has no pointer edge, add an invisible edge from the frame to the
heap node to keep the heap to the right of the stack.

## Vertical layout

With several points, keep `rankdir=LR` (pointers run left to right) and add:

1. `newrank=true` in `graph [...]`.
2. Before the clusters, one `rank=same` group per column, listing nodes
   bottom-up: last point first; within a point, last heap first.
3. A fixed-width label in every cluster, the same width in all clusters of
   the diagram, at least as wide as the widest label text:
   `label=<<table border="0" cellpadding="0" cellspacing="0"><tr><td width="250" align="left">…</td></tr></table>>;`
4. A minimum width on every stack table (`<table width="72" …>`), the same
   for all stack tables in the diagram, and likewise for all heap tables. Use
   the natural width of the widest one (`dot -Tjson`, see "Verify").

```dot
    graph [rankdir=LR, newrank=true, bgcolor="white", fontname="Helvetica"];
    …
    // List each rank bottom point first; dot draws the first-seen node lowest.
    { rank=same; f2; f1; }
    { rank=same; h2a; h2x; h1a; h1x; }

    subgraph cluster_l1 { … }
    subgraph cluster_l2 { … }
```

### Gotchas

- Do not switch to `rankdir=TB`: pointer edges then run downward, and the
  heap tables of one point sit side by side.
- Without `newrank=true`, `rank=same` across clusters is ignored or breaks the
  clusters.
- Invisible edges between frames of different points (`f1 -> f2`) do not
  set the vertical order, in either direction. Only the `rank=same` listing
  does, and only if it comes before the clusters.
- Every frame and every heap node must be in its column's `rank=same`
  group; a missing node can land in its own column.
- Dot centres each cluster on its contents. Different label or table widths
  shift clusters sideways; fixed widths (steps 3 and 4) prevent this.
- A label cell narrower than its text grows to fit, and that cluster becomes
  wider again; measure it.
- Table `width` reserves space only: the table keeps its natural size,
  centred in the column. This is intended.
- When a label or table gets wider, update the widths in all clusters.

## Place

- Save as `diagrams/<topic>-<name>.dot`, such as `diagrams/ownership-move.dot`.
- Link from the lesson, after the code block:
  `![Description](diagrams/<topic>-<name>.svg)`.
- Commit only the DOT file; SVGs are generated.

## Verify

- Render to PNG in `/tmp` (`dot -Tpng <file> -o /tmp/<name>.png`) and view it.
  Check cluster order, arrow routing, and legibility; fix and re-render.
- Check alignment numerically. All clusters must have the same x-range in
  `bb`, and all nodes in a column the same `width`:
  `dot -Tjson <file> | jq -r '.objects[] | select(.nodes) | "\(.name) \(.bb)"'`
  and
  `dot -Tjson <file> | jq -r '.objects[] | select(.width) | "\(.name) \(.width|tonumber*72)pt"'`.
  Ignore the `%N null` rows (the `rank=same` groups) and differences under
  1 pt. To find the natural widths and label widths (`lwidth`), run the same
  commands before adding fixed widths.
- Run `scripts/build_book.sh` from the root. Report the build result.
