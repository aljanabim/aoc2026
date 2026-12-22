use std::{fmt, str::FromStr};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Op {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace { from: String, to: String },
    ToOctal,
    Backspace,
}

impl Op {
    pub fn apply(&self, initial: i64) -> i64 {
        match self {
            Op::Append(n) => format!("{initial}{n}").parse().expect("failed to append"),
            Op::Multiply(n) => initial * n,
            Op::Divide(n) => initial / n,
            Op::Replace { from, to } => initial
                .to_string()
                .replace(from, to)
                .parse()
                .expect("failed to replace"),
            Op::ToOctal => format!("{:o}", initial)
                .parse()
                .expect("failed to parse octal"),
            Op::Backspace => initial / 10,
        }
    }
}

impl FromStr for Op {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let button = &s[1..s.len() - 1];
        if button == "bksp" {
            Ok(Op::Backspace)
        } else if button == "oct" {
            Ok(Op::ToOctal)
        } else if button.contains('*') {
            match button[1..].parse() {
                Ok(v) => Ok(Op::Multiply(v)),
                Err(_e) => Err(format!("Failed to parse append for command {s}")),
            }
        } else if button.contains('/') {
            match button[1..].parse() {
                Ok(v) => Ok(Op::Divide(v)),
                Err(_e) => Err(format!("Failed to parse append for command {s}")),
            }
        } else if button.contains("->") {
            let parts: Vec<&str> = button.split("->").collect();
            Ok(Op::Replace {
                from: parts[0].to_string(),
                to: parts[1].to_string(),
            })
        } else {
            match button.parse() {
                Ok(v) => Ok(Op::Append(v)),
                Err(_e) => Err(format!("Failed to parse append for command {s}")),
            }
        }
    }
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Op::Append(n) => write!(f, "append {n}"),
            Op::Multiply(n) => write!(f, "multiply {n}"),
            Op::Divide(n) => write!(f, "divide {n}"),
            Op::Replace { from, to } => write!(f, "replace {from} {to}"),
            Op::ToOctal => write!(f, "to_octal"),
            Op::Backspace => write!(f, "bksp"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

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
}
