use advent_of_code::{read_input, timed};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Pos = (usize, usize);

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn positions(grid: &[&[u8]], target: u8) -> Vec<Pos> {
    let mut found = Vec::new();
    for (r, line) in grid.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == target {
                found.push((r, c));
            }
        }
    }
    found
}

/// Fewest moves from `start` to each shelter (`None` if unreachable).
fn distances(grid: &[&[u8]], start: Pos, shelters: &[Pos]) -> Vec<Option<u64>> {
    let mut dist: Vec<Vec<Option<u64>>> = grid.iter().map(|l| vec![None; l.len()]).collect();
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap();
        for (dr, dc) in DIRS {
            let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) else {
                continue;
            };
            let Some(&tile) = grid.get(nr).and_then(|l| l.get(nc)) else {
                continue;
            };
            if tile != b'#' && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    shelters.iter().map(|&(r, c)| dist[r][c]).collect()
}

/// Cheapest way to give every robot its own shelter: bitmask DP where
/// `best[mask]` is the min cost of having sent the first `popcount(mask)`
/// robots to the shelters in `mask`.
fn assign(dist: &[Vec<Option<u64>>], shelters: usize) -> Option<u64> {
    let robots = dist.len();
    let mut best: Vec<Option<u64>> = vec![None; 1 << shelters];
    best[0] = Some(0);
    for mask in 0..1usize << shelters {
        let robot = mask.count_ones() as usize;
        let Some(cost) = best[mask] else { continue };
        if robot >= robots {
            continue;
        }
        for shelter in 0..shelters {
            if mask >> shelter & 1 == 1 {
                continue;
            }
            if let Some(d) = dist[robot][shelter] {
                let next = &mut best[mask | 1 << shelter];
                *next = Some(next.map_or(cost + d, |n| n.min(cost + d)));
            }
        }
    }
    (0..1usize << shelters)
        .filter(|m| m.count_ones() as usize == robots)
        .filter_map(|m| best[m])
        .min()
}

fn region_cost(region: &str) -> u64 {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let robots = positions(&grid, b'@');
    let shelters = positions(&grid, b'S');
    let dist: Vec<_> = robots
        .iter()
        .map(|&r| distances(&grid, r, &shelters))
        .collect();
    assign(&dist, shelters.len()).expect("robots can't all reach separate shelters")
}

fn part1(input: &str) -> u64 {
    input.trim().split("\n\n").map(region_cost).product()
}

/// The open neighbour of `(r, c)` in direction `(dr, dc)`, if there is one.
fn shift(grid: &[&[u8]], (r, c): Pos, (dr, dc): (isize, isize)) -> Option<Pos> {
    let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
    let &tile = grid.get(nr)?.get(nc)?;
    (tile != b'#').then_some((nr, nc))
}

/// One robot's walled-off pocket of the maze, seen as a tiny state machine:
/// tiles are numbered `0..n` and `next[dir][tile]` is where an instruction
/// leaves the robot (the same tile if it bumps into a wall).
struct Pocket {
    next: [Vec<u16>; 4],
    start: u16,
    goal: u16,
}

impl Pocket {
    fn len(&self) -> usize {
        self.next[0].len()
    }
}

/// Flood-fill the pocket around every robot. In this puzzle each pocket holds
/// exactly one robot and one shelter, so robots never get in each other's way.
fn pockets(grid: &[&[u8]]) -> Vec<Pocket> {
    let mut index: Vec<Vec<Option<u16>>> = grid.iter().map(|l| vec![None; l.len()]).collect();
    positions(grid, b'@')
        .into_iter()
        .map(|robot| {
            assert!(index[robot.0][robot.1].is_none(), "robots share a pocket");
            let mut tiles = vec![robot];
            index[robot.0][robot.1] = Some(0);
            let mut i = 0;
            while i < tiles.len() {
                let here = tiles[i];
                i += 1;
                for dir in DIRS {
                    if let Some((r, c)) = shift(grid, here, dir) {
                        if index[r][c].is_none() {
                            index[r][c] = Some(tiles.len() as u16);
                            tiles.push((r, c));
                        }
                    }
                }
            }
            let next = DIRS.map(|dir| {
                tiles
                    .iter()
                    .enumerate()
                    .map(|(t, &here)| {
                        shift(grid, here, dir).map_or(t as u16, |(r, c)| index[r][c].unwrap())
                    })
                    .collect()
            });
            let goal = tiles.iter().position(|&(r, c)| grid[r][c] == b'S');
            Pocket {
                next,
                start: 0,
                goal: goal.expect("pocket without a shelter") as u16,
            }
        })
        .collect()
}

/// `pred[dir][t]`: every tile from which `dir` leads to `t`.
fn predecessors(pocket: &Pocket) -> [Vec<Vec<u16>>; 4] {
    let n = pocket.len();
    pocket.next.each_ref().map(|next| {
        let mut pred = vec![Vec::new(); n];
        for (from, &to) in next.iter().enumerate() {
            pred[to as usize].push(from as u16);
        }
        pred
    })
}

/// Exact answer for just two robots, for every pair of tiles they could be on:
/// `dist[x * width + y]` is the fewest shared instructions that put robot `a`
/// (on tile `x`) and robot `b` (on tile `y`) both on their shelters.
/// Found by a BFS that runs the instructions backwards from the goal.
struct PairTable {
    a: usize,
    b: usize,
    width: usize,
    dist: Vec<u16>,
}

impl PairTable {
    fn new(a: usize, b: usize, pockets: &[Pocket]) -> Self {
        let (pa, pb) = (&pockets[a], &pockets[b]);
        let (pred_a, pred_b) = (predecessors(pa), predecessors(pb));
        let width = pb.len();
        let mut dist = vec![u16::MAX; pa.len() * width];
        let goal = (pa.goal, pb.goal);
        dist[goal.0 as usize * width + goal.1 as usize] = 0;
        let mut queue = VecDeque::from([goal]);
        while let Some((x, y)) = queue.pop_front() {
            let d = dist[x as usize * width + y as usize];
            for dir in 0..4 {
                for &u in &pred_a[dir][x as usize] {
                    for &v in &pred_b[dir][y as usize] {
                        let slot = &mut dist[u as usize * width + v as usize];
                        if *slot == u16::MAX {
                            *slot = d + 1;
                            queue.push_back((u, v));
                        }
                    }
                }
            }
        }
        PairTable { a, b, width, dist }
    }

    fn lookup(&self, state: &[u16]) -> u16 {
        self.dist[state[self.a] as usize * self.width + state[self.b] as usize]
    }
}

/// A* over the joint state (one tile per robot); each edge is one broadcast.
/// The heuristic is the worst pair of robots: a solution for everyone also
/// solves every pair, so it never overestimates, and it is far tighter than
/// "distance of the farthest robot".
fn broadcast_cost(region: &str) -> u64 {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let pockets = pockets(&grid);
    let tables: Vec<PairTable> = (0..pockets.len())
        .flat_map(|a| (a + 1..pockets.len()).map(move |b| (a, b)))
        .map(|(a, b)| PairTable::new(a, b, &pockets))
        .collect();
    // `None` means some pair can never be rescued: prune the state.
    let heuristic = |state: &[u16]| -> Option<u32> {
        let worst = tables.iter().map(|t| t.lookup(state)).max().unwrap_or(0);
        (worst != u16::MAX).then_some(worst as u32)
    };

    let start: Vec<u16> = pockets.iter().map(|p| p.start).collect();
    let goal: Vec<u16> = pockets.iter().map(|p| p.goal).collect();
    let mut best: HashMap<Vec<u16>, u32> = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::from([Reverse((heuristic(&start).unwrap_or(0), 0, start))]);
    while let Some(Reverse((_, moves, state))) = heap.pop() {
        if state == goal {
            return moves as u64;
        }
        if best[&state] < moves {
            continue; // stale heap entry
        }
        for dir in 0..4 {
            let next: Vec<u16> = state
                .iter()
                .zip(&pockets)
                .map(|(&t, p)| p.next[dir][t as usize])
                .collect();
            let Some(h) = heuristic(&next) else { continue };
            if best.get(&next).is_none_or(|&old| moves + 1 < old) {
                best.insert(next.clone(), moves + 1);
                heap.push(Reverse((moves + 1 + h, moves + 1, next)));
            }
        }
    }
    panic!("robots can't all reach shelters");
}

fn part2(input: &str) -> u64 {
    input.trim().split("\n\n").map(broadcast_cost).product()
}

fn main() {
    let input = read_input(10);
    timed("part 1", || part1(&input));
    timed("part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const R1: &str = "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################";
    const R2: &str = "#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n#########################";
    const R3: &str = "#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################";

    #[test]
    fn region_costs() {
        assert_eq!(region_cost(R1), 28);
        assert_eq!(region_cost(R2), 36);
        assert_eq!(region_cost(R3), 48);
    }

    #[test]
    fn part1_example() {
        let input = format!("{R1}\n\n{R2}\n\n{R3}\n");
        assert_eq!(part1(&input), 48384);
    }

    #[test]
    fn broadcast_costs() {
        assert_eq!(broadcast_cost(R1), 21);
        assert_eq!(broadcast_cost(R2), 16);
        assert_eq!(broadcast_cost(R3), 34);
    }

    #[test]
    fn part2_example() {
        let input = format!("{R1}\n\n{R2}\n\n{R3}\n");
        assert_eq!(part2(&input), 11424);
    }
}
