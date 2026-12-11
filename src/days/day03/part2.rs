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
        // println!("At {}:{}", row, col);
        for new_col in Range::from(col + 1..size) {
            for new_row in Range::from(row..size) {
                /* top right */
                if data.contains(&(new_row, new_col)) {
                    let width = new_col - col;
                    let height = new_row - row;
                    if col >= height
                        && data.contains(&(row + width, col - height))
                        && new_col >= height
                        && data.contains(&(new_row + width, new_col - height))
                    {
                        // println!("Found {}:{}", new_row + width, new_col - height);
                        // println!(
                        //     "Found {}:{}, {}:{}",
                        //     new_row,
                        //     new_col,
                        //     row + width,
                        //     col - height
                        // );
                        square_count += 1;
                    }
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
.#...
....#
.....
#....
...#.";
        const SAMPLE3: &str = "\
..#..
.....
#...#
.....
..#..";
        const SAMPLE4: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(solve(SAMPLE1), 1);
        assert_eq!(solve(SAMPLE2), 1);
        assert_eq!(solve(SAMPLE3), 1);
        assert_eq!(solve(SAMPLE4), 1);
    }

    #[test]
    fn sample_6() {
        const SAMPLE1: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        const SAMPLE2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(solve(SAMPLE1), 6);
        assert_eq!(solve(SAMPLE2), 6);
    }

    #[test]
    fn sample_5() {
        const SAMPLE: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(solve(SAMPLE), 5);
    }

    #[test]
    fn sample_large() {
        const SAMPLE: &str = "\
#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(solve(SAMPLE), 196);
    }
}
