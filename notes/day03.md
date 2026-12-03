# Day 3 — Foggy Forest

## Approach

A square is fully determined by its **top-left corner `(r, c)`** and its **side length `k`**. Its corners are:

```
(r, c)      (r, c+k)
(r+k, c)    (r+k, c+k)
```

So: for every cell, for every `k >= 1` that fits in the grid, check the 4 corners are all trees, and count.
Only axis-aligned ("grid-aligned") squares are counted, which matches the puzzle.

Bounds: `r + k < rows` and `c + k < cols`, so `k` goes up to `min(rows - r, cols - c) - 1`.
Sanity check: a 5x5 grid of all `#` gives 4*4 + 3*3 + 2*2 + 1*1 = 30.

## Rust concepts

### Grid as `Vec<Vec<bool>>`
`input.lines()` yields `&str` per row; `line.chars().map(|c| c == '#').collect()` turns a row into a
`Vec<bool>`. `collect()` picks the target type from the annotation (`Vec<Vec<bool>>`), which is why
the function's return type matters.

### Indexing with `usize`
Grid indices are `usize`, which is **unsigned**: `0 - 1` panics in debug builds (overflow).
Here we only ever add `k` to the corner, so we avoid subtraction, and check bounds *before* indexing.

### Ranges as iterators
`1..=max_k` is an inclusive range; it's an iterator, so `for k in 1..=max_k` works and so does
`(1..=max_k).filter(|&k| ...).count()` — the iterator version of "loop and increment a counter".

### `todo!()`
A macro that type-checks as any type but panics when run. Handy to get a skeleton compiling
before filling it in.

## Things to try

1. Implement `parse`.
2. Write the triple loop (`r`, `c`, `k`) in `part1` with a plain `for`, get the tests green.
3. Then refactor the innermost loop to `.filter(...).count()` and compare.
