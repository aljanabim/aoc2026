use std::collections::{HashMap, HashSet, VecDeque};

pub(super) fn solve_part1(connections: &HashMap<i32, HashSet<i32>>) -> i32 {
    // let mut connections1 = data.clone();
    // let mut connections2 = data.clone();

    // while connections1.len() > 2 {
    //     let mut memory: Vec<i32> = Vec::new();
    //     for (source, target) in connections2 {
    //         if target.iter().len() < 4 {
    //             connections1.remove(&source);
    //             memory.insert(0, source);
    //         }
    //     }

    //     for (_, target) in &mut connections1 {
    //         for bad in &memory {
    //             target.remove(&bad);
    //         }
    //     }

    //     connections2 = connections1.clone();
    // }
    // let keys: Vec<&i32> = connections1.keys().collect();
    // let v = keys.get(0).unwrap();

    // return **v;

    // Visit
    let n_lights = connections.len();
    let mut queue = VecDeque::with_capacity(n_lights);
    let mut blocked: HashSet<i32> = HashSet::with_capacity(n_lights);
    let steps = (connections.iter().count().isqrt() - 1) / 2;
    'out: for (source, targets) in connections.iter() {
        if targets.iter().count() < 4 {
            continue;
        }
        let mut walk = 0;
        blocked.clear();
        queue.clear();

        blocked.insert(*source);

        for target in targets {
            blocked.insert(*target);
            queue.push_back(target);
        }
        let mut dirs = 0;

        while let Some(light) = queue.pop_front() {
            blocked.insert(*light);
            walk += 1;

            for adjacent in connections[light].iter() {
                if blocked.contains(adjacent) {
                    continue;
                }
                let mut bad_adjacent = false;
                for adjacent_neighbor in connections[adjacent].iter().filter(|n| *n != light) {
                    if blocked.contains(adjacent_neighbor) {
                        bad_adjacent = true;
                    }
                }
                if bad_adjacent {
                    blocked.insert(*adjacent);
                } else {
                    queue.push_front(adjacent);
                }
            }
            if walk > steps {
                continue 'out;
            }

            if connections[light].len() == 3 && walk < steps {
                continue 'out;
            }

            if connections[light].len() == 3 && walk == steps && dirs < 4 {
                dirs += 1;
                walk = 0;
            }

            if dirs == 4 {
                return *source;
            }
        }
    }
    0
}
