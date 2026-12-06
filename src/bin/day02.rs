use advent_of_code::{read_input, timed};

const COLORS: &str = "roygbv";

/// Position of a color in the repeating `roygbv` pattern (r=0 … v=5).
fn color_index(c: char) -> usize {
    COLORS.find(c).expect("color should be one of roygbv")
}

fn part1(input: &str) -> usize {
    let mut cur = 0;
    let mut total = 0;

    for c in input.chars() {
        let next = color_index(c);
        let dist = (next + 6 - cur) % 6;
        total += if dist == 0 { 6 } else { dist };
        cur = next;
    }

    total
}

fn part2(input: &str) -> usize {
    let mut counts = [0usize; 6];
    for c in input.chars() {
        let idx = color_index(c);
        counts[idx] += 1;
    }

    let mut cur = 0;
    let mut total = 0;

    for _ in 0..input.len() {
        let dist = (1..=6)
            .rev()
            .find(|&d| counts[(cur + d) % 6] > 0)
            .expect("an instruction should remain");
        let next = (cur + dist) % 6;
        counts[next] -= 1;
        total += dist;
        cur = next;
    }

    total
}

fn main() {
    let input = read_input(2);
    timed("part 1", || part1(input.trim()));
    timed("part 2", || part2(input.trim()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
