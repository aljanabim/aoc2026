use super::location::*;
use nalgebra::*;
use std::collections::HashMap;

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
        let inst_shovel = &instructions["SHOVEL"];
        let pos = explore(instructions, inst_shovel);
        format!("{},{}", pos.x, pos.y)
    }

    fn part2(instructions: &Self::Input) -> Self::Answer2 {
        let label_num = create_label_map(instructions);
        let cols = label_num.len();
        let rows = get_num_rows(instructions);
        println!("N rows: {rows} N cols {cols}");
        let mut m_a = DMatrix::<f64>::zeros(rows, cols);
        let mut m_b = DMatrix::<f64>::zeros(rows, 2);

        let mut row = 0;
        for (instruction, locations) in instructions {
            let col_i = label_num[instruction as &str];
            for location in locations {
                match location {
                    Location::At(pos) => {
                        m_a[(row, col_i)] = 1.0;
                        m_b[(row, 0)] = pos.x as f64;
                        m_b[(row, 1)] = pos.y as f64;
                    }
                    Location::Between(a, b) => {
                        let col_a = label_num[a as &str];
                        let col_b = label_num[b as &str];

                        m_a[(row, col_i)] = 2.0;
                        m_a[(row, col_a)] = -1.0;
                        m_a[(row, col_b)] = -1.0;
                        m_b[(row, 0)] = 0.0;
                        m_b[(row, 1)] = 0.0;
                    }
                    Location::From(a, pos) => {
                        let col_a = label_num[a as &str];
                        m_a[(row, col_i)] = 1.0;
                        m_a[(row, col_a)] = -1.0;
                        m_b[(row, 0)] = pos.x as f64;
                        m_b[(row, 1)] = pos.y as f64;
                    }
                }
                row += 1;
            }
        }

        let svd = m_a.svd(true, true);
        let sol = svd.solve(&m_b, 1e-9).unwrap();
        let x_row = label_num["X"];
        format!(
            "{},{}",
            sol[(x_row, 0)].round() as i32,
            sol[(x_row, 1)].round() as i32
        )
    }
}

fn get_num_rows(instructions: &<Day7 as Solution>::Input) -> usize {
    let mut rows = 0;
    for (_, locations) in instructions {
        rows += locations.len();
    }
    rows
}

fn explore(instructions: &<Day7 as Solution>::Input, locations: &Vec<Location>) -> Pos {
    for location in locations {
        return match location {
            Location::At(pos) => Pos { x: pos.x, y: pos.y },
            Location::Between(a, b) => {
                let inst_a = &instructions[a];
                let inst_b = &instructions[b];
                let pos_a = explore(instructions, inst_a);
                let pos_b = explore(instructions, inst_b);
                Pos {
                    x: (pos_a.x + pos_b.x) / 2,
                    y: (pos_a.y + pos_b.y) / 2,
                }
            }
            Location::From(a, delta) => {
                let pos_a = explore(instructions, &instructions[a]);
                Pos {
                    x: pos_a.x + delta.x,
                    y: pos_a.y + delta.y,
                }
            }
        };
    }
    Pos { x: 0, y: 0 }
}

fn create_label_map<'a>(instructions: &'a <Day7 as Solution>::Input) -> HashMap<&'a str, usize> {
    let mut label_num: HashMap<&'a str, usize> = HashMap::new();

    let mut add = |label: &'a str| {
        let count = label_num.len();
        label_num.entry(label).or_insert(count);
    };

    for (instruction, locations) in instructions {
        add(instruction);

        for location in locations {
            match location {
                Location::Between(a, b) => {
                    add(a);
                    add(b);
                }
                Location::From(a, _) => add(a),
                _ => {}
            }
        }
    }
    label_num
}
