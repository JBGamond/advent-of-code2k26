# Day 8: Word Pass

## Problem
Start from a seed. On step N (1-based), take the N letters starting at the
Nth letter, reverse them, append them to the end. Repeat until the string
covers the password range, then slice `length` letters from `start` (1-based).

Example: seed `abcde`, start 60, length 8 -> `dceacbed`.

## Reasoning
- We only need letters up to position `start + length - 1`, so generate until
  `len >= start - 1 + length` and stop. No need to simulate more steps.
- The string grows by N each step 1..k, so it has ~k²/2 letters. Reaching
  position P takes about sqrt(2P) steps, so this is cheap.
- Step N reads `s[N-1 .. 2N-1]` (0-based). This slice always exists: before
  step N the string has at least `seed.len() + N(N-1)/2` letters, which is
  enough as soon as the seed is non-empty.
- Order matters: the append must copy from the *old* string, so we record
  `old_len`, append, and reverse only `s[old_len..]`.

## Code walk-through
```rust
let mut s = seed.as_bytes().to_vec();
let mut n = 1;
while s.len() < needed {
    let old_len = s.len();
    s.extend_from_within(n - 1..2 * n - 1); // copy slice to the end
    s[old_len..].reverse();                 // reverse only the new tail
    n += 1;
}
```
`password` then slices `s[start-1 .. start-1+length]`.

## Rust concepts
- **Borrow checker:** `s.extend(s[a..b].iter().rev())` fails: the slice
  borrows `s` immutably while `extend` needs `&mut s`. Two ways out: copy to
  a temporary `Vec` first, or use `extend_from_within`, which std provides
  exactly for "append a copy of part of myself" (it does the borrowing
  internally).
- **`s[old_len..].reverse()`:** slicing a `Vec` with a range gives a `&mut
  [u8]` (auto-deref), and slices have in-place `reverse()`.
- **1-based vs 0-based:** the puzzle's Nth letter is `s[n - 1]`.
- **`Vec<u8>` vs `String`:** letters are ASCII, so bytes are indexable;
  `String` isn't indexable by position. `String::from_utf8` converts back
  (returns `Result`, we `unwrap` since the input was ASCII).
- **`rsplit(':').next()`:** splitting from the right and taking the first
  piece gives the text after the last `:`, or the whole line if there's no
  `:`. Handy for optional labels like `Seed: abcde`.
- **Iterator chain in `parse`:** `lines().filter(..).map(..)` is lazy;
  calling `.next()` three times pulls seed, start, length in order.

## Part 2: position ~10^14
Building the string is impossible (10^14 letters). Instead compute **one
letter at a time** with `char_at(seed, p)` (this replaces `extend` in the
real code path; `extend` stays as a `#[cfg(test)]` reference).

- After step N the length is `L(N) = seed_len + N(N+1)/2`.
- Step N appended the block at `L(N-1) .. L(N)`. Its j-th letter (0-based)
  is a reversed copy of the letter at original position `2N - 2 - j`
  (the slice is `N-1 .. 2N-1`, read backwards).
- So for position p >= seed_len: find N (the step whose block holds p),
  compute `j = p - L(N-1)`, set `p = 2N - 2 - j`, repeat until p is inside the
  seed, then return `seed[p]`.
- Finding N means solving `tri(N) > p - seed_len`: take the float estimate
  `(sqrt(8q+1) - 1) / 2`, then fix rounding with two small `while` loops.
- Each hop maps p to about `2 * sqrt(2p)`: 10^14 -> ~3*10^7 -> ~15000 ->
  ~170 -> ... so only a handful of hops per letter, and we need `length` of
  them.
- Tests: `char_at_matches_brute_force` compares against `extend` for the
  first 5000 positions; `part2_example` checks `edebcaac`.

Rust notes: `u64` is needed (10^14 overflows `u32`; `usize` would also work
on 64-bit but `u64` states the intent). `(0..n).map(..).collect::<String>()`
builds a `String` from an iterator of `char`s. `#[cfg(test)]` on a function
compiles it only for tests, which avoids a dead-code warning.

## Caveat
`parse` assumes the input is three lines (seed, start, length), each with an
optional `Label:` prefix. The real input format wasn't seen yet; adjust once
`inputs/day08.txt` exists.
