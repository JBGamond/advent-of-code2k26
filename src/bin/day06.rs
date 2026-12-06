use advent_of_code::{read_input, timed};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

/// Adjacency list: light ID -> IDs of the lights it is wired to.
type Graph = HashMap<u32, Vec<u32>>;

/// Distance from `start` to every reachable light.
fn distances(graph: &Graph, start: u32) -> HashMap<u32, u32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(current) = queue.pop_front() {
        let d = dist[&current];
        for &n in &graph[&current] {
            if let Entry::Vacant(e) = dist.entry(n) {
                e.insert(d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

/// Parse lines such as "5-7,6,2". Connections are undirected, so each
/// pair must be recorded in *both* directions.
fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.lines() {
        // "5-7,6,2" -> ("5", "7,6,2")
        let (id, neighbours) = line.split_once('-').unwrap();
        let id: u32 = id.parse().unwrap();
        for n in neighbours.split(',') {
            let n: u32 = n.parse().unwrap();
            graph.entry(id).or_default().push(n); // id -> n
            graph.entry(n).or_default().push(id); // n -> id
        }
    }
    graph
}

fn part1(input: &str) -> u32 {
    let graph = parse(input);
    let n = graph.len().isqrt() as i32;

    // Two BFS (inside `local_coords`) give every light a (row, col). The
    // farthest corner from (r, c) is reached in
    // max(r, n-1-r) + max(c, n-1-c) hops: the centre minimises that.
    local_coords(&graph)
        .into_iter()
        .min_by_key(|&(_, (r, c))| r.max(n - 1 - r) + c.max(n - 1 - c))
        .map(|(id, _)| id)
        .unwrap()
}

/// A position as (x, y).
type Pos = (i32, i32);

/// Coordinates of every light in an arbitrary frame of its own: pick a
/// corner as origin, then derive each light's (row, col) from BFS distances.
fn local_coords(graph: &Graph) -> HashMap<u32, Pos> {
    // The grid is n x n, so there are n^2 lights.
    let n = graph.len().isqrt() as u32;

    // Corners are the only lights with exactly two wires.
    let corners: Vec<u32> = graph
        .keys()
        .copied()
        .filter(|id| graph[id].len() == 2)
        .collect();

    // Corner A is the origin; corner B is an adjacent one (n - 1 hops away,
    // whereas the opposite corner would be 2 * (n - 1) away).
    let a = corners[0];
    let dist_a = distances(graph, a);
    let b = corners
        .iter()
        .copied()
        .find(|&c| dist_a[&c] == n - 1)
        .unwrap();
    let dist_b = distances(graph, b);

    // With A = (0, 0) and B = (0, n - 1):
    //   dA = r + c,  dB = r + (n - 1 - c)
    let side = n as i32 - 1;
    graph
        .keys()
        .map(|&id| {
            let (da, db) = (dist_a[&id] as i32, dist_b[&id] as i32);
            (id, ((da + db - side) / 2, (da - db + side) / 2))
        })
        .collect()
}

/// Where does `target` end up once the lights in `anchors` are placed at
/// their required coordinates?
fn part2(input: &str, anchors: [(u32, Pos); 3], target: u32) -> Pos {
    let coords = local_coords(&parse(input));

    // The 8 flips/rotations of a square: optionally swap the axes, then
    // optionally negate each one.
    for swap in [false, true] {
        for sx in [1, -1] {
            for sy in [1, -1] {
                let orient = |(r, c): Pos| {
                    let (a, b) = if swap { (c, r) } else { (r, c) };
                    (sx * a, sy * b)
                };

                // The shift that puts the first anchor on its required spot.
                let (first, want) = anchors[0];
                let (ox, oy) = orient(coords[&first]);
                let shift = (want.0 - ox, want.1 - oy);

                let place = |id: u32| {
                    let (x, y) = orient(coords[&id]);
                    (x + shift.0, y + shift.1)
                };

                // This orientation is the right one if it also fits the others.
                if anchors.iter().all(|&(id, want)| place(id) == want) {
                    return place(target);
                }
            }
        }
    }
    panic!("no orientation matches the anchors");
}

fn main() {
    let input = read_input(6);

    timed("part 1", || part1(input.trim()));

    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    timed("part 2", || {
        let (x, y) = part2(input.trim(), anchors, 2026);
        format!("{x},{y}")
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn parse_is_undirected() {
        let g = parse(EXAMPLE);
        assert!(g[&7].contains(&8) && g[&8].contains(&7));
        assert_eq!(g[&6].len(), 4); // 9, 8, 1, 5
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn local_coords_example() {
        let coords = local_coords(&parse(EXAMPLE));
        // 9 lights, all on distinct cells of a 3x3 square.
        let cells: std::collections::HashSet<_> = coords.values().copied().collect();
        assert_eq!(cells.len(), 9);
        assert!(cells
            .iter()
            .all(|&(r, c)| (0..3).contains(&r) && (0..3).contains(&c)));
        // Wired lights are exactly one step apart.
        for (id, neighbours) in parse(EXAMPLE) {
            for n in neighbours {
                let ((r1, c1), (r2, c2)) = (coords[&id], coords[&n]);
                assert_eq!((r1 - r2).abs() + (c1 - c2).abs(), 1);
            }
        }
    }

    #[test]
    fn part2_example() {
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(part2(EXAMPLE, anchors, 7), (12, 22));
    }
}
