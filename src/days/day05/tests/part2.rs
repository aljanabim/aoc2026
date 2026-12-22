use crate::{days::day05::day5::Day5, solution::Solution};

use super::*;

#[test]
fn test_solve_min() {
    let parsed = Day5::parse("[9]");
    assert_eq!(Day5::part2(&parsed), 11106);
}

#[test]
fn test_solve_sample() {
    let parsed = Day5::parse(SAMPLE);
    assert_eq!(Day5::part2(&parsed), 35332647);
}
