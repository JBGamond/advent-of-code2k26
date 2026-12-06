use std::fmt::Display;
use std::fs;
use std::time::Instant;

/// Run `f`, then print its answer along with how long it took.
pub fn timed<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{label}: {answer} ({:?})", start.elapsed());
}

pub fn read_input(day: u8) -> String {
    let path = format!("inputs/day{day:02}.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {path}: {e}"))
}
