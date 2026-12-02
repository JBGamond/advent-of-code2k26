# Day 02: Rust notes

Code: `src/bin/day02.rs`. Run with `cargo run --bin day02`, test with `cargo test --bin day02`.

## The shape of the solution

The waypoints repeat every 6 colors (`roygbv`), so there is no need to simulate the infinite track. Give each color an index (r=0 … v=5) and work with distances modulo 6.

- **Part 1:** for each instruction, distance = `(next - cur) mod 6`, where 0 becomes 6. Sum these up.
- **Part 2:** order no longer matters, only the *count* of each color. Greedily pick, at each step, the remaining color that gives the longest move.

## Concepts

### A string as a lookup table
```rust
const COLORS: &str = "roygbv";
COLORS.find(c)   // Option<usize>: the byte index of the first match
```
- `find` returns `Some(index)` or `None`.
- It's a *byte* index. That's the same as a char index for ASCII, but not for accented letters or emoji.
- Here the position in the string doubles as the color's id.

### `Option` and `expect`
`find` returns an `Option` because the char might be absent. `.expect("msg")` unwraps `Some(x)` to `x`, and panics with the message on `None`. Fine for trusted input.

### Doc comments and small helpers
```rust
/// Position of a color in the repeating `roygbv` pattern (r=0 … v=5).
fn color_index(c: char) -> usize { ... }
```
- `///` is a doc comment, shown by `cargo doc` and by editor hovers. `//` is an ordinary comment.
- Extracting a helper when the same expression appears twice gives it one name and one place to change.

### Unsigned arithmetic and underflow
`usize` can't be negative. `1 - 4` panics in debug builds (and wraps in release).
```rust
let dist = (next + 6 - cur) % 6;
```
Adding 6 *before* subtracting keeps the value non-negative, because `cur <= 5`. The alternative is `i32` with `.rem_euclid(6)`. Plain `%` on negative numbers keeps the sign in Rust, and `rem_euclid` is the true mathematical mod.

### Type inference
Nothing is annotated in `part1` or `part2`. `cur` becomes `usize` because it's used with the result of `find`, and `total` becomes `usize` because it's returned. Rust infers local types from how values are used.

### `for` vs `fold`
```rust
// for: you manage mutable state
let mut total = 0;
for x in xs { total += x; }

// fold: the state is threaded through a closure
let total = xs.iter().fold(0, |acc, x| acc + x);
```
- `for` is clearer with several state variables, and supports `break`/`continue`.
- `fold` yields a single expression and needs no `mut`. With two state variables it needs a tuple accumulator, `(cur, total)`.
- Both are idiomatic. Day 2 uses `for`.

### Fixed-size arrays
```rust
let mut counts = [0usize; 6];
counts[idx] += 1;
```
- `[value; N]` makes an array of `N` copies. The size is part of the type and known at compile time.
- It lives on the stack with no allocation, unlike `Vec`.
- Indexing requires `usize`, which is why color indices are `usize`.

### Ranges and `rev()`
```rust
(1..=6).rev()   // 6, 5, 4, 3, 2, 1
```
`1..=6` is inclusive of 6 (`1..6` would stop at 5). `rev()` reverses a range's iteration order.

### `Iterator::find` with a closure
```rust
let dist = (1..=6)
    .rev()
    .find(|&d| counts[(cur + d) % 6] > 0)
    .expect("an instruction should remain");
```
- This is a different `find` from `str::find`. `Iterator::find` returns the first item for which the closure returns `true`, as an `Option`, and stops there.
- The closure receives `&item`. The pattern `|&d|` copies the number out of the reference.
- The closure borrows `counts` and `cur` immutably, and that borrow ends when `find` returns. That's why `counts[next] -= 1` on the next line is allowed. Overlapping borrows are what the borrow checker rejects.

### Why the `expect` can't fail
There are as many iterations as instructions, and each one uses up exactly one. So some count is always above 0, and distances 1 to 6 cover all six colors (6 being the current color), so the search always finds something.

### `_` as a loop variable
`for _ in 0..input.len()` means "repeat this many times, I don't need the counter". Naming it `i` unused would cause a compiler warning.

## Greedy correctness (informal)
At each step the largest available distance is taken. The puzzle explicitly defines the rule as greedy ("the instruction that would cause it to move the furthest"), so there's no optimality proof to make. We implement the stated rule directly.
