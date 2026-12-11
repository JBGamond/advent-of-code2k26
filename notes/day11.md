# Day 11: Sprawling Warehouse

## Problem
A one-register machine (`acc`) with two instructions, each optionally guarded
by `if acc < Y` or `if acc > Y`:
- `acc = acc + X`
- `acc = X - acc`

Start with `acc = 2026`, run top to bottom, report the final `acc`.
Example program on 2026 -> 3545.

## Approach
Plain simulation: parse into a list of instructions, then fold over it.

## Rust concepts
- **Enums with data**: `Op::Add(i64)` / `Op::SubFrom(i64)` and
  `Cond::Less(i64)` / `Cond::Greater(i64)` make illegal states unrepresentable
  (no "op kind + maybe-unused number" struct).
- **`Option<Cond>`**: "no condition" is `None`, not a sentinel value.
- **Slice patterns**: `match words.as_slice() { ["acc", "=", "acc", "+", x] => ... }`
  lets you match on the shape of a line, as in day 7.
- **`fold`**: `program.iter().fold(start, |acc, ins| ...)` threads the
  accumulator through each step without a mutable variable.
- **`rest @ ..`**: binds the remaining words of a slice pattern, so the optional
  `if acc < Y` suffix is parsed in a second `match` (`[]` = no condition).
- **Matching a tuple**: `match (runs, &ins.op)` handles "skipped" and both ops in one
  exhaustive match; `&ins.op` borrows so the instruction isn't moved.

## Part 2: how many start values end at 2026?
Locations are unbounded integers, so we can't try them all (the answer is ~2.7e14).

- Each instruction is a shift (`acc + X`) or a reflection (`X - acc`), so it maps
  an interval of values to an interval. The only non-affine part is the condition,
  which splits an interval into "runs" and "skipped" pieces.
- **First attempt (forward)**: track intervals of accumulator values from
  `-inf..inf` and apply each instruction. Correct on the example, but it follows
  *every* stretch of starting values, so the number of pieces explodes on the real
  input (it ran for minutes).
- **Backward from 2026**: start with the set `{2026}` and undo instructions from
  last to first. An accumulator value is a preimage if it either skipped the
  instruction (and is in the set, condition false) or ran it (inverse op lands in
  the set, condition true). Only relevant values are ever tracked.
- Still too slow until **merging touching intervals** after each step
  (`sort` + one pass). Fragmented neighbours collapse back into single intervals.
- Preimages are disjoint (a value either satisfies the condition or not, and the
  program is a function), so the answer is just the sum of `hi - lo + 1`.

Rust concepts: `Option::filter`-free early design via `clip(&Option<Cond>, ..)`
matching on a `(cond, bool)` tuple; `sort_unstable` on tuples (lexicographic);
`last_mut()` with a match guard to extend the previous interval in place;
`iter().rev()`; `.map(..).sum()`. A first version used `Box<dyn Fn>` closures,
which fought type inference; a plain helper function was simpler.

## Status
Part 1: 25520871. Part 2: 272529317729202 (~11ms). Example tests pass, clippy clean.
