use std::collections::HashMap;

use super::*;

pub fn solve(input: &str) -> i64 {
    let data = parse(input);
    let mut mapper = HashMap::new();
    for num in data {
        mapper.entry(num).and_modify(|x| *x += 1).or_insert(1i64);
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

    let solution = pair1.0 * pair2.0 * pair3.0;
    solution
}

#[cfg(test)]
mod tests {
    use crate::days::day01::SAMPLE;
    use crate::days::day01::part1::solve;

    #[test]
    fn sample() {
        assert_eq!(solve(SAMPLE), 186276);
    }
}
