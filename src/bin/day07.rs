use advent_of_code::{read_input, timed};
use std::collections::HashMap;

/// One line of the instructions, minus the name on the left.
enum Rule {
    /// "X is at 123,456"
    At(i64, i64),
    /// "Y is -2,+8 from X": (X, dx, dy)
    Offset(String, i64, i64),
    /// "Z is between X and Y"
    Between(String, String),
}

/// Parse every line into `(name, Rule)`. A name can appear on several lines
/// (each one is a separate fact), so this is a list, not a map.
fn parse(input: &str) -> Vec<(String, Rule)> {
    let mut rules = Vec::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (name, rule) = match words.as_slice() {
            [name, "is", "at", xy] => {
                let (x, y) = parse_pair(xy);
                (name, Rule::At(x, y))
            }
            [name, "is", delta, "from", other] => {
                let (dx, dy) = parse_pair(delta);
                (name, Rule::Offset(other.to_string(), dx, dy))
            }
            [name, "is", "between", a, "and", b] => {
                (name, Rule::Between(a.to_string(), b.to_string()))
            }
            _ => panic!("unrecognised line: {line}"),
        };
        rules.push((name.to_string(), rule));
    }
    rules
}

/// "-2,+8" -> (-2, 8). `i64::from_str` accepts a leading `+`.
fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

type Pos = (i64, i64);

const EPS: f64 = 1e-9;

/// Column number of `name`, allocating a new one the first time we see it.
fn column<'a>(columns: &mut HashMap<&'a str, usize>, name: &'a str) -> usize {
    let next = columns.len();
    *columns.entry(name).or_insert(next)
}

/// Every rule is a linear equation over the unknown coordinates:
///   X is at c            ->  X           = c
///   Y is d from X        ->  Y - X       = d
///   Z between X and Y    ->  2Z - X - Y  = 0
/// Some locations are only pinned down in combination (e.g. two offsets
/// that cancel), which step-by-step deduction can't see, so we solve the
/// whole system with Gauss-Jordan elimination. The x and y coordinates share
/// the same coefficients, so each row carries two right-hand sides.
fn locate(input: &str, target: &str) -> Pos {
    let rules = parse(input);

    // 1. Number the unknowns.
    let mut columns: HashMap<&str, usize> = HashMap::new();
    for (name, rule) in &rules {
        column(&mut columns, name);
        match rule {
            Rule::At(..) => {}
            Rule::Offset(from, ..) => {
                column(&mut columns, from);
            }
            Rule::Between(a, b) => {
                column(&mut columns, a);
                column(&mut columns, b);
            }
        }
    }
    let n = columns.len();

    // 2. One row per rule: n coefficients, then the x and y right-hand sides.
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (name, rule) in &rules {
        let mut row = vec![0.0; n + 2];
        row[columns[name.as_str()]] += 1.0;
        match rule {
            Rule::At(x, y) => {
                row[n] = *x as f64;
                row[n + 1] = *y as f64;
            }
            Rule::Offset(from, dx, dy) => {
                row[columns[from.as_str()]] -= 1.0;
                row[n] = *dx as f64;
                row[n + 1] = *dy as f64;
            }
            Rule::Between(a, b) => {
                row[columns[name.as_str()]] += 1.0; // total coefficient 2
                row[columns[a.as_str()]] -= 1.0;
                row[columns[b.as_str()]] -= 1.0;
            }
        }
        rows.push(row);
    }

    // 3. Gauss-Jordan elimination (reduced row echelon form).
    let mut pivot_row = 0;
    for col in 0..n {
        if pivot_row == rows.len() {
            break;
        }
        // Partial pivoting: the largest coefficient keeps rounding errors small.
        let best = (pivot_row..rows.len())
            .max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs()))
            .unwrap();
        if rows[best][col].abs() < EPS {
            continue; // no equation pins this unknown: it is a free variable
        }
        rows.swap(pivot_row, best);
        let p = rows[pivot_row][col];
        rows[pivot_row].iter_mut().for_each(|v| *v /= p);
        let pivot = rows[pivot_row].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let factor = row[col];
            if i != pivot_row && factor.abs() > EPS {
                row.iter_mut()
                    .zip(&pivot)
                    .for_each(|(v, pv)| *v -= factor * pv);
            }
        }
        pivot_row += 1;
    }

    // 4. The target is known iff some row mentions only the target.
    let t = *columns
        .get(target)
        .unwrap_or_else(|| panic!("{target} is not in the instructions"));
    rows.iter()
        .find(|row| (row[t] - 1.0).abs() < EPS && (0..n).all(|j| j == t || row[j].abs() < EPS))
        .map(|row| (row[n].round() as i64, row[n + 1].round() as i64))
        .unwrap_or_else(|| panic!("{target} is not uniquely determined"))
}

fn part1(input: &str) -> Pos {
    locate(input, "SHOVEL")
}

fn part2(input: &str) -> Pos {
    locate(input, "X")
}

fn main() {
    let input = read_input(7);
    timed("part 1", || format!("{:?}", part1(&input)));
    timed("part 2", || format!("{:?}", part2(&input)));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }
}
