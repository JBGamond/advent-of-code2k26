# Day 03: Rust notes

Code: `src/bin/day03.rs`. Run with `cargo run --bin day03`, test with `cargo test --bin day03`.

## Concepts

### Parsing with iterators: `lines`, `chars`, `map`, `collect`
```rust
fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}
```
- `.lines()` and `.chars()` return **lazy iterators**: nothing is computed until something consumes them (here, `collect`).
- `.map(f)` transforms each element. Rust has no `reduce`; the equivalent is `fold` (day 01). Use `map` when each input gives one output, `fold` when many values collapse into one.
- `|x| expr` is a **closure** (a lambda): `|c| c == '#'` is `c => c == '#'` in JS.
- `collect()` is generic: it can build a `Vec`, a `HashSet`, a `String`, … Rust picks the target type from context. The outer one is fixed by the return type `Vec<Vec<bool>>`, and the inner one is inferred from it.
- No `return` and no trailing `;` on the last expression: that expression is the function's value.

### `usize` vs `isize`, and `as`
- `usize` is **unsigned**: it is what indexing wants, but `0 - 1` panics in debug builds (overflow).
- `isize` is the signed twin. Use it when a coordinate can legitimately go negative (rotated squares have corners to the left of / above the grid).
- `x as isize` / `x as usize` converts between them. `as` never fails; it wraps silently if the value doesn't fit. So only cast to `usize` **after** checking `>= 0`.

### Safe indexing: `get`, `Option`, `and_then`, `copied`, `unwrap_or`
```rust
fn is_tree(grid: &[Vec<bool>], r: isize, c: isize) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    grid.get(r as usize)
        .and_then(|row| row.get(c as usize))
        .copied()
        .unwrap_or(false)
}
```
- `grid[i]` **panics** when `i` is out of range. `grid.get(i)` returns an `Option<&T>`: `Some(&value)` or `None`.
- `.and_then(f)` chains two fallible steps: if the first is `Some(x)` it calls `f(x)` (which itself returns an `Option`); if it is `None`, it stays `None` without calling `f`.
- `.copied()` turns `Option<&bool>` into `Option<bool>` (works for `Copy` types).
- `.unwrap_or(default)` extracts the value, or uses `default` for `None`.
- `return` is for **early** exits (like the negative check). On the last line it is redundant, and clippy flags it (`needless_return`).

### Slices: `&[T]` instead of `&Vec<T>`
`fn is_tree(grid: &[Vec<bool>], ...)` accepts any borrowed sequence of rows. Callers pass `&grid` (a `&Vec<Vec<bool>>`) and Rust converts it automatically (deref coercion). Prefer `&[T]` over `&Vec<T>` in function parameters.

### Returning an iterator: `impl Iterator`
```rust
fn trees(grid: &[Vec<bool>]) -> impl Iterator<Item = (isize, isize)> + '_ {
    grid.iter().enumerate().flat_map(|(r, row)| {
        row.iter()
            .enumerate()
            .filter(|&(_, &tree)| tree)
            .map(move |(c, _)| (r as isize, c as isize))
    })
}
```
- `impl Iterator<Item = T>` means "some iterator that yields `T`", without spelling out its (very long) real type.
- `+ '_` says the iterator **borrows** from `grid`, so it can't outlive it.
- `.enumerate()` yields `(index, element)` pairs.
- `.flat_map(f)` is `map` followed by flattening: each row produces several coordinates and they end up in one flat stream. A plain `map` would give an iterator of iterators.
- `|&(_, &tree)| tree` is a **pattern in a closure parameter**: `&` strips a reference, `_` ignores a value. `filter` hands the closure a reference to each item, hence the extra `&`.
- `move` copies `r` into the inner closure. Without it the closure would borrow `r`, which is gone by the time the iterator is consumed.
- Consuming it is just `for (r, c) in trees(&grid) { ... }`: the pair is destructured right in the loop header.

### Ranges and numeric helpers
- `0..n` excludes `n`; `1..=n` includes it. Both are iterators, so `for k in 1..size` works directly.
- `a.min(b)` and `a.max(b)` are methods on numbers: `grid.len().max(grid[0].len())`.

### Mutable counter and loops
`let mut count = 0;` then `count += 1;`. Without `mut` the compiler refuses the second line: bindings are immutable by default. `continue` skips to the next loop iteration (it was used before `trees` made it unnecessary).

### Table-driven tests
```rust
const EXAMPLES: &[(&[&str], usize)] = &[
    (&["#...#", ".....", "#...#"], 1),
    // ...
];

#[test]
fn part1_examples() {
    for (rows, expected) in EXAMPLES {
        let input = rows.join("\n");
        assert_eq!(part1(&input), *expected, "map:\n{input}");
    }
}
```
- `const` defines a compile-time value. The type `&[(&[&str], usize)]` reads: "a slice of pairs (slice of string slices, number)".
- `rows.join("\n")` glues the rows into one `String`, so no `\n` escapes by hand.
- `for (rows, expected) in EXAMPLES` destructures each pair. Iterating over references gives `&usize`, so `*expected` **dereferences** it to compare with a `usize`.
- The last arguments of `assert_eq!` are a format string shown on failure (`{input}` interpolates a variable), so you see which map failed.
- Several cases in one `#[test]` keep the list easy to extend; the downside is that the first failure stops the loop.

### `todo!()` for skeletons
`todo!()` type-checks as any type but panics when executed. Useful to get a function signature and its tests compiling before the body exists. Unused variables then trigger a warning (`_grid` silences it).

### Tooling
- `cargo clippy` flagged `needless_return` and dead code (`is_tree` before it was used).
- `cargo fmt` fixes indentation and trailing spaces. It reformats **every** file in the crate, so check `git diff` afterwards.
