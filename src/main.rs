mod solution;
use crate::{
    days::{day01::day1::Day1, day05::day5::Day5},
    run::{run, runner},
};

mod days;
mod run;
fn main() {
    runner::<Day1>();

    run(2, 1, days::day02::part1::solve, None);
    run(2, 2, days::day02::part2::solve, None);
    run(3, 1, days::day03::part1::solve, None);
    // run(3, 2, days::day03::part2::solve, None); // slow
    run(4, 1, days::day04::part1::solve, None);
    // run(4, 1, days::day04::part1::solve_fast, Some("fast"));
    run(4, 2, days::day04::part2::solve, None);

    runner::<Day5>();
}
