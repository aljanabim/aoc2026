use std::collections::HashMap;

const WAYPOINTS: &str = "roygbvroygbv";

pub mod part1;
pub mod part2;

pub fn parse(input: &str) -> Vec<char> {
    input.chars().collect()
}

pub fn cached_distance(cache: &mut HashMap<(char, char), i64>, start: char, end: char) -> i64 {
    *cache
        .entry((start, end))
        .or_insert_with(|| distance(start, end))
}

pub fn distance(start: char, end: char) -> i64 {
    let mut total = 0;
    let mut do_count = false;
    for w in WAYPOINTS.chars() {
        if w == start && !do_count {
            do_count = true;
            continue;
        }
        if do_count {
            total += 1;
        }
        if w == end && do_count {
            break;
        }
    }
    total
}
