use super::*;

pub fn solve(input: &str) -> i64 {
    let data = parse(input);
    let mut curr_pos = 'r';
    let mut count = 0i64;
    let mut cache = HashMap::new();
    for next_waypoint in data {
        // turns out that using the normal distance function is faster
        count += cached_distance(&mut cache, curr_pos, next_waypoint);
        curr_pos = next_waypoint;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_obbvb() {
        assert_eq!(solve("obbvb"), 16);
    }
    #[test]
    fn sample_roygbv() {
        assert_eq!(solve("roygbv"), 11);
    }
    #[test]
    fn sample_vbgyor() {
        assert_eq!(solve("vbgyor"), 30);
    }
    #[test]
    fn sample_vvvvvv() {
        assert_eq!(solve("vvvvvv"), 35);
    }
}
