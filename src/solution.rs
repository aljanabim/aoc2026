use std::fmt::Display;

pub trait Solution {
    type Input;
    type Answer1: Display;
    type Answer2: Display;
    const DAY: u8;

    fn parse(input: &str) -> Self::Input;
    fn part1(input: &Self::Input) -> Self::Answer1;
    fn part2(input: &Self::Input) -> Self::Answer2;
}
