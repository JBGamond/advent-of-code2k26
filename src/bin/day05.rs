use advent_of_code::{read_input, timed};
use std::collections::HashSet;

/// One microwave button. `A`/`B` from the puzzle are the payloads.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Button {
    Append(u64),     // [A]
    Mul(u64),        // [*A]
    Div(u64),        // [/A]
    Replace(u8, u8), // [A->B] (digits)
    Oct,             // [oct]
    Bksp,            // [bksp]
}

/// Parse one token such as "[*9]" or "[1->9]".
fn parse_button(token: &str) -> Button {
    let inner = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .expect("button must be wrapped in [ ]");

    match inner {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        _ => {
            if let Some(n) = inner.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = inner.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if let Some((a, b)) = inner.split_once("->") {
                Button::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else {
                Button::Append(inner.parse().unwrap())
            }
        }
    }
}

/// Value on the screen after pressing `button`, or `None` if the press is
/// impossible (overflow of `u64`, division by zero).
fn press(value: u64, button: Button) -> Option<u64> {
    match button {
        // "0" + "3" = "03", and parsing "03" gives 3: the 0 case is free.
        Button::Append(a) => format!("{value}{a}").parse().ok(),
        Button::Mul(a) => value.checked_mul(a),
        Button::Div(a) => value.checked_div(a), // None when a == 0
        Button::Replace(a, b) => {
            let from = char::from_digit(a.into(), 10)?;
            let to = char::from_digit(b.into(), 10)?;
            value
                .to_string()
                .replace(from, &to.to_string())
                .parse()
                .ok()
        }
        Button::Oct => format!("{value:o}").parse().ok(),
        Button::Bksp => Some(value / 10), // 7 / 10 == 0
    }
}

fn part1(input: &str) -> u64 {
    let buttons: Vec<Button> = input.split_whitespace().map(parse_button).collect();

    // 0 presses: only the initial screen value is reachable.
    let mut reachable: HashSet<u64> = HashSet::from([0]);
    for _ in 0..3 {
        // Build the next layer separately: we can't mutate `reachable`
        // while iterating over it.
        let next: Vec<u64> = reachable
            .iter()
            .flat_map(|&v| buttons.iter().filter_map(move |&b| press(v, b)))
            .collect();
        reachable.extend(next); // keep old values: "at most" three presses
    }
    reachable.iter().sum()
}

/// Every value reachable with any number of presses, on a screen that
/// shows at most four digits (a press that would overflow does nothing).
fn part2(input: &str) -> u64 {
    let buttons: Vec<Button> = input.split_whitespace().map(parse_button).collect();

    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier = vec![0]; // values discovered in the last round
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &v in &frontier {
            for &b in &buttons {
                if let Some(n) = press(v, b).filter(|&n| n < 10_000) {
                    // `insert` returns true only if `n` was not there yet.
                    if seen.insert(n) {
                        next.push(n);
                    }
                }
            }
        }
        frontier = next;
    }
    seen.iter().sum()
}

fn main() {
    let input = read_input(5);

    timed("part 1", || part1(input.trim()));
    timed("part 2", || part2(input.trim()));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn press_examples() {
        assert_eq!(press(123, Button::Mul(11)), Some(1353));
        assert_eq!(press(118, Button::Div(7)), Some(16));
        assert_eq!(press(101, Button::Replace(1, 8)), Some(808));
        assert_eq!(press(123, Button::Oct), Some(173));
        assert_eq!(press(26, Button::Bksp), Some(2));
        assert_eq!(press(0, Button::Append(3)), Some(3));
        assert_eq!(press(3, Button::Append(3)), Some(33));
    }

    #[test]
    fn press_impossible() {
        assert_eq!(press(u64::MAX, Button::Mul(2)), None);
        assert_eq!(press(5, Button::Div(0)), None);
        assert_eq!(press(u64::MAX, Button::Append(1)), None);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
