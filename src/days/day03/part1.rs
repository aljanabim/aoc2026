use std::range::Range;

use super::*;
pub fn solve(input: &str) -> i64 {
    let size = input.lines().count();
    let data = parse(input);
    let mut square_count = 0;
    for tree in &data {
        let row = tree.0;
        let col = tree.1;
        // check points to the right
        for new_col in Range::from(col + 1..size) {
            if data.contains(&(row, new_col)) {
                let width = new_col - col;
                // find other corners
                if data.contains(&(row + width, col)) && data.contains(&(row + width, new_col)) {
                    square_count += 1;
                }
            }
        }
    }
    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_1() {
        const SAMPLE1: &str = "\
#...#
.....
.....
.....
#...#";

        const SAMPLE2: &str = "\
.#..#
.....
.....
.#..#
.....";
        const SAMPLE3: &str = "\
.....
.....
.##..
.##..
.....";
        const SAMPLE4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(solve(SAMPLE1), 1);
        assert_eq!(solve(SAMPLE2), 1);
        assert_eq!(solve(SAMPLE3), 1);
        assert_eq!(solve(SAMPLE4), 1);
    }

    #[test]
    fn sample_2() {
        const SAMPLE1: &str = "\
#..#
.##.
.##.
#..#
";

        const SAMPLE2: &str = "\
#...#
.....
..#.#
.....
#.#.#
";
        const SAMPLE3: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        const SAMPLE4: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

        assert_eq!(solve(SAMPLE1), 2);
        assert_eq!(solve(SAMPLE2), 2);
        assert_eq!(solve(SAMPLE3), 2);
        assert_eq!(solve(SAMPLE4), 2);
    }

    #[test]
    fn sample_5() {
        const SAMPLE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

        assert_eq!(solve(SAMPLE), 5);
    }

    #[test]
    fn sample_30() {
        const SAMPLE: &str = "\
#####
#####
#####
#####
#####
";

        assert_eq!(solve(SAMPLE), 30);
    }
}
