use std::collections::HashMap;

use crate::solution::Solution;

pub(crate) struct Day1;
impl Solution for Day1 {
    type Input = Vec<i64>;

    type Answer1 = i64;

    type Answer2 = i64;

    const DAY: u8 = 1;

    fn parse(input: &str) -> Self::Input {
        input
            .lines()
            .filter(|x| !x.is_empty())
            .map(|x| x.trim().parse().unwrap())
            .collect()
    }

    fn part1(data: &Self::Input) -> Self::Answer1 {
        let mut mapper = HashMap::new();
        for num in data {
            mapper.entry(*num).and_modify(|x| *x += 1).or_insert(1i64);
        }

        let mut pair1: (i64, i64) = (0, 0);
        let mut pair2: (i64, i64) = (0, 0);
        let mut pair3: (i64, i64) = (0, 0);

        for (item, count) in mapper.iter() {
            if *count > pair1.1 {
                pair3 = pair2;
                pair2 = pair1;
                pair1 = (*item, *count);
                continue;
            }
            if *count > pair2.1 {
                pair3 = pair2;
                pair2 = (*item, *count);
                continue;
            }
            if *count > pair3.1 {
                pair3 = (*item, *count);
                continue;
            }
        }

        pair1.0 * pair2.0 * pair3.0
    }

    fn part2(data: &Self::Input) -> Self::Answer2 {
        let mut mapper = HashMap::new();
        for num in data {
            mapper.entry(*num).and_modify(|x| *x += 1).or_insert(1i64);
        }

        let mut pair1: (i64, i64) = (i64::MAX, i64::MAX);
        let mut pair2: (i64, i64) = (i64::MAX, i64::MAX);
        let mut pair3: (i64, i64) = (i64::MAX, i64::MAX);

        for (item, count) in mapper.iter() {
            if *count < pair1.1 {
                pair3 = pair2;
                pair2 = pair1;
                pair1 = (*item, *count);
                continue;
            }
            if *count < pair2.1 {
                pair3 = pair2;
                pair2 = (*item, *count);
                continue;
            }
            if *count < pair3.1 {
                pair3 = (*item, *count);
                continue;
            }
        }

        pair1.0 * pair2.0 * pair3.0
    }
}
