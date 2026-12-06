use advent_of_code::{read_input, timed};

/// Smallest number of instructions able to print `barcode`
/// (`?` = any color, so it never conflicts).
fn min_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    'periods: for p in 1..=bytes.len() {
        let mut pattern: Vec<Option<u8>> = vec![None; p];

        for (i, &c) in bytes.iter().enumerate() {
            if c == b'?' {
                continue;
            }
            match pattern[i % p] {
                None => pattern[i % p] = Some(c),
                Some(x) if x != c => continue 'periods, // conflict: p too small
                Some(_) => {}                           // same color: fine
            }
        }
        return p; // no conflict for this p, and it is the smallest
    }
    unreachable!("p == len always works")
}

fn part1(input: &str) -> usize {
    input.lines().map(min_instructions).sum()
}

fn part2(input: &str) -> usize {
    // `lines()` strips the newlines (and any `\r`); `collect` glues the pieces.
    let barcode: String = input.lines().collect();
    min_instructions(&barcode)
}

fn main() {
    let input = read_input(4);
    timed("part 1", || part1(input.trim()));
    timed("part 2", || part2(input.trim()));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn each_barcode() {
        let expected = [3, 2, 5, 4, 1, 1];
        for (line, want) in EXAMPLE.lines().zip(expected) {
            assert_eq!(min_instructions(line), want, "barcode {line}");
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
