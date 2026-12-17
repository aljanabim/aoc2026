use std::iter::repeat_n;

use itertools::Itertools;

use crate::days::day04::part2::min_instruction_fast;

// fn is_valid_instruction(barcode: &str, instruction: &str) -> bool {
fn is_valid_instruction(barcode: &[u8], instruction: &[u8]) -> bool {
    // let mut idx = 0;
    // for b in barcode.chars() {
    //     let i_char = instruction.chars().nth(idx).unwrap();
    //     if i_char != b && b != '?' {
    //         return false;
    //     }
    //     idx += 1;
    //     idx %= instruction.len();
    // }
    // true
    barcode
        .iter()
        .zip(instruction.iter().cycle())
        .all(|(&b, &i)| b == b'?' || b == i)
}

fn get_distinct_letters(input: &str) -> Vec<u8> {
    input.bytes().filter(|&s| s != b'?').unique().collect()
}

fn min_instruction(input: &str) -> i64 {
    let max_length = input.len();
    let barcode = input.as_bytes();
    let distinct_letters = get_distinct_letters(input);
    if distinct_letters.len() < 2 {
        return 1;
    }

    // println!("Instruction: {input}");
    for l in 1..=max_length {
        for instruction in repeat_n(distinct_letters.iter().copied(), l).multi_cartesian_product() {
            // for combination in repeat_n(0..distinct_letters.len(), l).multi_cartesian_product() {
            // let instruction = combination.iter().map(|f| distinct_letters[*f]).join("");
            let test = is_valid_instruction(barcode, &instruction);
            if test {
                // println!("Combination ({l}): {instruction} {test}");
                return l as i64;
            }
        }
    }
    println!("Instruction: {input} failed");
    0
}
pub fn solve(input: &str) -> i64 {
    let lines = input.lines().filter(|s| !s.is_empty());
    let mut sum = 0;
    for line in lines {
        sum += min_instruction(line);
    }
    sum
}

pub fn solve_fast(input: &str) -> i64 {
    let lines = input.lines().filter(|s| !s.is_empty());
    let mut sum = 0;
    for line in lines {
        sum += min_instruction_fast(line);
    }
    sum
}

#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn get_distinct() {
        let cases = [
            ("y??", "y"),
            ("b?b?v???", "bv"),
            ("b??y", "by"),
            ("b?b?v???", "bv"),
            ("??v?v?", "v"),
            ("?ovo?", "ov"),
            ("yvb?", "yvb"),
            ("?rg???", "gr"),
            ("v?r?o", "vor"),
            ("??oy", "oy"),
            ("??b?yb?", "by"),
            ("rgbrgbrgbr", "rgb"),
            ("yv??g", "yvg"),
        ];

        for (code, expected) in cases {
            let got = get_distinct_letters(code);
            assert_eq!(
                got.len(),
                expected.len(),
                "`{code}`: expected unique length `{}` got `{}`",
                expected.len(),
                got.len()
            );
            for c in expected.as_bytes() {
                assert!(
                    got.contains(&c),
                    "{c} was not found in unique of code `{code}`"
                );
            }
            // assert_eq!(
            //     got, expected,
            //     "`{code}`: expected unique `{expected}` got `{got}`"
            // );
        }
    }

    #[test]
    fn test_checker() {
        let cases = [
            ("y??", "y", true),
            ("y?b?b", "ybb", true),
            ("b??y", "by", true),
            ("b?b?v???", "bvb", true),
            ("??v?v?", "v", true),
            ("?ovo?", "vo", true),
            ("?ovo?", "ov", false),
            ("yvb?", "yvb", true),
            ("?rg???", "gr", true),
            ("v?r?o", "vor", true),
            ("??oy", "oy", true),
            ("??b?yb?", "byb", true),
            ("rgbrgbrgbr", "rgb", true),
            ("?rv", "rv", false),
            ("?rv", "vr", true),
            ("o??v???y", "ovyvo", true),
            ("??bg?v??", "bvbg", true),
            ("?oo?g??", "goog", true),
            ("??gb??y", "yygby", true),
            ("gb???y?", "gby", true),
            ("??b????g", "bg", true),
            ("yv??g", "yvvvg", true),
        ];

        for (barcode, instruction, expected) in cases {
            assert_eq!(
                is_valid_instruction(barcode.as_bytes(), instruction.as_bytes()),
                expected
            )
        }
    }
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
            let answer = min_instruction(input);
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
