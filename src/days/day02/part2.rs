use super::*;

pub fn solve(input: &str) -> i64 {
    let mut instructions = parse(input);
    let mut current_pos = 'r';

    let mut step = 0;
    let mut total_count = 0;
    while step < input.len() {
        // find largest distance instruction
        let mut max_dist = 0;
        let mut max_idx = 0;
        let mut next_waypoint = current_pos;
        for (i, instruction) in instructions.iter().enumerate() {
            let dist = distance(current_pos, *instruction);
            if dist > max_dist {
                max_dist = dist;
                next_waypoint = *instruction;
                max_idx = i;
            }
        }
        current_pos = next_waypoint;
        instructions.remove(max_idx);
        total_count += max_dist;
        step += 1;
    }

    total_count
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_rybryb() {
        assert_eq!(solve("rybryb"), 32)
    }
    #[test]
    fn sample_vrvbvg() {
        assert_eq!(solve("vrvbvg"), 33)
    }
    #[test]
    fn sample_groovyyoyo() {
        assert_eq!(solve("groovyyoyo"), 55)
    }
    #[test]
    fn sample_roygbvroygbvroygbv() {
        assert_eq!(solve("roygbvroygbvroygbv"), 103)
    }
}
