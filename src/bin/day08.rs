use advent_of_code::{read_input, timed};

const PART2_OFFSET: u64 = 100_000_000_000_000;

/// ASSUMPTION (real input not seen yet): three lines in the order seed,
/// start, length, each optionally prefixed by a label ending in ':'
/// (e.g. "Seed: abcde"). Adjust once inputs/day08.txt exists.
fn parse(input: &str) -> (String, u64, usize) {
    let mut values = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.rsplit(':').next().unwrap().trim());
    let seed = values.next().unwrap().to_string();
    let start = values.next().unwrap().parse().unwrap();
    let length = values.next().unwrap().parse().unwrap();
    (seed, start, length)
}

/// Brute force: build the string. Only fine for small positions, so it is
/// kept as a reference implementation for the tests.
#[cfg(test)]
fn extend(seed: &str, needed: usize) -> Vec<u8> {
    let mut s = seed.as_bytes().to_vec();
    let mut n = 1;
    while s.len() < needed {
        let old_len = s.len();
        s.extend_from_within(n - 1..2 * n - 1);
        s[old_len..].reverse();
        n += 1;
    }
    s
}

/// 1 + 2 + ... + n
fn tri(n: u64) -> u64 {
    n * (n + 1) / 2
}

/// The letter at 0-based position `p` of the infinitely extended string,
/// without ever building it.
///
/// After step N the length is `L(N) = seed_len + tri(N)`. Step N appended the
/// block at positions `L(N-1) .. L(N)`, and the j-th letter of that block
/// (0-based) is a reversed copy of the original letter at `2N - 2 - j`,
/// which is much earlier. So: find N, map `p` to that earlier position,
/// repeat until `p` lands inside the seed. Each hop shrinks p to about
/// `2 * sqrt(2p)`, so a handful of hops is enough even for p ~ 1e14.
fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let l0 = seed.len() as u64;
    while p >= l0 {
        let q = p - l0;
        // Smallest N with tri(N) > q, i.e. the step whose block contains p.
        // Start from the float estimate, then fix any rounding error.
        let mut n = ((((8 * q + 1) as f64).sqrt() as u64).saturating_sub(1)) / 2;
        while tri(n) <= q {
            n += 1;
        }
        while n > 1 && tri(n - 1) > q {
            n -= 1;
        }
        let j = q - tri(n - 1);
        p = 2 * n - 2 - j;
    }
    seed[p as usize]
}

/// The `length` letters starting at the `start`-th letter (1-based).
fn password(seed: &str, start: u64, length: usize) -> String {
    let seed = seed.as_bytes();
    (0..length as u64)
        .map(|i| char_at(seed, start - 1 + i) as char)
        .collect()
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse(input);
    password(&seed, start, length)
}

fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    password(&seed, start + PART2_OFFSET, length)
}

fn main() {
    let input = read_input(8);
    timed("part 1", || part1(&input));
    timed("part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extend_example() {
        // Stops as soon as len >= 20, i.e. right after step 5.
        assert_eq!(extend("abcde", 20), b"abcdeacbedccaedebcae");
    }

    #[test]
    fn char_at_matches_brute_force() {
        let seed = "abcde";
        let full = extend(seed, 5000);
        for (p, &c) in full.iter().enumerate().take(5000) {
            assert_eq!(char_at(seed.as_bytes(), p as u64), c, "position {p}");
        }
    }

    #[test]
    fn password_example() {
        assert_eq!(password("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(password("abcde", 60 + PART2_OFFSET, 8), "edebcaac");
    }
}
