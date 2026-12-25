mod solution;
use crate::{
    days::{
        day01::day1::Day1, day02::day2::Day2, day05::day5::Day5, day06::day6::Day6,
        day07::day7::Day7,
    },
    run::{run, runner},
};

mod days;
mod run;
fn main() {
    runner::<Day1>();
    runner::<Day2>();

    run(3, 1, days::day03::part1::solve, None);
    // run(3, 2, days::day03::part2::solve, None); // slow
    run(4, 1, days::day04::part1::solve, None);
    run(4, 2, days::day04::part2::solve, None);

    runner::<Day5>();
    runner::<Day6>();
    runner::<Day7>();
}
