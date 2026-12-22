use crate::days::day05::explore::explore;
use itertools::{Itertools, repeat_n};
use std::collections::HashSet;

use crate::{days::day05::op::Op, solution::Solution};

pub(crate) struct Day5;

impl Solution for Day5 {
    type Input = Vec<Op>;
    type Answer1 = i64;
    type Answer2 = i64;
    const DAY: u8 = 5;

    fn parse(input: &str) -> Self::Input {
        input
            .split_whitespace()
            .map(|o| o.parse().expect(&format!("failed to parse op {o}")))
            .collect()
    }

    fn part1(operators: &Self::Input) -> Self::Answer1 {
        let mut val_set: HashSet<i64> = HashSet::new();

        // consider n-step operations
        for n_steps in 1..=3 {
            // two-step operations
            let step_variations = repeat_n(operators, n_steps).multi_cartesian_product();
            for steps in step_variations {
                let mut val = 0;
                for step in steps {
                    val = step.apply(val);
                }
                val_set.insert(val);
            }
        }

        let mut sum = 0;
        for v in val_set.iter() {
            sum += v;
        }
        sum
    }

    fn part2(operators: &Self::Input) -> Self::Answer2 {
        let mut val_set: HashSet<i64> = HashSet::new();
        explore(0, operators, &mut val_set);

        let mut sum = 0;
        for v in val_set.iter() {
            sum += v;
        }
        sum
    }
}
