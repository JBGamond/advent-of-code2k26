use advent_of_code::{read_input, timed};

// Each trace shape is a set of directions, stored as a 4-bit mask.
const UP: u8 = 0b0001;
const DOWN: u8 = 0b0010;
const LEFT: u8 = 0b0100;
const RIGHT: u8 = 0b1000;

/// (character, connections, base print time)
const SHAPES: [(u8, u8, u64); 6] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
];

type Grid = Vec<Vec<u8>>;
type Shape = (u8, u8, u64);

fn parse(input: &str) -> Grid {
    input.lines().map(|l| l.as_bytes().to_vec()).collect()
}

/// Connection mask of a trace character, or `None` for `#` and `.`.
fn mask_of(c: u8) -> Option<u8> {
    SHAPES.iter().find(|s| s.0 == c).map(|s| s.1)
}

/// Fill in every `.` that can only be a single shape, repeating until
/// nothing changes. Returns the resulting grid.
fn deduce(mut grid: Grid) -> Grid {
    loop {
        // Collect the changes first: we can't write to `grid` while the
        // iterators below hold shared borrows of it.
        let mut changes = Vec::new();
        for (r, line) in grid.iter().enumerate() {
            for (c, &ch) in line.iter().enumerate() {
                if ch != b'.' {
                    continue;
                }
                let mut candidates = SHAPES.iter().filter(|s| compatible(&grid, r, c, s.1));
                if let (Some(only), None) = (candidates.next(), candidates.next()) {
                    changes.push((r, c, only.0));
                }
            }
        }
        if changes.is_empty() {
            return grid;
        }
        for (r, c, ch) in changes {
            grid[r][c] = ch;
        }
    }
}

/// (direction bit, row delta, col delta, opposite direction bit)
const DIRS: [(u8, isize, isize, u8); 4] = [
    (UP, -1, 0, DOWN),
    (DOWN, 1, 0, UP),
    (LEFT, 0, -1, RIGHT),
    (RIGHT, 0, 1, LEFT),
];

/// The byte at `(r + dr, c + dc)`, or `None` when off the grid.
fn neighbour(grid: &Grid, r: usize, c: usize, dr: isize, dc: isize) -> Option<u8> {
    let r = r.checked_add_signed(dr)?;
    let c = c.checked_add_signed(dc)?;
    grid.get(r)?.get(c).copied()
}

/// Can a trace with connection mask `mask` sit at `(r, c)`?
fn compatible(grid: &Grid, r: usize, c: usize, mask: u8) -> bool {
    DIRS.iter().all(|&(dir, dr, dc, opposite)| {
        let n = neighbour(grid, r, c, dr, dc);
        if mask & dir != 0 {
            // We connect this way: need a non-obstruction neighbour that,
            // if it is a known trace, connects back.
            match n {
                None | Some(b'#') => false,
                Some(b'.') => true,
                Some(ch) => mask_of(ch).is_some_and(|m| m & opposite != 0),
            }
        } else {
            // We don't connect this way: a known neighbour must not point at us.
            n.and_then(mask_of).is_none_or(|m| m & opposite == 0)
        }
    })
}

/// Sum of base_time * (1 + row + 1000 * col) over every known trace.
fn print_time(grid: &Grid) -> u64 {
    let mut total = 0;
    for (row, line) in grid.iter().enumerate() {
        for (col, &c) in line.iter().enumerate() {
            if let Some(&(_, _, time)) = SHAPES.iter().find(|s| s.0 == c) {
                total += time * (1 + row as u64 + 1000 * col as u64);
            }
        }
    }
    total
}

fn part1(input: &str) -> u64 {
    print_time(&deduce(parse(input)))
}

/// Shapes that could legally sit at the `.` at `(r, c)`.
fn candidates(grid: &Grid, r: usize, c: usize) -> Vec<&'static Shape> {
    SHAPES
        .iter()
        .filter(|s| compatible(grid, r, c, s.1))
        .collect()
}

/// Like `deduce`, but a `.` with no candidate (or two forced tiles that clash)
/// is a contradiction: returns `None`.
fn propagate(mut grid: Grid) -> Option<Grid> {
    loop {
        let mut changes = Vec::new();
        for (r, line) in grid.iter().enumerate() {
            for (c, &ch) in line.iter().enumerate() {
                if ch != b'.' {
                    continue;
                }
                let cs = candidates(&grid, r, c);
                match cs.len() {
                    0 => return None,
                    1 => changes.push((r, c, cs[0].0, cs[0].1)),
                    _ => {}
                }
            }
        }
        if changes.is_empty() {
            return Some(grid);
        }
        for (r, c, ch, mask) in changes {
            // Forced tiles were computed from the same snapshot, so re-check
            // against the ones already written in this pass.
            if !compatible(&grid, r, c, mask) {
                return None;
            }
            grid[r][c] = ch;
        }
    }
}

/// Follow known traces from `start` in direction `dir`. `Some(len)` if the
/// walk comes back to `start` (a closed loop of `len` tiles), `None` if it
/// runs into a `.`, `#` or the edge.
fn walk(
    grid: &Grid,
    start: (usize, usize),
    mut dir: u8,
    visited: &mut [Vec<bool>],
) -> Option<usize> {
    let (mut r, mut c) = start;
    let mut len = 0;
    loop {
        let &(_, dr, dc, opposite) = DIRS.iter().find(|d| d.0 == dir)?;
        let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
        let mask = mask_of(*grid.get(nr)?.get(nc)?);
        len += 1;
        if (nr, nc) == start {
            return Some(len);
        }
        let mask = mask?;
        visited[nr][nc] = true;
        dir = mask & !opposite;
        (r, c) = (nr, nc);
    }
}

/// False if the known traces already form a closed loop that doesn't cover
/// every tile (it can never be extended into a single loop).
fn loops_ok(grid: &Grid, total: usize) -> bool {
    let mut visited: Vec<Vec<bool>> = grid.iter().map(|l| vec![false; l.len()]).collect();
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            let Some(mask) = mask_of(grid[r][c]) else {
                continue;
            };
            if visited[r][c] {
                continue;
            }
            visited[r][c] = true;
            let first = mask.isolate_lowest_one();
            let closed = walk(grid, (r, c), first, &mut visited);
            match closed {
                Some(len) if len != total => return false,
                Some(_) => {}
                None => {
                    walk(grid, (r, c), mask ^ first, &mut visited);
                }
            }
        }
    }
    true
}

/// Backtracking search: propagate, prune short loops, branch on the `.`
/// with the fewest candidates.
fn solve(grid: Grid, total: usize) -> Option<Grid> {
    let grid = propagate(grid)?;
    if !loops_ok(&grid, total) {
        return None;
    }
    let mut best: Option<(usize, usize, Vec<&'static Shape>)> = None;
    for (r, line) in grid.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == b'.' {
                let cs = candidates(&grid, r, c);
                if best.as_ref().is_none_or(|b| cs.len() < b.2.len()) {
                    best = Some((r, c, cs));
                }
            }
        }
    }
    let Some((r, c, cs)) = best else {
        return Some(grid); // fully resolved and loops_ok => one single loop
    };
    cs.into_iter().find_map(|s| {
        let mut next = grid.clone();
        next[r][c] = s.0;
        solve(next, total)
    })
}

fn part2(input: &str) -> u64 {
    let grid = parse(input);
    let total = grid.iter().flatten().filter(|&&c| c != b'#').count();
    print_time(&solve(grid, total).expect("no single-loop repair exists"))
}

fn main() {
    let input = read_input(9);
    timed("part 1", || part1(&input));
    timed("part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const EX2: &str = "F-7\n|#|\nL-J";
    const EX3: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    #[test]
    fn mask_of_works() {
        assert_eq!(mask_of(b'F'), Some(DOWN | RIGHT));
        assert_eq!(mask_of(b'#'), None);
    }

    #[test]
    fn print_time_of_known_tiles_only() {
        // Fully known board: no deduction needed.
        assert_eq!(print_time(&parse(EX2)), 50104);
    }

    #[test]
    fn part1_example1() {
        assert_eq!(part1(EX1), 290521);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(EX2), 50104);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(EX3), 1853455);
    }

    #[test]
    fn part2_example1() {
        assert_eq!(part2(EX1), 662985);
    }

    #[test]
    fn part2_example3() {
        assert_eq!(part2(EX3), 2663193);
    }

    #[test]
    fn deduce_example1() {
        let expected = parse("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
        assert_eq!(deduce(parse(EX1)), expected);
    }
}
