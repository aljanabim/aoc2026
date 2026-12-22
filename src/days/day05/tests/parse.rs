use super::*;
use crate::{
    days::day05::{day5::Day5, op::Op},
    solution::Solution,
};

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

    let actual_ops: Vec<Op> = Day5::parse(SAMPLE);
    for (exp, act) in expected_ops.iter().zip(actual_ops) {
        assert_eq!(exp, &act, "Expected Op {exp} Got {act}");
    }
}
