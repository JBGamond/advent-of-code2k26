use advent_of_code::{read_input, timed};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// One room type: its recursive template (names) and its mundane shape (`#`/`.`).
struct Room {
    template: Vec<Vec<u8>>,
    shape: Vec<Vec<u8>>,
}

/// Parse `Room "X":` blocks. Each block is `n` template rows followed by `n`
/// shape rows; blank lines are ignored, so we just split the non-blank rows in half.
fn parse(input: &str) -> HashMap<u8, Room> {
    let mut rooms = HashMap::new();
    let mut name = 0u8;
    let mut rows: Vec<Vec<u8>> = Vec::new();
    let mut finish = |name: u8, rows: &mut Vec<Vec<u8>>| {
        if name != 0 {
            let shape = rows.split_off(rows.len() / 2);
            rooms.insert(
                name,
                Room {
                    template: std::mem::take(rows),
                    shape,
                },
            );
        }
    };
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("Room \"") {
            finish(name, &mut rows);
            name = rest.as_bytes()[0];
        } else {
            rows.push(line.as_bytes().to_vec());
        }
    }
    finish(name, &mut rows);
    rooms
}

/// Reference solution: build the whole map explicitly and BFS over it.
/// Only feasible for tiny `depth` (map side is `n^(depth + 2)`), but handy for
/// checking the real solution on small cases.
#[cfg(test)]
fn naive(input: &str, depth: u32) -> usize {
    let rooms = parse(input);
    // Recursive expansion: start from T's template, replace every name by that room's template.
    let mut names = rooms[&b'T'].template.clone();
    for _ in 0..depth {
        let n = rooms[&b'T'].template.len();
        let mut next = vec![Vec::new(); names.len() * n];
        for (r, row) in names.iter().enumerate() {
            for &c in row {
                for (i, t) in rooms[&c].template.iter().enumerate() {
                    next[r * n + i].extend_from_slice(t);
                }
            }
        }
        names = next;
    }
    // Mundane deployment: replace every name by that room's shape.
    let n = rooms[&b'T'].shape.len();
    let mut grid = vec![Vec::new(); names.len() * n];
    for (r, row) in names.iter().enumerate() {
        for &c in row {
            for (i, s) in rooms[&c].shape.iter().enumerate() {
                grid[r * n + i].extend_from_slice(s);
            }
        }
    }
    // Multi-source BFS from the left column; stop at the first right-column cell.
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![usize::MAX; h * w];
    let mut queue = VecDeque::new();
    for r in 0..h {
        if grid[r][0] == b'.' {
            dist[r * w] = 0;
            queue.push_back((r, 0));
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        if c == w - 1 {
            return dist[r * w + c];
        }
        let d = dist[r * w + c];
        for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] == b'.' && dist[nr * w + nc] == usize::MAX {
                dist[nr * w + nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    panic!("no path");
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// A doorway on the outside of a block: which side, and the offset in cells
/// along that side (row for Left/Right, column for Top/Bottom).
type Door = (Side, u64);

/// Shortest distances *inside a block* between its doorways. Only pairs that are
/// actually connected are stored (both orders), which stays tiny: most doorways
/// are dead ends, so most blocks have only a handful of useful doorways.
#[derive(Default)]
struct Table {
    edges: Vec<(Door, Door, u64)>,
}

/// Level-0 table: BFS inside one mundane room from each of its doorway cells.
#[allow(clippy::needless_range_loop)]
fn room_table(shape: &[Vec<u8>]) -> Table {
    let n = shape.len();
    let mut doors: Vec<(Door, (usize, usize))> = Vec::new();
    for i in 0..n {
        if shape[i][0] == b'.' {
            doors.push(((Side::Left, i as u64), (i, 0)));
        }
        if shape[i][n - 1] == b'.' {
            doors.push(((Side::Right, i as u64), (i, n - 1)));
        }
        if shape[0][i] == b'.' {
            doors.push(((Side::Top, i as u64), (0, i)));
        }
        if shape[n - 1][i] == b'.' {
            doors.push(((Side::Bottom, i as u64), (n - 1, i)));
        }
    }
    let mut table = Table::default();
    for &(a, (r0, c0)) in &doors {
        let mut dist = vec![vec![u64::MAX; n]; n];
        dist[r0][c0] = 0;
        let mut queue = VecDeque::from([(r0, c0)]);
        while let Some((r, c)) = queue.pop_front() {
            for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let (nr, nc) = (r as isize + dr, c as isize + dc);
                if nr < 0 || nc < 0 || nr >= n as isize || nc >= n as isize {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                if shape[nr][nc] == b'.' && dist[nr][nc] == u64::MAX {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        for &(b, (r, c)) in &doors {
            if a != b && dist[r][c] != u64::MAX {
                table.edges.push((a, b, dist[r][c]));
            }
        }
    }
    table
}

/// Build the table of a room expanded one level further: `template` is a grid of
/// sub-blocks whose tables are in `prev`, each `sub` cells wide.
///
/// Graph: one node per (sub-block, usable doorway). Edges are the sub-block
/// tables, plus cost-1 steps between facing doorways of neighbouring sub-blocks.
/// Dijkstra from every doorway on the outside of the grid gives the new table.
fn lift(template: &[Vec<u8>], prev: &HashMap<u8, Table>, sub: u64) -> Table {
    let n = template.len();
    let mut ids: HashMap<(usize, usize, Door), usize> = HashMap::new();
    let mut adj: Vec<Vec<(usize, u64)>> = Vec::new();
    let mut id_of = |key: (usize, usize, Door), adj: &mut Vec<Vec<(usize, u64)>>| {
        *ids.entry(key).or_insert_with(|| {
            adj.push(Vec::new());
            adj.len() - 1
        })
    };
    for r in 0..n {
        for c in 0..n {
            for &(a, b, w) in &prev[&template[r][c]].edges {
                let (ia, ib) = (id_of((r, c, a), &mut adj), id_of((r, c, b), &mut adj));
                adj[ia].push((ib, w));
            }
        }
    }
    // Facing doorways of neighbours: right/bottom door meets the neighbour's left/top door.
    let mut joins = Vec::new();
    for (&(r, c, (side, pos)), &i) in &ids {
        let target = match side {
            Side::Right if c + 1 < n => (r, c + 1, (Side::Left, pos)),
            Side::Bottom if r + 1 < n => (r + 1, c, (Side::Top, pos)),
            _ => continue,
        };
        if let Some(&j) = ids.get(&target) {
            joins.push((i, j));
        }
    }
    for (i, j) in joins {
        adj[i].push((j, 1));
        adj[j].push((i, 1));
    }
    // Doorways on the outside of the whole grid.
    let outer: Vec<(usize, Door)> = ids
        .iter()
        .filter_map(|(&(r, c, (side, pos)), &i)| match side {
            Side::Left if c == 0 => Some((i, (side, r as u64 * sub + pos))),
            Side::Right if c == n - 1 => Some((i, (side, r as u64 * sub + pos))),
            Side::Top if r == 0 => Some((i, (side, c as u64 * sub + pos))),
            Side::Bottom if r == n - 1 => Some((i, (side, c as u64 * sub + pos))),
            _ => None,
        })
        .collect();

    let mut table = Table::default();
    for &(src, a) in &outer {
        let mut dist = vec![u64::MAX; adj.len()];
        dist[src] = 0;
        let mut heap = BinaryHeap::from([Reverse((0u64, src))]);
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            for &(v, w) in &adj[u] {
                if d + w < dist[v] {
                    dist[v] = d + w;
                    heap.push(Reverse((d + w, v)));
                }
            }
        }
        for &(dst, b) in &outer {
            if dst != src && dist[dst] != u64::MAX {
                table.edges.push((a, b, dist[dst]));
            }
        }
    }
    table
}

/// Fewest steps after `depth` recursive expansions of T, without building the map.
///
/// A room "expanded k times" is a 5^k x 5^k grid of rooms. We only keep, per room
/// name and level, the table of shortest distances between its doorways, and
/// build level k from level k-1 with `lift`. T's own template is level 1.
fn solve(input: &str, depth: u32) -> u64 {
    let rooms = parse(input);
    let n = rooms[&b'T'].template.len() as u64;
    let mut tables: HashMap<u8, Table> = rooms
        .iter()
        .map(|(&name, room)| (name, room_table(&room.shape)))
        .collect();
    let mut sub = n; // side, in cells, of a block of the previous level
    for _ in 0..=depth {
        tables = rooms
            .iter()
            .map(|(&name, room)| (name, lift(&room.template, &tables, sub)))
            .collect();
        sub *= n;
    }
    tables[&b'T']
        .edges
        .iter()
        .filter(|(a, b, _)| a.0 == Side::Left && b.0 == Side::Right)
        .map(|&(_, _, w)| w)
        .min()
        .expect("no path from left to right")
}

fn part1(input: &str) -> u64 {
    solve(input, 8)
}

fn main() {
    let input = read_input(12);
    timed("part 1", || part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn naive_no_expansion() {
        assert_eq!(naive(EXAMPLE, 0), 40);
    }

    #[test]
    fn solve_matches_naive() {
        for depth in 0..=3 {
            assert_eq!(
                solve(EXAMPLE, depth),
                naive(EXAMPLE, depth) as u64,
                "depth {depth}"
            );
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 19472200);
    }
}
