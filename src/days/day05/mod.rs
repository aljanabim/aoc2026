use std::{fmt, str::FromStr};

pub mod part1;
pub mod part2;

fn parse(input: &str) -> Vec<Op> {
    input
        .split_whitespace()
        .map(|o| o.parse().expect(&format!("failed to parse op {o}")))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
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
