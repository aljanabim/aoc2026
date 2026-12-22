use crate::{days::day01::day1::Day1, solution::Solution};

#[cfg(test)]
const SAMPLE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

#[test]
fn solve_part1() {
    let parsed = Day1::parse(SAMPLE);
    assert_eq!(Day1::part1(&parsed), 186276);
}

#[test]
fn solve_part2() {
    let parsed = Day1::parse(SAMPLE);
    assert_eq!(Day1::part2(&parsed), 193050);
}
