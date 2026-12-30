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

#[test]
fn part2() {
    assert_eq!(Day8::part2(&Day8::parse(SAMPLE)), "edebcaac".to_string());
}

#[test]
fn map_positions_1() {
    assert_eq!(
        map_positions("12345", 108, 18),
        "545331132543513254".to_string()
    );
}

#[test]
fn map_positions_2() {
    assert_eq!(map_positions("12345", 17, 5), "23153".to_string());
}

#[test]
fn map_positions_3() {
    assert_eq!(map_positions("12345", 25, 6), "311334".to_string());
}

#[test]
fn map_positions_4() {
    assert_eq!(map_positions("12345", 17, 8), "23153452".to_string());
}
