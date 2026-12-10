# Day 9: Peaceful Parlor

## Problem
Grid of `#` (obstruction), `.` (damaged trace) and known traces
`| - F 7 L J`. Every trace connects in exactly two directions. Deduce every
`.` that can only be one shape, then sum `base_time * (1 + row + 1000 * col)`
over all known traces.

## Approach
- A shape = a pair of directions, stored as a 4-bit mask
  (`UP|DOWN|LEFT|RIGHT`) so "does it connect this way" is `mask & DIR != 0`.
- For a `.` tile and a candidate shape, the shape is compatible if, for each
  of the 4 directions:
  - the shape **connects** that way: the neighbour must be in bounds, not `#`,
    and if it is a known trace it must connect back (`.` is still undecided,
    so it is allowed);
  - the shape does **not** connect that way: a known neighbour must not point
    into this tile.
- If exactly one shape is compatible, fix it. A newly fixed tile constrains
  its neighbours, so repeat passes until one changes nothing (a *fixpoint*).

## The code, and the Rust in it

### `DIRS` table
`(bit, row delta, col delta, opposite bit)` per direction. Looping over this
table replaces four copy-pasted blocks. Note `isize` deltas: a delta of `-1`
can't be a `usize`.

### Safe neighbour lookup
```rust
let r = r.checked_add_signed(dr)?;
let c = c.checked_add_signed(dc)?;
grid.get(r)?.get(c).copied()
```
- `usize::checked_add_signed(isize)` returns `None` instead of underflowing
  when `r = 0` and `dr = -1`.
- `slice.get(i)` returns `Option<&T>` instead of panicking when out of
  bounds. `.copied()` turns `Option<&u8>` into `Option<u8>`.
- `?` in a function returning `Option` returns `None` early. Off-grid on
  any side becomes `None`, with no bounds-check `if`s.

### `compatible`
- `DIRS.iter().all(|&(dir, dr, dc, opposite)| ...)`: `all` short-circuits on
  the first `false`. The `|&(..)|` pattern destructures the `&` tuple the
  iterator yields.
- `match n { None | Some(b'#') => false, Some(b'.') => true, Some(ch) => ... }`:
  `|` combines patterns, and literals work inside `Some(..)`. Order matters,
  the catch-all `Some(ch)` comes last.
- `is_some_and(|m| ..)` is "Some and the predicate holds".
  `is_none_or(|m| ..)` is "None, or the predicate holds" (stable since
  Rust 1.82). It reads better than `map_or(true, ..)`; clippy suggests it.
- `n.and_then(mask_of)` chains an `Option`-returning function. `#` and `.`
  give `None` from `mask_of`, so they impose no "must not point at me"
  constraint.

### `deduce` and the borrow checker
```rust
let mut changes = Vec::new();
for (r, line) in grid.iter().enumerate() { ... compatible(&grid, ...) ... }
for (r, c, ch) in changes { grid[r][c] = ch; }
```
We can't write `grid[r][c] = ..` while `grid.iter()` holds a shared borrow.
So: collect `(row, col, char)` first, apply after the read-only loop ends.
That also makes each pass see a consistent snapshot, independent of scan
order.

The "exactly one candidate" check:
```rust
let mut candidates = SHAPES.iter().filter(|s| compatible(&grid, r, c, s.1));
if let (Some(only), None) = (candidates.next(), candidates.next()) { ... }
```
Pull up to two items from the lazy iterator: first is `Some`, second is
`None` means exactly one. This avoids collecting into a `Vec` or counting
everything. Tuple elements evaluate left to right, so the order is
guaranteed.

`fn deduce(mut grid: Grid) -> Grid` takes ownership, so `mut` on the
parameter lets us modify it in place and hand it back. The caller's grid is
moved in, so no clone is needed.

`loop { ... return grid; ... }`: `loop` is an infinite loop and `return`
exits it when a pass makes no changes.

## Part 2: one single closed loop

Now *every* non-`#` tile must be a trace, and all of them must form one loop.
Unique deductions are no longer enough (the first example still has many
free choices after part 1), so this becomes a **backtracking search**:

1. `propagate` = `deduce` made strict. A `.` with **zero** candidates, or two
   forced tiles that clash, means this branch is impossible: return `None`.
2. `loops_ok` prunes early. Walk the already-known traces; if they close into
   a loop shorter than the total tile count, that loop can never be merged
   into a single one, so abandon the branch.
3. `solve` picks the `.` with the fewest candidates (fail-first heuristic),
   tries each candidate on a clone of the grid, and recurses.
   When no `.` is left and `loops_ok` held, every tile has two connections
   and no short loop exists, so it is one single loop.

### Rust notes
- `Option` as "this branch failed": `propagate(grid)?` in `solve` bubbles the
  `None` up with one character.
- `cs.into_iter().find_map(|s| ...)` tries candidates lazily and returns the
  first `Some` solution: backtracking in one line. `find_map` = `map` then
  `find` the first non-`None`.
- `grid.clone()` per branch: simple and fine here. Recursion owns each
  grid by value, so no undo logic is needed (the alternative is mutate +
  undo, which is faster but fiddlier).
- `let Some(x) = ... else { ... };` (let-else) to handle the "nothing left to
  branch on" case without nesting.
- `mask.isolate_lowest_one()` picks one of the two direction bits; the other
  is `mask ^ first`. (Clippy flagged the manual `mask & -mask` trick.)
- `type Shape = (u8, u8, u64);` aliases the tuple clippy found too complex.
- `walk` mixes `?` on `Option` (off-grid => `None`) with an explicit
  `return Some(len)`: `None` here means "open path", not an error.
- `&mut [Vec<bool>]` instead of `&mut Vec<Vec<bool>>`: accept the slice, it is
  more general (clippy `ptr_arg`).

### Caveat
Worst-case this is exponential. It passes both examples; I couldn't test on
your real input (no `inputs/day09.txt`). If it is slow there, stronger pruning
is the lever: e.g. reject a `.` region that has become disconnected, or
tiles with fewer than two open neighbours.

## Possible follow-ups (not done)
- `DIRS` and `SHAPES` could be one table.
- Each pass rescans the whole grid. A work-queue of tiles next to changed
  tiles would be faster, but the fixpoint loop is plenty fast here.

## Status
Parts 1 and 2 implemented; 8 unit tests pass (examples from both parts), clippy clean.
**Not run against the real input**: `inputs/day09.txt` doesn't exist yet.
Run `direnv exec . cargo run --bin day09` once it does.
