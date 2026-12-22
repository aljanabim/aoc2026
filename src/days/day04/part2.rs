use super::min_instructions_fast::min_instruction_fast;
use itertools::Itertools;

pub fn solve(input: &str) -> i64 {
    let line = input.lines().filter(|s| !s.is_empty()).join("");
    min_instruction_fast(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_min_instruction() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("y??", 1),
            ("y?b?b", 3),
            ("b??y", 2),
            ("b?b?v???", 3),
            ("??v?v?", 1),
            ("?ovo?", 2),
            ("yvb?", 3),
            ("?rg???", 2),
            ("v?r?o", 3),
            ("??oy", 2),
            ("??b?yb?", 3),
            ("??bg?v??", 4),
            ("?oo?g??", 4),
            ("??gb??y", 5),
            ("gb???y?", 3),
            ("??b????g", 2),
            ("yv??g", 5),
        ];

        for (input, expected) in cases {
            let answer = min_instruction_fast(input);
            assert_eq!(
                answer, expected,
                "`{input}`: expected {expected} got {answer}"
            )
        }
    }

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
