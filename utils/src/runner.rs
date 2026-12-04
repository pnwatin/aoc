use std::{fmt::Display, time::Instant};

pub fn run_part<T: Display>(part: u8, solve: impl FnOnce(&str) -> T, input: &str) {
    let start = Instant::now();
    let result = solve(input);
    let elapsed = start.elapsed();

    println!("Part {part}: {result} ({elapsed:?})");
}
