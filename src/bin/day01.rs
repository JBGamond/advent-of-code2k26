use advent_of_code::{read_input, timed};
use std::cmp::Reverse;
use std::collections::HashMap;

fn count_ids(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.trim().parse().expect("each line should be a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    counts.into_iter().collect()
}

fn part1(input: &str) -> u64 {
    let mut ranked = count_ids(input);
    ranked.sort_by_key(|&(_, count)| Reverse(count));

    ranked.iter().take(3).map(|&(id, _)| id).product()
}

fn part2(input: &str) -> u64 {
    let mut ranked = count_ids(input);
    ranked.sort_by_key(|&(_, count)| count);

    ranked.iter().take(3).map(|&(id, _)| id).product()
}

fn main() {
    let input = read_input(1);
    timed("part 1", || part1(&input));
    timed("part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
