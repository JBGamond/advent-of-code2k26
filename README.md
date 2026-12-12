# Advent of Code

My [Advent of Code](https://adventofcode.com) solutions, written in Rust as a way to learn the language.

## Setup

Rust is provided by a Nix dev shell (`flake.nix`: `cargo`, `rustc`, `rustfmt`, `clippy`, `rust-analyzer`).

- With [direnv](https://direnv.net) + nix-direnv: `direnv allow` once, and the shell loads automatically on `cd`.
- Without direnv: `nix develop`.
- In a non-interactive shell (scripts, agents), prefix commands with `direnv exec .`, e.g. `direnv exec . cargo test`.

## Puzzle inputs

Save each day's input as `inputs/dayNN.txt` (e.g. `inputs/day01.txt`). The `inputs/` directory is gitignored: puzzle inputs are personal to each account and must not be committed.

## Usage

Run all commands from the repo root, since inputs are read relative to it.

```bash
cargo run --bin day01            # run a day (reads inputs/day01.txt)
cargo test --bin day01           # run a day's tests
cargo test --bin day01 part1     # run a single test (name filter)
cargo clippy                     # lint
cargo fmt                        # format
```

## Layout

```
src/
  lib.rs          shared helpers (read_input(day) loads inputs/dayNN.txt)
  bin/
    dayNN.rs      one binary per day
notes/
  dayNN.md        Rust concepts used in each day's solution, for review
inputs/           local puzzle inputs (gitignored)
```

Each `dayNN.rs` exposes `part1` and `part2` functions taking `&str`, with unit tests built from the puzzle's example input.

### Starting a new day

Copy the previous day's file (`cp src/bin/day01.rs src/bin/day02.rs`), update the day number passed to `read_input`, replace the example tests, and implement `part1`/`part2`.

## Progress

| Day | Part 1 | Part 2 |
|-----|--------|--------|
| 01  | ✔      | ✔      |
| 02  | ✔      | ✔      |
| 03  | ✔      | ✔      |
| 04  | ✔      | ✔      |
| 05  | ✔      | ✔      |
| 06  | ✔      | ✔      |
| 07  | ✔      | ✔      |
| 08  | ✔      | ✔      |
| 09  | ✔      | ✔      |
| 10  | ✔      | ✔      |
| 11  | ✔      | ✔      |
| 12  | ✔      | –      |
