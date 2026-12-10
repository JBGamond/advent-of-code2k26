# Day 10: Icy Expanse

## Problem
Input = regions separated by blank lines, made of `#` (wall), `.` (path),
`@` (robot) and `S` (shelter). Each robot moves one tile per instruction
(up/down/left/right, never onto `#`). Per region find the fewest instructions
to put every robot in its **own** shelter; the answer is the product over
regions.

## Approach
1. **Shortest distances**: a BFS from each robot gives its walking distance to
   every shelter (BFS because every move costs 1).
2. **Assignment**: robots and shelters pair up one-to-one, so choose the
   pairing with minimum total distance. Total instructions = sum of the
   individual walks, because moves of different robots just add up.
3. Multiply the per-region minimums.

Assumption: robots never block each other. Two robots can't share a tile at
the same time, but moving them in a sensible order usually avoids that, so I
treat the walks as independent. This matches all three examples (28, 36, 48);
a corridor-swap situation could break it, but I haven't seen the real input.

## Rust concepts

### Splitting regions
`input.trim().split("\n\n").map(region_cost).product()`: `trim` drops the
trailing newline so there is no empty last region; `split` takes a `&str`
pattern; `.product()` multiplies an iterator of `u64`, like `.sum()`.
Passing the function name `region_cost` to `map` works because its signature
is `fn(&str) -> u64`.

### Grid as `Vec<&[u8]>`
`region.lines().map(str::as_bytes).collect()`: borrowed byte slices into the
input, no copying. `str::as_bytes` is a path to a method used as a function.
Functions take `&[&[u8]]` (slice of slices), the general form, instead of
`&Vec<Vec<u8>>`.

### BFS
- `VecDeque::from([start])` builds a queue from an array;
  `pop_front` / `push_back`.
- `while let Some((r, c)) = queue.pop_front()` loops until the queue is empty.
- `dist: Vec<Vec<Option<u64>>>`: `None` doubles as "not visited yet", so no
  separate visited set.
- `let (Some(nr), Some(nc)) = (a, b) else { continue; };`: let-else with a tuple
  pattern. Both `checked_add_signed` results must be `Some`, otherwise skip
  the direction (off the top/left edge).
- `grid.get(nr).and_then(|l| l.get(nc))` is the safe 2-D lookup: `None` off the
  bottom/right edge.
- `for (dr, dc) in DIRS` iterates an array by value (arrays are `IntoIterator`
  by value since edition 2021; the tuples are `Copy`).

### Bitmask DP for the assignment
`best[mask]` = min cost after sending the first `popcount(mask)` robots to
the shelters whose bits are set in `mask`.
- Robot index = `mask.count_ones()`, so the robot to place next is implied by
  the mask: no separate robot index in the state.
- Try every free shelter `s` (`mask >> s & 1 == 0`), go to `mask | 1 << s`,
  keep the smaller cost: `next.map_or(cost + d, |n| n.min(cost + d))`.
- Masks are visited in increasing numeric order, and `mask | bit > mask`, so
  every state is final before it is read: no explicit ordering needed.
- Answer: min over masks with exactly `robots` bits set (shelters may
  outnumber robots).
- `&mut best[..]` gives a mutable reference into the vector, written through
  with `*next = ...`.
- Cost is `O(2^S * S)`: fine for small regions, too slow if a region has
  more than ~25 shelters. The alternative is the Hungarian algorithm
  (`O(n^3)`).
- Operator precedence: `mask >> s & 1` is `(mask >> s) & 1` (shifts bind
  tighter than `&`), and `mask | 1 << s` is `mask | (1 << s)`.

## Part 2: broadcast mode

Now one instruction moves **every** robot in the group (those that can't
move stay put). The robots are coupled, so the independent-walks trick is
gone: we need the shortest instruction sequence for the whole group.

### Approach (optimised: A* with a pair heuristic)
The first version was a plain BFS over the joint state (one tile per robot).
On the real input that never finished: one region has 12 robots, so the
reachable joint states explode (about 10 000 after 10 moves, and growing
fast). Part 2 now runs in ~35 ms. Three ideas did it:

1. **Robots never interact.** Flood-filling from each `@` shows every region
   is a set of walled-off *pockets*, each with exactly one robot and one
   shelter. So the collision rule from the old `step` never fires, and each
   pocket is just a tiny state machine: `next[dir][tile]` says where an
   instruction leaves the robot. `pockets()` builds these and `assert!`s the
   one-robot-per-pocket assumption so a surprising input fails loudly.
2. **Exact answers for every pair of robots.** For two pockets the joint
   state space is at most `n_a * n_b` (1151 * 1151 for the biggest). A BFS
   that runs the instructions *backwards* from "both on shelter" (using
   `predecessors`) gives, for every pair of start tiles, the fewest
   instructions that rescue both. That is `PairTable`.
3. **A\* over all robots, heuristic = worst pair.** Any instruction sequence
   that rescues everyone also rescues each pair, so the max over pairs of the
   pair distance never overestimates (it is *admissible*). It is also
   *consistent* (one move lowers it by at most 1), so the first time A* pops
   the goal it is optimal and stale heap entries can simply be skipped.
   It is far tighter than "farthest robot's walking distance", which is what
   the old caveat suggested, so almost all of the state space is never touched.
   With 2 robots the heuristic at the start *is* the answer, so A* walks
   straight to it.

### Rust notes
- `BinaryHeap` is a max-heap; wrapping entries in `std::cmp::Reverse` makes
  it pop the smallest `(f, g, state)` first (tuples compare field by field,
  and `Vec<u16>` is `Ord`).
- `HashMap::get(..).is_none_or(|&old| new < old)` is "absent or improved":
  the A* "should I (re)queue this state?" check in one expression.
- `[Vec<u16>; 4]` plus `DIRS.map(|dir| ...)` and `.each_ref().map(..)`: arrays
  have their own `map`, returning another array, so no `Vec` of four is needed.
- `u16::MAX` as the "unreachable" marker keeps the tables compact
  (`Vec<u16>`) and avoids `Option` overhead in the hot loop; the heuristic
  turns it back into an `Option` so dead states are pruned.
- `flat_map(|a| (a + 1..n).map(move |b| (a, b)))` builds all unordered pairs;
  `move` is needed so the inner closure owns its copy of `a`.
- `panic!` at the end of the function is typed `!`, which coerces to `u64`.
- A bug worth remembering: I first derived `Pocket::len` from `start`/`goal`
  indices (wrong, it is the tile count). Tests caught it as an
  index-out-of-bounds, which is exactly what Rust's bounds checks are for.

### Where the time went
`HashSet<Vec<Pos>>` with SipHash and a fresh `Vec` per edge also costs a lot
per state, but the real fix was algorithmic: fewer states, not faster states.

## Status
Parts 1 and 2 implemented and run on the real input; 4 tests pass, clippy
clean. Part 2 takes ~35 ms (the original BFS did not finish in 60 s).
