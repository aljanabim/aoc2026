use std::collections::HashMap;

use super::utils::*;
use crate::solution::Solution;

pub struct Day2;

impl Solution for Day2 {
    type Input = Vec<char>;

    type Answer1 = i64;

    type Answer2 = i64;

    const DAY: u8 = 2;

    fn parse(input: &str) -> Self::Input {
        input.chars().collect()
    }

    fn part1(data: &Self::Input) -> Self::Answer1 {
        let mut curr_pos = 'r';
        let mut count = 0i64;
        let mut cache = HashMap::new();
        for next_waypoint in data {
            // turns out that using the normal distance function is faster
            count += cached_distance(&mut cache, curr_pos, *next_waypoint);
            curr_pos = *next_waypoint;
        }
        count
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        let mut current_pos = 'r';
        let mut instructions: Vec<char> = input.iter().copied().collect();

        let mut step = 0;
        let mut total_count = 0;
        while step < input.len() {
            // find largest distance instruction
            let mut max_dist = 0;
            let mut max_idx = 0;
            let mut next_waypoint = current_pos;
            for (i, instruction) in instructions.iter().enumerate() {
                let dist = distance(current_pos, *instruction);
                if dist > max_dist {
                    max_dist = dist;
                    next_waypoint = *instruction;
                    max_idx = i;
                }
            }
            current_pos = next_waypoint;
            instructions.remove(max_idx);
            total_count += max_dist;
            step += 1;
        }

        total_count
    }
}

#[cfg(test)]
mod tests_part1 {
    use super::*;

    #[test]
    fn sample_obbvb() {
        assert_eq!(Day2::part1(&Day2::parse("obbvb")), 16);
    }
    #[test]
    fn sample_roygbv() {
        assert_eq!(Day2::part1(&Day2::parse("roygbv")), 11);
    }
    #[test]
    fn sample_vbgyor() {
        assert_eq!(Day2::part1(&Day2::parse("vbgyor")), 30);
    }
    #[test]
    fn sample_vvvvvv() {
        assert_eq!(Day2::part1(&Day2::parse("vvvvvv")), 35);
    }
}

#[cfg(test)]
mod tests_part2 {
    use super::*;
    #[test]
    fn sample_rybryb() {
        assert_eq!(Day2::part2(&Day2::parse("rybryb")), 32)
    }
    #[test]
    fn sample_vrvbvg() {
        assert_eq!(Day2::part2(&Day2::parse("vrvbvg")), 33)
    }
    #[test]
    fn sample_groovyyoyo() {
        assert_eq!(Day2::part2(&Day2::parse("groovyyoyo")), 55)
    }
    #[test]
    fn sample_roygbvroygbvroygbv() {
        assert_eq!(Day2::part2(&Day2::parse("roygbvroygbvroygbv")), 103)
    }
}
