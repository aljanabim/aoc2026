use std::{fmt::Display, time::Instant};

pub fn run<F, T>(day: u8, part: u8, solve: F, input: &str, comment: Option<&str>)
where
    F: FnOnce(&str) -> T,
    T: Display,
{
    let start = Instant::now();
    let solution = solve(input);
    let elapsed = start.elapsed();
    let c = match comment {
        None => "",
        Some(s) => &format!(" ({s})"),
    };
    println!("Day {day} Part {part}: {solution:>2} ({elapsed:.2?}){c}");
}
