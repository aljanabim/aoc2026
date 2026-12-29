use crate::{days::day08::day8::Day8, run::runner};

mod solution;

mod days;
mod run;
fn main() {
    // runner::<Day1>();
    // runner::<Day2>();

    // run(3, 1, days::day03::part1::solve, None);
    // run(3, 2, days::day03::part2::solve, None); // slow
    // run(4, 1, days::day04::part1::solve, None);
    // run(4, 2, days::day04::part2::solve, None);

    // runner::<Day5>();
    // runner::<Day6>();
    // runner::<Day7>();
    runner::<Day8>();
}
