use std::fmt::{self};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub(crate) struct Pos {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Instruction {
    At(Pos),
    Between(String, String),
    From(String, Pos),
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("at") {
            let nums: Vec<i64> = s
                .replace("at ", "")
                .split(',')
                .map(|n| n.trim().parse().unwrap())
                .collect();
            let pos = Pos {
                x: nums[0],
                y: nums[1],
            };
            return Ok(Instruction::At(pos));
        }
        if s.contains("between") {
            let vals: Vec<String> = s
                .replace("between ", "")
                .replace(" and ", ",")
                .split(",")
                .map(|s| s.to_string())
                .collect();

            return Ok(Instruction::Between(
                vals[0].to_string(),
                vals[1].to_string(),
            ));
        }
        if s.contains("from") {
            let vals: Vec<String> = s
                .replace(" from ", ",")
                .split(",")
                .map(|s| s.to_string())
                .collect();
            let x: i64 = vals[0].parse().unwrap();
            let y: i64 = vals[1].parse().unwrap();
            let loc: String = vals[2].to_string();
            return Ok(Instruction::From(loc, Pos { x, y }));
        }

        Err("Unable to parse instruction".to_string())
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::At(pos) => write!(f, "at ({}, {})", pos.x, pos.y),
            Instruction::Between(a, b) => write!(f, "between {} and {}", a, b),
            Instruction::From(a, pos) => write!(f, "({}, {}) from {}", pos.x, pos.y, a),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_at() {
        let instruction: Result<Instruction, String> = "at 10606,13707".parse();
        let pos = Pos { x: 10606, y: 13707 };
        assert_eq!(instruction, Ok(Instruction::At(pos)));
    }

    #[test]
    fn test_between() {
        let instruction: Result<Instruction, String> = "between F and C".parse();
        assert_eq!(
            instruction,
            Ok(Instruction::Between("F".to_string(), "C".to_string()))
        );
    }

    #[test]
    fn test_from() {
        let instruction: Result<Instruction, String> = "+17,-161 from A".parse();
        let pos = Pos { x: 17, y: -161 };
        assert_eq!(instruction, Ok(Instruction::From("A".to_string(), pos)));
    }
}
