use super::min_instructions_fast::min_instruction_fast;

pub fn solve(input: &str) -> i64 {
    let lines = input.lines().filter(|s| !s.is_empty());
    let mut sum = 0;
    for line in lines {
        // sum += min_instruction(line);
        sum += min_instruction_fast(line);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        const SAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(solve(SAMPLE), 16);
    }
}
