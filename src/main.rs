use std::fs;

use crate::utils::run;

mod days;
mod utils;
fn main() {
    let day01_input = &fs::read_to_string("inputs/day01.txt").expect("could not read input file");
    run(1, 1, days::day01::part1::solve, day01_input);
    run(1, 2, days::day01::part2::solve, day01_input);
    let day02_input = &fs::read_to_string("inputs/day02.txt").expect("could not read input file");
    run(2, 1, days::day02::part1::solve, day02_input);
    run(2, 2, days::day02::part2::solve, day02_input);
    let day03_input = &fs::read_to_string("inputs/day03.txt").expect("could not read input file");
    run(2, 1, days::day03::part1::solve, day03_input);
    run(2, 2, days::day03::part2::solve, day03_input);
}
