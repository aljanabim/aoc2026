use super::*;
use crate::{days::day05::day5::Day5, solution::Solution};

#[test]
fn test_solve_sample() {
    let parsed = Day5::parse(SAMPLE);
    assert_eq!(Day5::part1(&parsed), 4268);
}
