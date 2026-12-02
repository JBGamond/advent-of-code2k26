# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Collaboration mode

The user is using Advent of Code to learn Rust. Work together, step by step, rather than delivering finished solutions:
- Explain Rust concepts as they come up (ownership/borrowing, iterators, `Option`/`Result`, parsing, pattern matching, etc.).
- Propose an approach, then let the user write or attempt pieces before supplying full code.
- Point out idiomatic alternatives and `clippy` suggestions as teaching moments.
- For each day, write the Rust explanations into `notes/dayNN.md` (create it with the day's code, update it when the code changes). The user uses these to review.
- When a day's part is completed, update the Progress table at the end of `README.md` (add the day's row, tick the finished part).

## Environment

Rust is only available inside the Nix dev shell (`flake.nix` + `.envrc`). Agent shells are non-interactive, so prefix commands with `direnv exec .`.

## Commands

```bash
direnv exec . cargo run --bin day01            # run a day (reads inputs/day01.txt)
direnv exec . cargo test --bin day01           # run a day's tests
direnv exec . cargo test --bin day01 part1     # single test (name filter)
direnv exec . cargo clippy                     # lint
direnv exec . cargo fmt                        # format
```

## Layout

- One binary per day: `src/bin/dayNN.rs`, each with `part1`/`part2` functions taking `&str` and unit tests built from the puzzle's example input. Start a new day by copying the previous one.
- `src/lib.rs` holds shared helpers (`read_input(day)` reads `inputs/dayNN.txt`, relative to the repo root, so run cargo from there).
- `inputs/` is gitignored. Puzzle inputs must stay local; never commit them.
