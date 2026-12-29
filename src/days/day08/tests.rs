use crate::solution::Solution;

use super::day8::*;

const SAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

#[test]
fn parse() {
    let p = Params {
        start: 60,
        length: 8,
        seed: "abcde".to_string(),
    };
    assert_eq!(Day8::parse(SAMPLE), p);
}

#[test]
fn part1() {
    assert_eq!(Day8::part1(&Day8::parse(SAMPLE)), "dceacbed".to_string());
}
