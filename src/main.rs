use std::fs;

use crate::utils::run;

mod days;
mod utils;
fn main() {
    let day01_input = &fs::read_to_string("inputs/day01.txt").expect("could not read input file");
    run(1, 1, days::day01::part1::solve, day01_input, None);
    run(1, 2, days::day01::part2::solve, day01_input, None);
    let day02_input = &fs::read_to_string("inputs/day02.txt").expect("could not read input file");
    run(2, 1, days::day02::part1::solve, day02_input, None);
    run(2, 2, days::day02::part2::solve, day02_input, None);
    let day03_input = &fs::read_to_string("inputs/day03.txt").expect("could not read input file");
    run(3, 1, days::day03::part1::solve, day03_input, None);
    // run(3, 2, days::day03::part2::solve, day03_input);
    let day04_input = &fs::read_to_string("inputs/day04.txt").expect("could not read input file");
    run(4, 1, days::day04::part1::solve, day04_input, None);
    run(
        4,
        1,
        days::day04::part1::solve_fast,
        day04_input,
        Some("fast"),
    );
    run(4, 2, days::day04::part2::solve, day04_input, None);
}
