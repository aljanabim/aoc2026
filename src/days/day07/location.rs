use std::fmt::{self};
use std::str::FromStr;

#[derive(Debug, PartialEq, Clone, Eq, Hash)]
pub(crate) struct Pos {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, PartialEq, Clone, Eq, Hash)]
pub(crate) enum Location {
    At(Pos),
    Between(String, String),
    Sandwich(String, String),
    From(String, Pos),
}

impl FromStr for Location {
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
            return Ok(Location::At(pos));
        }
        if s.contains("between") {
            let vals: Vec<String> = s
                .replace("between ", "")
                .replace(" and ", ",")
                .split(",")
                .map(|s| s.to_string())
                .collect();

            return Ok(Location::Between(vals[0].to_string(), vals[1].to_string()));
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
            return Ok(Location::From(loc, Pos { x, y }));
        }

        Err("Unable to parse location".to_string())
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Location::At(pos) => write!(f, "at ({}, {})", pos.x, pos.y),
            Location::Between(a, b) => write!(f, "between {} and {}", a, b),
            Location::From(a, pos) => write!(f, "({}, {}) from {}", pos.x, pos.y, a),
            Location::Sandwich(a, b) => write!(f, "Sandwiches {} with {}", a, b),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_at() {
        let location: Result<Location, String> = "at 10606,13707".parse();
        let pos = Pos { x: 10606, y: 13707 };
        assert_eq!(location, Ok(Location::At(pos)));
    }

    #[test]
    fn test_between() {
        let location: Result<Location, String> = "between F and C".parse();
        assert_eq!(
            location,
            Ok(Location::Between("F".to_string(), "C".to_string()))
        );
    }

    #[test]
    fn test_from() {
        let location: Result<Location, String> = "+17,-161 from A".parse();
        let pos = Pos { x: 17, y: -161 };
        assert_eq!(location, Ok(Location::From("A".to_string(), pos)));
    }
}
