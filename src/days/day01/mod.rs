pub mod part1;
pub mod part2;

pub fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .filter(|x| !x.is_empty())
        .map(|x| x.trim().parse().unwrap())
        .collect()
}

#[cfg(test)]
const SAMPLE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
