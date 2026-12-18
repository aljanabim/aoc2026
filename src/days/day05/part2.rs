use std::collections::HashSet;

use super::*;

fn explore(initial: i64, ops: &Vec<Op>, set: &mut HashSet<i64>) {
    for op in ops {
        let new_val = op.apply(initial);
        if new_val < 10000 && set.insert(new_val) {
            explore(new_val, ops, set);
        }
    }
}

pub fn solve(input: &str) -> i64 {
    let operators = parse(input);
    let mut val_set: HashSet<i64> = HashSet::new();
    explore(0, &operators, &mut val_set);

    let mut sum = 0;
    for v in val_set.iter() {
        sum += v;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_solve_min() {
        assert_eq!(solve("[9]"), 11106);
    }

    #[test]
    fn test_solve_sample() {
        assert_eq!(solve(SAMPLE), 35332647);
    }
}
