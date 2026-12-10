use std::{fmt::Display, time::Instant};

pub fn run<F, T>(day: u8, part: u8, solve: F, input: &str)
where
    F: FnOnce(&str) -> T,
    T: Display,
{
    let start = Instant::now();
    let solution = solve(input);
    let elapsed = start.elapsed();
    println!("Day {day} Part {part}: {solution:>2} ({elapsed:.2?})");
}
