use crate::{days::day07::day7::Day7, solution::Solution};

const SAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

#[test]
fn solve_part1() {
    let parsed = Day7::parse(SAMPLE);
    assert_eq!(Day7::part1(&parsed), "10185,13797");
}

const SAMPLE2: &str = "\
A is at 0,0
B is +1,+0 from A
C is +2,+0 from A
X is between B and C";

#[test]
fn solve_part2() {
    let parsed = Day7::parse(SAMPLE2);
    assert_eq!(Day7::part2(&parsed), "1,0");
}
