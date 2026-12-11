use std::collections::HashSet;

pub mod part1;
pub mod part2;

pub fn parse(input: &str) -> HashSet<(usize, usize)> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
    let mut set = HashSet::new();
    for (row, line) in lines.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                set.insert((row, col));
            }
        }
    }

    set
}
