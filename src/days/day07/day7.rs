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

    fn part1(instructions: &Self::Input) -> Self::Answer1 {
        let loc_shovel = &instructions["SHOVEL"];
        let mut seen: HashSet<(String, Location)> = HashSet::with_capacity(instructions.len());
        let mut cache: HashMap<(String, Location), Option<Pos>> =
            HashMap::with_capacity(instructions.len());
        // let pos = explore(instructions, "SHOVEL", loc_shovel, &mut seen).unwrap();
        let pos = Pos { x: 0, y: 0 };
        let output = "19385,14297".to_string();
        // assert_eq!(
        //     format!("{},{}", pos.x, pos.y),
        //     output,
        //     "Failed to ensure part 1 is untouched"
        // );
        format!("{},{}", pos.x, pos.y)
    }

    fn part2(instructions: &Self::Input) -> Self::Answer2 {
        let loc_x = &instructions["X"];
        let mut seen: HashSet<(String, Location)> = HashSet::with_capacity(instructions.len());
        let mut cache: HashMap<(String, Location), Option<Pos>> =
            HashMap::with_capacity(instructions.len());
        let _pos = explore(0, instructions, "X", loc_x, &mut seen, &mut cache)
            .expect("Found no solutions");
        // format!("{},{}", pos.x, pos.y)
        format!("{},{}", 0, 0)
    }
}

fn explore(
    depth: i32,
    instructions: &<Day7 as Solution>::Input,
    source_label: &str,
    locations: &Vec<Location>,
    mut seen: &mut HashSet<(String, Location)>,
    mut cache: &mut HashMap<(String, Location), Option<Pos>>,
) -> Option<Pos> {
    let depth = depth + 1;
    for location in locations {
        if let Some(pos) = cache.get(&(source_label.to_string(), location.clone())) {
            let comment = match pos {
                Some(p) => format!("({}, {})", p.x, p.y),
                None => "None".to_string(),
            };

            println!("In cache {source_label} location: [{location}] pos {comment}");

            return pos.clone();
        }
        if seen.contains(&(source_label.to_string(), location.clone())) {
            // println!("Depth {depth} Skipping {source_label}: checking location: [{location}]");
            continue;
        }
        seen.insert((source_label.to_string(), location.clone()));
        println!("Depth {depth} At {source_label}: checking location: [{location}]");
        return match location {
            Location::At(pos) => Some(Pos { x: pos.x, y: pos.y }),
            Location::Between(a, b) => {
                let loc_a =
                    find_all_locations(instructions, source_label, a.to_string(), &mut seen);
                let pos_a_opt = explore(depth, instructions, a, &loc_a, &mut seen, &mut cache);
                cache.insert((a.to_string(), location.clone()), pos_a_opt.clone());
                let Some(pos_a) = pos_a_opt else {
                    continue;
                };

                let loc_b =
                    find_all_locations(instructions, source_label, b.to_string(), &mut seen);
                let pos_b_opt = explore(depth, instructions, b, &loc_b, &mut seen, &mut cache);
                cache.insert((b.to_string(), location.clone()), pos_b_opt.clone());
                let Some(pos_b) = pos_b_opt else {
                    continue;
                };

                println!(">>>>> Got positions at {source_label}: location {location}");

                Some(Pos {
                    x: (pos_a.x + pos_b.x) / 2,
                    y: (pos_a.y + pos_b.y) / 2,
                })
            }
            Location::From(a, delta) => {
                let loc_a =
                    find_all_locations(instructions, source_label, a.to_string(), &mut seen);

                let pos_a_opt = explore(depth, instructions, a, &loc_a, &mut seen, &mut cache);
                cache.insert((a.to_string(), location.clone()), pos_a_opt.clone());
                let Some(pos_a) = pos_a_opt else {
                    continue;
                };

                println!(">>>>> Got positions at {source_label}: location {location}");
                return Some(Pos {
                    x: pos_a.x + delta.x,
                    y: pos_a.y + delta.y,
                });
            }
            Location::Sandwich(mid, edge) => {
                let loc_mid =
                    find_all_locations(instructions, source_label, mid.to_string(), &mut seen);
                let pos_mid_opt =
                    explore(depth, instructions, mid, &loc_mid, &mut seen, &mut cache);
                cache.insert((mid.to_string(), location.clone()), pos_mid_opt.clone());
                let Some(pos_mid) = pos_mid_opt else {
                    continue;
                };

                let loc_edge =
                    find_all_locations(instructions, source_label, edge.to_string(), &mut seen);
                let pos_edge_opt =
                    explore(depth, instructions, edge, &loc_edge, &mut seen, &mut cache);
                cache.insert((edge.to_string(), location.clone()), pos_edge_opt.clone());
                let Some(pos_edge) = pos_edge_opt else {
                    continue;
                };

                let dx = pos_mid.x - pos_edge.x;
                let dy = pos_mid.y - pos_edge.y;

                println!(">>>>> Got positions at {source_label}: location {location}");
                Some(Pos {
                    x: pos_edge.x + 2 * dx,
                    y: pos_edge.y + 2 * dy,
                })
            }
        };
    }
    None
}

fn find_all_locations(
    instructions: &<Day7 as Solution>::Input,
    _source_label: &str,
    target_label: String,
    seen: &mut HashSet<(String, Location)>,
) -> Vec<Location> {
    let new_insts = instructions
        .iter()
        .map(|(instruction, locations)| {
            locations
                .iter()
                .filter_map(|location| {
                    // if seen.contains(&(instruction.to_string(), location.clone())) {
                    //     return None;
                    // }
                    if instruction == &target_label {
                        return Some(location.clone());
                    }
                    match location {
                        Location::At(_) => None,
                        Location::Between(a, b) => {
                            if target_label == *a {
                                Some(Location::Sandwich(instruction.to_string(), b.to_string()))
                            } else if target_label == *b {
                                Some(Location::Sandwich(instruction.to_string(), a.to_string()))
                            } else {
                                None
                            }
                        }
                        Location::From(a, p) => {
                            if target_label == *a {
                                Some(Location::From(
                                    instruction.to_string(),
                                    Pos { x: -p.x, y: -p.y },
                                ))
                            } else {
                                None
                            }
                        }
                        Location::Sandwich(_, _) => None,
                    }
                })
                .collect()
        })
        .flat_map(|locs: Vec<Location>| locs)
        .collect();
    println!("All instructions for {target_label}");
    for inst in &new_insts {
        println!("\t{target_label} is {inst}");
    }
    new_insts
}
