use crate::solution::Solution;
use std::{fmt::Display, fs, time::Instant};

pub fn run<F, T>(day: u8, part: u8, solve: F, comment: Option<&str>)
where
    F: FnOnce(&str) -> T,
    T: Display,
{
    let input = &fs::read_to_string(format!("inputs/day{:02}.txt", day))
        .expect("could not read input file");
    let start = Instant::now();
    let solution = solve(input);
    let elapsed = start.elapsed();
    let c = match comment {
        None => "",
        Some(s) => &format!(" ({s})"),
    };
    println!("Day {day} Part {part}: {solution:>2} ({elapsed:.2?}){c}");
}

pub fn runner<S: Solution>() {
    // Parse
    let input = &fs::read_to_string(format!("inputs/day{:02}.txt", S::DAY))
        .expect("could not read input file");
    let parsed = S::parse(input);

    // Solve part 1
    let timer = Instant::now();
    let answer1 = S::part1(&parsed);
    println!(
        "Day {:02} > Part 1\t| {:>12}\t| {:>10.2?}",
        S::DAY,
        answer1,
        timer.elapsed()
    );

    // Solve part 2
    let timer = Instant::now();
    let answer2 = S::part2(&parsed);
    println!(
        "Day {:02} > Part 2\t| {:>12}\t| {:>10.2?}",
        S::DAY,
        answer2,
        timer.elapsed()
    );
}
