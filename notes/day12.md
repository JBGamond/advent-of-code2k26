# Day 12: Unfathomable Workshop

## Problem
Rooms have a recursive template (5x5 grid of room names) and a mundane shape
(5x5 of `#`/`.`, one doorway per side). Start from T's template, expand it 8
times, deploy every name as its mundane shape: a 9765625 x 9765625 map. Find the
fewest steps from any open cell in the left column to any open cell in the right
column. Example: 40 with 0 expansions, 19472200 with 8.

## Why not BFS
$5^9 = 1953125$ rooms per side, ~9.5e13 cells. We can't build the map; we have to
exploit that it's self-similar.

## Approach: doorway distance tables, built level by level
A room "expanded k times" is a 5^k x 5^k grid of rooms; T's own template is level 1
and 8 expansions means level 9. We never build a map. For each room name and
level we keep a `Table`: shortest distances *inside that block* between its
doorways (a doorway = side + offset in cells along that side).

- **Level 0** (`room_table`): BFS inside one mundane room from each doorway cell.
- **Level k** (`lift`): the template says which level-(k-1) block sits in each of
  the 5x5 slots. Build a graph with a node per (slot, doorway), edges from the
  sub-block tables plus cost-1 steps between facing doorways of neighbouring slots
  (right door at offset p meets the neighbour's left door at offset p; same for
  bottom/top). Dijkstra from every doorway on the outside of the grid gives the
  new table.
- **Answer**: the minimum left-door -> right-door entry of T's level-(depth+1) table.

This is exact: any global path splits into segments inside one block, and a path
that leaves a block and comes back is handled by the parent's graph.

**Why it's cheap:** I feared a level-k block has 5^k doorways per side, so dense
tables would be ~1e11 entries. But most doorways are dead ends (e.g. room `9` only
connects top<->right), so the tables stored as *lists of finite pairs* stay tiny
(the example's T block has just 2 connected doorways at levels 1 and 2). If a real
input made tables dense, this would blow up; the example doesn't.

**Checks:** `solve` equals the brute-force `naive` BFS for depths 0..=3 on the
example, and depth 8 gives 19472200 as in the statement.

## Rust concepts
- **`enum Side` + type alias `Door = (Side, u64)`**: a tuple of `Copy` types is
  automatically `Hash + Eq` if the parts derive it, so doors work as `HashMap` keys.
- **`BinaryHeap` + `Reverse`**: the std heap is a max-heap; wrapping in `Reverse`
  makes it pop the smallest distance first (Dijkstra).
- **`entry(..).or_insert_with(..)`**: get-or-create a node id in one lookup.
- **Closure capturing state**: `id_of` mutably borrows `ids`, so `adj` is passed in
  as a parameter instead of being captured (two closures/borrows at once would clash).
- **`u64::MAX` as "infinity"**: fine as long as you check before adding to it.
- **`HashMap<u8, Room>`**: room names are single ASCII chars, so `u8` keys with
  `b'T'` byte literals; `rooms[&b'T']` panics if missing.
- **`strip_prefix`** returns `Option<&str>`, combined with `if let` for parsing a header line.
- **`split_off` / `std::mem::take`**: split a `Vec` in two without cloning; `take`
  leaves an empty `Vec` behind so we can move out of a `&mut`.
- **`VecDeque`** as the BFS queue; `usize::MAX` as "unvisited" sentinel in `dist`.
- **Casting to `isize`** for neighbour offsets, then bounds-checking before going back to `usize`.
