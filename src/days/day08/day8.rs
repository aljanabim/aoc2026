use std::collections::VecDeque;

use crate::solution::Solution;

pub(crate) struct Day8 {}

#[derive(Default, PartialEq, Eq, Debug)]
pub(crate) struct Params {
    pub(crate) seed: String,
    pub(crate) start: usize,
    pub(crate) length: usize,
}

impl Solution for Day8 {
    type Input = Params;
    type Answer1 = String;
    type Answer2 = String;
    const DAY: u8 = 8;

    fn parse(input: &str) -> Self::Input {
        let mut params = Params::default();
        for line in input.lines().filter(|l| !l.is_empty()) {
            if line.contains("Seed") {
                params.seed = line.replace("Seed: ", "")
            }
            if line.contains("start") {
                params.start = line
                    .replace("Password start: ", "")
                    .parse()
                    .expect("failed to parse password start")
            }
            if line.contains("length") {
                params.length = line
                    .replace("Password length: ", "")
                    .parse()
                    .expect("failed to parse password length")
            }
        }

        params
    }

    fn part1(params: &Self::Input) -> Self::Answer1 {
        let mut location = 1;
        let mut password = String::with_capacity(params.length);

        let mut queue = VecDeque::from_iter(params.seed.chars());
        queue.reserve(params.length + params.start);

        while let Some(val) = queue.pop_front()
            && location < params.start + params.length
        {
            if location >= params.start {
                password.push(val);
            }

            if queue.len() + location < params.start + params.length {
                for i in (0..location - 1).rev() {
                    let v = queue[i];
                    queue.push_back(v);
                }
                queue.push_back(val);
            }

            location += 1;
        }

        password
    }

    fn part2(params: &Self::Input) -> Self::Answer2 {
        let params = Params {
            seed: params.seed.to_string(),
            length: params.length,
            start: params.start + 100000000000000,
        };
        Day8::part1(&params)
    }
}
