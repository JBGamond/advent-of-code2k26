use advent_of_code::{read_input, timed};

/// Parse the map into a grid where `true` means a tree (`#`).
fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

/// Is there a tree at `(r, c)`? Anything outside the grid counts as "no tree".
fn is_tree(grid: &[Vec<bool>], r: isize, c: isize) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    grid.get(r as usize)
        .and_then(|row| row.get(c as usize))
        .copied()
        .unwrap_or(false)
}

/// Walk the grid and yield the `(row, col)` of every tree.
fn trees(grid: &[Vec<bool>]) -> impl Iterator<Item = (isize, isize)> + '_ {
    grid.iter().enumerate().flat_map(|(r, row)| {
        row.iter()
            .enumerate()
            .filter(|&(_, &tree)| tree)
            .map(move |(c, _)| (r as isize, c as isize))
    })
}

fn part1(input: &str) -> usize {
    let grid = parse(input);
    let size = grid.len().max(grid[0].len()) as isize;
    let mut count = 0;

    for (r, c) in trees(&grid) {
        for k in 1..size {
            if is_tree(&grid, r, c + k) && is_tree(&grid, r + k, c) && is_tree(&grid, r + k, c + k)
            {
                count += 1;
            }
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let grid = parse(input);
    let size = grid.len().max(grid[0].len()) as isize;
    let mut count = 0;

    for (r, c) in trees(&grid) {
        for a in 1..size {
            for b in 0..size {
                if is_tree(&grid, r + a, c + b)
                    && is_tree(&grid, r - b, c + a)
                    && is_tree(&grid, r + a - b, c + b + a)
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn main() {
    let input = read_input(3);
    timed("part 1", || part1(input.trim()));
    timed("part 2", || part2(input.trim()));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each example is a list of rows plus the expected number of squares.
    const EXAMPLES: &[(&[&str], usize)] = &[
        // maps with one square
        (&["#...#", ".....", ".....", ".....", "#...#"], 1),
        (&[".#..#", ".....", ".....", ".#..#", "....."], 1),
        (&[".....", ".....", ".##..", ".##..", "....."], 1),
        (&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
        // maps with two squares
        (&["#..#", ".##.", ".##.", "#..#"], 2),
        (&["#...#", ".....", "..#.#", ".....", "#.#.#"], 2),
        (
            &[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
            ],
            2,
        ),
        (&[".##..", ".##.#", ".....", "#.##.", "..##."], 2),
        // five squares (four small, one large)
        (&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"], 5),
        // thirty squares
        (&["#####", "#####", "#####", "#####", "#####"], 30),
    ];

    #[test]
    fn part1_examples() {
        for (rows, expected) in EXAMPLES {
            let input = rows.join("\n");
            assert_eq!(part1(&input), *expected, "map:\n{input}");
        }
    }

    /// Same format as `EXAMPLES`, but squares may be rotated.
    const EXAMPLES_ROTATED: &[(&[&str], usize)] = &[
        // maps with one square
        (&["#...#", ".....", ".....", ".....", "#...#"], 1),
        (&[".#...", "....#", ".....", "#....", "...#."], 1),
        (&["..#..", ".....", "#...#", ".....", "..#.."], 1),
        (
            &[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
            ],
            1,
        ),
        // maps with six squares (four small, one medium, one large)
        (
            &[
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
            ],
            6,
        ),
        (
            &[
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
            ],
            6,
        ),
        // five squares
        (&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 5),
        // 196 squares
        (
            &[
                "#######", "#######", "#######", "#######", "#######", "#######", "#######",
            ],
            196,
        ),
    ];

    #[test]
    fn part2_examples() {
        for (rows, expected) in EXAMPLES_ROTATED {
            let input = rows.join("\n");
            assert_eq!(part2(&input), *expected, "map:\n{input}");
        }
    }
}
