# Day 01: Rust notes

Code: `src/bin/day01.rs`. Run with `cargo run --bin day01`, test with `cargo test --bin day01`.

## The shape of the solution

Count how often each ID appears, rank the IDs by count, take the top 3 (part 1) or bottom 3 (part 2), and multiply them. A shared helper `count_ids` does the counting for both parts.

## Concepts

### `&str` vs `String`
`part1(input: &str)` borrows the text and doesn't take ownership. `read_input` returns an owned `String`, and `&input` lends it out as a `&str`. Taking `&str` in function parameters is the idiom, because it accepts both string literals (the test `EXAMPLE`) and `&String`.

### `lines()` and `parse()`
```rust
let id: u64 = line.trim().parse().expect("each line should be a number");
```
- `lines()` yields each line as a `&str`.
- `parse()` returns `Result<T, _>`. Which `T` is decided by the annotation `id: u64`, so the compiler knows what to parse into.
- `expect("...")` unwraps the `Ok` value, or panics with your message on `Err`. That's fine for trusted puzzle input. A real program would propagate the error with `?`.

### `HashMap` and the entry API
```rust
*counts.entry(id).or_insert(0) += 1;
```
- `entry(id)` looks up the key and gives you a handle to the slot, whether or not it exists.
- `or_insert(0)` inserts 0 if the key was missing, and returns a `&mut usize` to the value.
- `*` dereferences that mutable reference so `+= 1` modifies the value inside the map.
- Doing it in one lookup is better than "check `contains_key`, then `insert`, then `get`".

### Type annotations on the map
`HashMap<u64, usize>`: IDs are `u64`, and counts are `usize`, which is the natural type for "how many" and for lengths and indices.

### `into_iter().collect()`
```rust
counts.into_iter().collect()
```
- `into_iter()` consumes the map and yields owned `(key, value)` tuples.
- `collect()` builds the collection named by the return type `Vec<(u64, usize)>`. The function signature is what tells it what to build.
- Consuming is fine here, because the map isn't needed afterwards. It avoids cloning.

### Sorting with `sort_by_key` and `Reverse`
```rust
ranked.sort_by_key(|&(_, count)| Reverse(count));
```
- `sort_by_key` sorts ascending by the value the closure returns.
- For descending order, wrap the key in `std::cmp::Reverse`. It flips the comparison.
- The closure pattern `|&(_, count)|` destructures each `&(u64, usize)`. `&` copies out of the reference, `_` ignores the ID, and `count` binds the number.
- Part 2 sorts ascending by count, so it needs no `Reverse`.

### Iterator chains
```rust
ranked.iter().take(3).map(|&(id, _)| id).product()
```
- `iter()` borrows the items, `take(3)` keeps the first three, `map` extracts the ID, and `product()` multiplies them all together.
- `product()` needs to know its result type. Here it comes from the function's return type `u64`.

### Tests
```rust
#[cfg(test)]
mod tests { use super::*; ... }
```
- `#[cfg(test)]` means the module is only compiled for `cargo test`.
- `use super::*;` pulls in the parent module's items, including private functions.
- `const EXAMPLE: &str` is a compile-time constant string slice.

## Things to be aware of

- **Tie order is not guaranteed.** `HashMap` iteration order is random, and `sort_by_key` is stable, so IDs with equal counts end up in an arbitrary order. If the puzzle had ties at the top-3 boundary, the answer could vary between runs. A deterministic tie-break such as `sort_by_key(|&(id, count)| (Reverse(count), id))` would fix that.
- **Clippy and fmt:** `cargo fmt` will tidy the odd spacing in `|&(_, count) | count`.
