use advent_of_code::{read_input, timed};

/// What an instruction does to the accumulator.
enum Op {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubFrom(i64),
}

/// The optional `if acc < Y` / `if acc > Y` suffix.
enum Cond {
    Less(i64),
    Greater(i64),
}

struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

/// Parse one line per instruction.
/// Hint: `split_whitespace().collect::<Vec<_>>()` + slice patterns (see day 7).
fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (op, cond) = match words.as_slice() {
                ["acc", "=", "acc", "+", x, rest @ ..] => (Op::Add(x.parse().unwrap()), rest),
                ["acc", "=", x, "-", "acc", rest @ ..] => (Op::SubFrom(x.parse().unwrap()), rest),
                _ => panic!("unrecognised line: {line}"),
            };
            let cond = match cond {
                [] => None,
                ["if", "acc", "<", y] => Some(Cond::Less(y.parse().unwrap())),
                ["if", "acc", ">", y] => Some(Cond::Greater(y.parse().unwrap())),
                _ => panic!("unrecognised condition: {line}"),
            };
            Instruction { op, cond }
        })
        .collect()
}

/// Run the program on `start` and return the final accumulator.
fn run(program: &[Instruction], start: i64) -> i64 {
    program.iter().fold(start, |acc, ins| {
        let runs = match ins.cond {
            None => true,
            Some(Cond::Less(y)) => acc < y,
            Some(Cond::Greater(y)) => acc > y,
        };
        match (runs, &ins.op) {
            (false, _) => acc,
            (true, Op::Add(x)) => acc + x,
            (true, Op::SubFrom(x)) => x - acc,
        }
    })
}

fn part1(input: &str) -> i64 {
    run(&parse(input), 2026)
}

/// Intersect the interval `lo..=hi` with where `cond` evaluates to `truth`.
/// An empty result has `lo > hi`.
fn clip(cond: &Option<Cond>, lo: i64, hi: i64, truth: bool) -> (i64, i64) {
    match (cond, truth) {
        (None, true) => (lo, hi),
        (None, false) => (1, 0),
        (Some(Cond::Less(y)), false) => (lo.max(*y), hi),
        (Some(Cond::Greater(y)), true) => (lo.max(*y + 1), hi),
        (Some(Cond::Greater(y)), false) => (lo, hi.min(*y)),
        (Some(Cond::Less(y)), true) => (lo, hi.min(*y - 1)),
    }
}

/// Sort intervals and join those that overlap or touch.
fn merge(mut v: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    v.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

/// Count the starting values that end at `target`, by running the program
/// backwards.
///
/// We keep a set of disjoint intervals of accumulator values that still lead to
/// `target`. Undoing one instruction gives, for each interval, up to two
/// preimages (disjoint, since an accumulator value either satisfies the
/// condition or doesn't):
///
/// - values that skipped the instruction: the interval minus the condition;
/// - values that ran it: the inverted interval, restricted to the condition.
///
/// Both ops invert to a shift or a reflection, so intervals stay intervals.
/// Touching intervals are merged after every step to keep the set small.
fn count_starts(program: &[Instruction], target: i64) -> i64 {
    let mut set = vec![(target, target)];
    for ins in program.iter().rev() {
        let mut prev = Vec::with_capacity(set.len() * 2);
        for (lo, hi) in set {
            prev.push(clip(&ins.cond, lo, hi, false));
            let (a, b) = match ins.op {
                Op::Add(x) => (lo - x, hi - x),
                Op::SubFrom(x) => (x - hi, x - lo),
            };
            prev.push(clip(&ins.cond, a, b, true));
        }
        prev.retain(|(a, b)| a <= b);
        set = merge(prev);
    }
    set.iter().map(|(lo, hi)| hi - lo + 1).sum()
}

fn part2(input: &str) -> i64 {
    count_starts(&parse(input), 2026)
}

fn main() {
    let input = read_input(11);
    timed("part 1", || part1(&input));
    timed("part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
