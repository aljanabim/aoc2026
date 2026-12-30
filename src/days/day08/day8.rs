use std::collections::VecDeque;

use crate::solution::Solution;

pub(crate) struct Day8 {}

#[derive(Default, PartialEq, Eq, Debug)]
pub(crate) struct Params {
    pub(crate) seed: String,
    pub(crate) start: usize,
    pub(crate) length: usize,
}
const PART_2_OFFSET: usize = 100_000_000_000_000;

impl Solution for Day8 {
    type Input = Params;
    type Answer1 = String;
    type Answer2 = String;
    const DAY: u8 = 8;

    fn parse(input: &str) -> Self::Input {
        let mut params = Params::default();
        for line in input.lines().filter(|l| !l.is_empty()) {
            if line.contains("Seed") {
                params.seed = line.replace("Seed: ", "")
            }
            if line.contains("start") {
                params.start = line
                    .replace("Password start: ", "")
                    .parse()
                    .expect("failed to parse password start")
            }
            if line.contains("length") {
                params.length = line
                    .replace("Password length: ", "")
                    .parse()
                    .expect("failed to parse password length")
            }
        }

        params
    }

    fn part1(params: &Self::Input) -> Self::Answer1 {
        let mut location = 1;
        let mut password = String::with_capacity(params.length);
        let mut temp = params.seed.to_string();

        let mut queue = VecDeque::from_iter(params.seed.chars());
        queue.reserve(params.length + params.start);

        while let Some(val) = queue.pop_front()
            && location < params.start + params.length
        {
            if queue.len() + location < params.start + params.length {
                for i in (0..location - 1).rev() {
                    let v = queue[i];
                    queue.push_back(v);
                    temp.push(v);
                }
                queue.push_back(val);
                temp.push(val);
            }
            if location >= params.start {
                password.push(val);
            }

            location += 1;
        }

        password
    }

    // 01: 12345 1
    // 02: 12345 1 32
    // 03: 12345 1 32 543
    // 04: 12345 1 32 543 3154
    // 05: 12345 1 32 543 3154 52315
    // 06: 12345 1 32 543 3154 52315 345231
    // 07: 12345 1 32 543 3154 52315 345231 1334523
    // 08: 12345 1 32 543 3154 52315 345231 1334523 45133452
    // 09: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345
    // 10: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334
    // 11: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334 35132545133
    // 12: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334 35132545133 543513254513
    // 13: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334 35132545133 543513254513 3254351325451
    // 14: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334 35132545133 543513254513 3254351325451 11325435132545
    // 15: 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334 35132545133 543513254513 3254351325451 11325435132545 331132543513254
    //                                   -- -X-                                                                                     --- X--------------
    //                                  25                                                                                        128
    //           ^ ^  ^   ^    ^     ^      ^       ^        ^         ^          ^           ^            ^             ^              ^
    //           1 2  3   4    5     6      7       8        9         10         11          12           13            14             15

    fn part2(params: &Self::Input) -> Self::Answer2 {
        map_positions(&params.seed, params.start + PART_2_OFFSET, params.length)
    }
}

pub fn map_positions(seed: &str, start: usize, length: usize) -> String {
    let mut result = String::with_capacity(length);
    let seed_b = seed.as_bytes();
    for p in start..start + length {
        let mut q = p;

        while q > seed.len() {
            let (block, delta) = loc_to_block(&seed, q);
            q = block * 2 - 1 - delta;
        }
        result.push(seed_b[q - 1] as char);
    }
    result
}

// Computes block number and shift number of steps into the black
// when starts within the block some steps away from start
fn loc_to_block(seed: &str, location: usize) -> (usize, usize) {
    let l0 = 2.0 * (location - seed.len()) as f64;
    let n = (-0.5 + (l0 + 0.25).sqrt()).ceil();
    let bl = n * (n - 1.0) / 2.0 + 1.0 + seed.len() as f64;
    (n as usize, location - bl as usize)
}

// fn loc_to_block_slow(seed: &str, location: usize) -> (usize, usize) {
//     let mut loc = seed.len();
//     let mut bl = seed.len() + 1;
//     let mut block = 0;
//     while loc < location {
//         bl += block;
//         block += 1;
//         loc += block;
//     }
//     let l0 = 2.0 * (location - seed.len()) as f32;
//     let n = (-0.5 + (l0 + 0.25).sqrt()).ceil();
//     let bl2 = n * (n - 1.0) / 2.0 + 1.0 + seed.len() as f32;
//     (block, location - bl)
// }

// Older attempts based on recursion and caching
//     fn part2(params: &Self::Input) -> Self::Answer2 {
//         let params = Params {
//             seed: params.seed.to_string(),
//             length: params.length,
//             start: params.start, //+ 100000000000000,
//         };

//         let mut cache: HashMap<usize, String> = HashMap::from([
//             (1, "1".to_string()),      // rev => l 6
//             (2, "32".to_string()),     // rev => l 7
//             (3, "543".to_string()),    // rev => l 9
//             (4, "3154".to_string()),   // rev => l 12
//             (5, "52315".to_string()),  // rev => l 16
//             (6, "345231".to_string()), // rev => l 16
//         ]);

//         let start = params.start;
//         let length = params.length;
//         let (block, delta) = loc_to_block(&params.seed, start);
//         let num_blocks = required_num_blocks(&params.seed, length, block, delta);
//         println!(
//             "loc {} start at block {} delta {}, required block for size {} is {}",
//             start, block, delta, length, num_blocks
//         );
//         let mut result = String::with_capacity(length);
//         for i in (1..num_blocks).rev() {
//             if !cache.contains_key(&(i)) {
//                 println!("OOps missing cache for block {}", i);
//                 continue;
//             }
//             let part = if i == 1 {
//                 get_rev(&cache, block)
//                     .chars()
//                     // .take(length - result.len())
//                     .collect::<String>()
//             } else if i == num_blocks - 1 {
//                 get_rev(&cache, block)
//                     .chars()
//                     // .skip(delta)
//                     .collect::<String>()
//             } else {
//                 get_rev(&cache, i)
//             };
//             println!("Block {} part {}", i, part);
//             result.push_str(&part);
//         }

//         result
//     }
// }

// fn required_num_blocks(seed: &str, length: usize, start_block: usize, delta: usize) -> usize {
//     let mut block = start_block;
//     let mut n_required = 1;
//     let mut covered_length = start_block - delta;
//     while covered_length < length {
//         n_required += 1;
//         block += 1;
//         covered_length += block;
//     }
//     n_required
// }

// fn get_rev(cache: &HashMap<usize, String>, key: usize) -> String {
//     cache[&key].chars().rev().collect::<String>()
// }
