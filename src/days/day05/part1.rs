use std::collections::HashSet;

use super::*;
use itertools::{self, Itertools, repeat_n};
pub fn solve(input: &str) -> i64 {
    let operators = parse(input);
    let mut val_set: HashSet<i64> = HashSet::new();

    // consider n-step operations
    for n_steps in 1..=3 {
        // two-step operations
        let step_variations = repeat_n(&operators, n_steps).multi_cartesian_product();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::day05::{Op, parse};

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_operator_parsing() {
        let expected_ops: Vec<Op> = vec![
            Op::Append(9),
            Op::Multiply(9),
            Op::Divide(2),
            Op::Replace {
                from: "1".to_string(),
                to: "9".to_string(),
            },
            Op::ToOctal,
            Op::Backspace,
        ];

        let actual_ops: Vec<Op> = parse(SAMPLE);
        for (exp, act) in expected_ops.iter().zip(actual_ops) {
            assert_eq!(exp, &act, "Expected Op {exp} Got {act}");
        }
    }

    #[test]
    fn test_operator_apply() {
        let cases = [
            (0, Op::Append(3), 3),
            (123, Op::Multiply(11), 1353),
            (118, Op::Divide(7), 16),
            (16, Op::Divide(7), 2),
            (
                101,
                Op::Replace {
                    from: "1".to_string(),
                    to: "8".to_string(),
                },
                808,
            ),
            (123, Op::ToOctal, 173),
            (173, Op::ToOctal, 255),
            (26, Op::Backspace, 2),
            (2, Op::Backspace, 0),
        ];
        for (init, op, expected) in cases {
            let got = op.apply(init);
            assert_eq!(
                got, expected,
                "Initial {init} Oper {op} expected {expected} got {got}"
            );
        }
    }

    #[test]
    fn test_solve_sample() {
        assert_eq!(solve(SAMPLE), 4268);
    }
}
