use super::instruction::*;
use std::collections::HashMap;

use crate::{days::day07::instruction::Instruction, solution::Solution};

pub(crate) struct Day7;

impl Solution for Day7 {
    type Input = HashMap<String, Instruction>;
    type Answer1 = String;
    type Answer2 = String;
    const DAY: u8 = 7;

    fn parse(input: &str) -> Self::Input {
        let mut output = HashMap::new();
        for line in input.lines().filter(|s| !s.is_empty()) {
            let location: Vec<String> = line
                .replace(" is ", "_")
                .split("_")
                .map(|s| s.to_string())
                .collect();

            if let Ok(instruction) = location[1].parse() {
                output.insert(location[0].to_string(), instruction);
            }
        }
        output
    }

    fn part1(instructions: &Self::Input) -> Self::Answer1 {
        let inst_shovel = &instructions["SHOVEL"];
        let pos = explore(instructions, inst_shovel);
        format!("{},{}", pos.x, pos.y)
    }

    fn part2(instructions: &Self::Input) -> Self::Answer2 {
        let inst_shovel = &instructions["X"];
        let pos = explore(instructions, inst_shovel);
        format!("{},{}", pos.x, pos.y)
    }
}

fn explore(instructions: &<Day7 as Solution>::Input, instruction: &Instruction) -> Pos {
    match instruction {
        Instruction::At(pos) => Pos { x: pos.x, y: pos.y },
        Instruction::Between(a, b) => {
            let inst_a = &instructions[a];
            let inst_b = &instructions[b];
            let pos_a = explore(instructions, inst_a);
            let pos_b = explore(instructions, inst_b);
            Pos {
                x: (pos_a.x + pos_b.x) / 2,
                y: (pos_a.y + pos_b.y) / 2,
            }
        }
        Instruction::From(a, delta) => {
            let pos_a = explore(instructions, &instructions[a]);
            Pos {
                x: pos_a.x + delta.x,
                y: pos_a.y + delta.y,
            }
        }
    }
}
