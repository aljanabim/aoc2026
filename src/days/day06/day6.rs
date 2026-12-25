use super::part1::*;

use std::{
    collections::{HashMap, HashSet, VecDeque},
    f32::consts::PI,
};

use crate::solution::Solution;

pub(crate) struct Day6;
impl Solution for Day6 {
    type Input = HashMap<i32, HashSet<i32>>;
    type Answer1 = i32;
    type Answer2 = String;
    const DAY: u8 = 6;

    fn parse(input: &str) -> Self::Input {
        let mut output: HashMap<i32, HashSet<i32>> = HashMap::new();
        for line in input.lines().filter(|l| !l.is_empty()).into_iter() {
            let parts: Vec<&str> = line.split('-').collect();
            let source: i32 = parts.get(0).unwrap().parse().unwrap();
            let targets: Vec<i32> = parts
                .get(1)
                .unwrap()
                .split(',')
                .map(|n| n.parse().unwrap())
                .collect();

            for target in targets {
                output.entry(source).or_default().insert(target);
                output.entry(target).or_default().insert(source);
            }
        }
        output
    }

    fn part1(connections: &Self::Input) -> Self::Answer1 {
        solve_part1(connections)
    }

    fn part2(connections: &Self::Input) -> Self::Answer2 {
        type Pos = (i32, i32);
        let anchor1 = if cfg!(test) { (11, 20) } else { (47, 30) };
        let anchor2 = if cfg!(test) { (10, 22) } else { (29, 59) };
        let anchor3 = if cfg!(test) { (12, 20) } else { (56, 35) };
        let desired = if cfg!(test) { 7 } else { 2026 };
        let flip_check: fn(Pos, Pos) -> bool = |l1, l2| {
            if cfg!(test) { l1.0 < l2.0 } else { l1.0 < l2.0 }
        };

        let max_size = connections.len();
        let mut pos_map: HashMap<i32, Option<Pos>> = HashMap::with_capacity(max_size);
        let mut queue: VecDeque<i32> = VecDeque::with_capacity(max_size);
        let mut visited: HashSet<i32> = HashSet::with_capacity(max_size);

        // Find corner
        for (source, targets) in connections.iter() {
            if targets.len() == 2 {
                pos_map.insert(*source, Some((0, 0)));
                visited.insert(*source);

                for (i, t) in targets.iter().enumerate() {
                    if i == 0 {
                        pos_map.insert(*t, Some((1, 0)));
                        queue.push_front(*t);
                    } else {
                        pos_map.insert(*t, Some((0, 1)));
                        queue.push_back(*t);
                    }
                    visited.insert(*t);
                }
                break;
            }
        }

        // Fill positions for two bottom rows
        while let Some(light) = queue.pop_front() {
            let light_pos = pos_map[&light].unwrap();
            // println!("Light {light}");
            let neighbors = &connections[&light];
            for n in neighbors {
                if visited.contains(n) {
                    continue;
                }
                let adjacent = &connections[n];
                if adjacent
                    .iter()
                    .filter(|a| *a != n && *a != &light)
                    .all(|a| !visited.contains(a))
                {
                    // println!(">> R: {n} ({}, {})", light_pos.0 + 1, light_pos.1);
                    pos_map.insert(*n, Some((light_pos.0 + 1, light_pos.1)));
                    queue.push_front(*n);
                }

                if adjacent.iter().any(|a| *a != light && visited.contains(a)) {
                    // println!(">> U: {n} ({}, {})", light_pos.0, light_pos.1 + 1);
                    pos_map.insert(*n, Some((light_pos.0, light_pos.1 + 1)));
                    queue.push_back(*n);
                }
                visited.insert(*n);
            }

            if neighbors.len() == 2 {
                break;
            }
            // println!()
        }
        // println!("Left in Q: {}", queue.iter().join(" "));

        // Fill up remaining rows from third bottom to top
        while let Some(light) = queue.pop_front() {
            let light_pos = pos_map[&light].unwrap();
            // println!("Light {light}");
            let neighbors = &connections[&light];
            for n in neighbors {
                if !visited.contains(n) {
                    // println!("Up: {}: ({}, {})", n, light_pos.0, light_pos.1 + 1);
                    pos_map.insert(*n, Some((light_pos.0, light_pos.1 + 1)));
                    visited.insert(*n);
                    queue.push_back(*n);
                }
            }
        }

        // Rotate to discover flipping
        let l1 = pos_map[&1].unwrap();
        let l2 = pos_map[&2].unwrap();
        let l3 = pos_map[&3].unwrap();
        let mut should_flip = false;
        for i in 0..4 {
            let l2_rotated = rotate(
                (l2.0 as f32, l2.1 as f32),
                (l1.0 as f32, l1.1 as f32),
                i as f32 * PI / 2.0,
            );
            let l3_rotated = rotate(
                (l3.0 as f32, l3.1 as f32),
                (l1.0 as f32, l1.1 as f32),
                i as f32 * PI / 2.0,
            );

            // println!(
            //     "Rotating for flipping: {i} l1 ({}, {}) l2_rot ({}, {})",
            //     l1.0, l1.1, l2_rotated.0, l2_rotated.1,
            // );
            if l2_rotated.1 > l1.1 && l3_rotated.1 >= l1.1 {
                should_flip = flip_check(l1, l2_rotated);
                break;
            }
        }

        if should_flip {
            for (_, pos) in &mut pos_map {
                if let Some(p) = pos {
                    *p = (-p.0, p.1);
                }
            }
        }

        // Shift
        let l1 = pos_map[&1].unwrap();
        let delta_x = anchor1.0 - l1.0;
        let delta_y = anchor1.1 - l1.1;
        for (_, pos) in &mut pos_map {
            if let Some(p) = pos {
                *p = (p.0 + delta_x, p.1 + delta_y);
            }
        }

        // Rotate
        let l1 = pos_map[&1].unwrap();
        let l2 = pos_map[&2].unwrap();
        let mut rot = 0;
        // Compute required rotation
        for i in 0..4 {
            let l2_rotated = rotate(
                (l2.0 as f32, l2.1 as f32),
                (l1.0 as f32, l1.1 as f32),
                i as f32 * PI / 2.0,
            );

            if l2_rotated.0 == anchor2.0 && l2_rotated.1 == anchor2.1 {
                rot = i;
                break;
            }
        }
        // Apply rotation
        for (_, pos) in &mut pos_map {
            if let Some(p) = pos {
                let p_rotated = rotate(
                    (p.0 as f32, p.1 as f32),
                    (l1.0 as f32, l1.1 as f32),
                    rot as f32 * PI / 2.0,
                );
                *p = (p_rotated.0 as i32, p_rotated.1 as i32);
            }
        }

        let l3 = pos_map[&3].unwrap();
        assert_eq!(l3.0, anchor3.0);
        assert_eq!(l3.1, anchor3.1);

        let desired_pos = pos_map[&desired].unwrap();
        format!("{},{}", desired_pos.0, desired_pos.1)
    }
}

fn rotate(point: (f32, f32), anchor: (f32, f32), rad: f32) -> (i32, i32) {
    let c = rad.cos();
    let s = rad.sin();

    let unshift = (point.0 - anchor.0, point.1 - anchor.1);
    let new_x = unshift.0 * c - unshift.1 * s + anchor.0;
    let new_y = unshift.0 * s + unshift.1 * c + anchor.1;

    (new_x.round() as i32, new_y.round() as i32)
}
