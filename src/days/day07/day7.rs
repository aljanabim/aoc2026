use super::location::*;
use std::collections::{HashMap, HashSet};

use crate::{days::day07::location::Location, solution::Solution};

pub(crate) struct Day7;

impl Solution for Day7 {
    type Input = HashMap<String, Vec<Location>>;
    type Answer1 = String;
    type Answer2 = String;
    const DAY: u8 = 7;

    fn parse(input: &str) -> Self::Input {
        let mut output: Self::Input = HashMap::new();
        for line in input.lines().filter(|s| !s.is_empty()) {
            let instruction: Vec<String> = line
                .replace(" is ", "_")
                .split("_")
                .map(|s| s.to_string())
                .collect();

            if let Ok(location) = instruction[1].parse() {
                output
                    .entry(instruction[0].to_string())
                    .or_default()
                    .push(location);
            }
        }
        output
    }

    fn part1(_instructions: &Self::Input) -> Self::Answer1 {
        // let loc_shovel = &instructions["SHOVEL"];
        // let mut seen: HashSet<String> = HashSet::with_capacity(instructions.len());
        // let pos = explore(0, instructions, "SHOVEL".to_string(), loc_shovel, &mut seen)
        //     .expect("Failed to find solution part 1");
        // format!("{},{}", pos.x, pos.y)
        "".to_string()
    }

    fn part2(instructions: &Self::Input) -> Self::Answer2 {
        let new_inst = extend_instructions(instructions);
        let mut seen: HashSet<String> = HashSet::with_capacity(new_inst.len());
        let loc_shovel = &new_inst["X"];
        let pos = explore(0, &new_inst, "X".to_string(), loc_shovel, &mut seen)
            .expect("Failed to find solution part 2");
        format!("{},{}", pos.x, pos.y)
    }
}

fn explore(
    depth: i32,
    instructions: &<Day7 as Solution>::Input,
    label: String,
    locations: &Vec<Location>,
    mut seen: &mut HashSet<String>,
) -> Option<Pos> {
    let depth = depth + 1;
    if !seen.insert(label.to_string()) {
        println!("Skipping Depth {depth} At {label}");
        return None;
    }
    for location in locations {
        println!("Depth {depth} At {label}: checking location: [{location}]");

        let pos = match location {
            Location::At(pos) => {
                println!(">>>>> solution");
                Some(Pos { x: pos.x, y: pos.y })
            }
            Location::Between(a, b) => {
                let inst_a = &instructions[a];
                let inst_b = &instructions[b];
                let Some(pos_a) = explore(depth, instructions, a.to_string(), inst_a, &mut seen)
                else {
                    continue;
                };

                let Some(pos_b) = explore(depth, instructions, b.to_string(), inst_b, &mut seen)
                else {
                    continue;
                };
                Some(Pos {
                    x: (pos_a.x + pos_b.x) / 2,
                    y: (pos_a.y + pos_b.y) / 2,
                })
            }
            Location::From(a, delta) => {
                let Some(pos_a) = explore(
                    depth,
                    instructions,
                    a.to_string(),
                    &instructions[a],
                    &mut seen,
                ) else {
                    continue;
                };
                Some(Pos {
                    x: pos_a.x + delta.x,
                    y: pos_a.y + delta.y,
                })
            }
            Location::Sandwich(mid, edge) => {
                let inst_mid = &instructions[mid];
                let inst_edge = &instructions[edge];
                let Some(pos_mid) =
                    explore(depth, instructions, mid.to_string(), inst_mid, &mut seen)
                else {
                    continue;
                };
                let Some(pos_edge) =
                    explore(depth, instructions, edge.to_string(), inst_edge, &mut seen)
                else {
                    continue;
                };

                let dx = pos_mid.x - pos_edge.x;
                let dy = pos_mid.y - pos_edge.y;

                Some(Pos {
                    x: pos_edge.x + 2 * dx,
                    y: pos_edge.y + 2 * dy,
                })
            }
        };
        seen.remove(&label);

        return pos;
    }
    seen.remove(&label);
    None
}

// Now consider an input like this, where neither line can be used on its own:

// ```
// M is at 10,10
// M is between X and Y
// Y is +4,+2 from X
// ```
// X from M is between X and Y needs Y.
// Y from that same line needs X.
// Y from the From line needs X, and X from its reversal needs Y.

fn extend_instructions(instructions: &<Day7 as Solution>::Input) -> <Day7 as Solution>::Input {
    let mut new_insts = instructions.clone();
    for (instruction, locations) in instructions {
        for location in locations {
            match location {
                Location::At(_) => continue,
                Location::Sandwich(_, _) => todo!(),
                Location::Between(a, b) => {
                    new_insts
                        .entry(a.to_string())
                        .or_default()
                        .push(Location::Sandwich(instruction.to_string(), b.to_string()));
                    new_insts
                        .entry(b.to_string())
                        .or_default()
                        .push(Location::Sandwich(instruction.to_string(), a.to_string()));
                }
                Location::From(a, pos) => {
                    new_insts
                        .entry(a.to_string())
                        .or_default()
                        .push(Location::From(
                            instruction.to_string(),
                            Pos {
                                x: -pos.x,
                                y: -pos.y,
                            },
                        ));
                }
            }
        }
    }

    new_insts
}
