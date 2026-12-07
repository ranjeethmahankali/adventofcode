use crate::Case;
use std::collections::HashMap;

pub const TESTS: &[Case] = cases![t_part_1];
pub const BENCHES: &[Case] = cases![b_part_1];

enum Op<'a> {
    Location(i32, i32),
    From(i32, i32, &'a str),
    Between(&'a str, &'a str),
}

struct Instruction<'a> {
    name: &'a str,
    op: Op<'a>,
}

fn parse_instruction<'a>(line: &'a str) -> Instruction<'a> {
    let (name, rest) = line.split_once(' ').expect("Cannot split the first word");
    if let Some(coord_str) = rest.strip_prefix("is at ") {
        let (xstr, ystr) = coord_str.split_once(',').expect("Cannot split coordinates");
        let [x, y] = [xstr, ystr].map(|c| c.parse::<i32>().expect("Cannot parse integer"));
        Instruction {
            name,
            op: Op::Location(x, y),
        }
    } else if let Some(arg_str) = rest.strip_prefix("is between ") {
        let (xstr, ystr) = arg_str
            .split_once(" and ")
            .expect("Cannot split arguments of the 'between' op");
        Instruction {
            name,
            op: Op::Between(xstr, ystr),
        }
    } else if let Some(relative) = rest.strip_prefix("is ") {
        let (coords, other) = relative
            .split_once(" from ")
            .expect("Cannot parse 'from' op");
        let (xstr, ystr) = coords.split_once(',').expect("Cannot parse coords");
        let [x, y] = [xstr, ystr].map(|c| c.parse::<i32>().expect("Cannot parse integer"));
        Instruction {
            name,
            op: Op::From(x, y, other),
        }
    } else {
        panic!("Unknown instruction");
    }
}

fn part_1(input: &str) -> (i32, i32) {
    let instructions = HashMap::<&str, &str>::from_iter(input.trim().lines().filter_map(|line| {
        let (first, rest) = line
            .split_once(' ')
            .expect("Cannot split first word of line");
        if rest.starts_with("is ") {
            Some((first, line))
        } else {
            None
        }
    }));
    let mut locations = HashMap::<&str, (i32, i32)>::new();
    let mut stack = Vec::<(&str, Option<Op>)>::new();
    stack.push(("SHOVEL", None));
    while let Some((name, op)) = stack.pop() {
        if locations.contains_key(name) {
            continue;
        }
        match op {
            Some(op) => {
                locations.insert(
                    name,
                    match op {
                        Op::Location(_, _) => {
                            panic!("Location instruction should not be deferred.")
                        }
                        Op::From(rel_x, rel_y, other) => match locations.get(other) {
                            Some(&(pos_x, pos_y)) => (pos_x + rel_x, pos_y + rel_y),
                            None => panic!("Dependency was not computed"),
                        },
                        Op::Between(a, b) => match (locations.get(a), locations.get(b)) {
                            (Some(&(ax, ay)), Some(&(bx, by))) => ((ax + bx) / 2, (ay + by) / 2),
                            _ => panic!("Dependency was not computed"),
                        },
                    },
                );
            }
            None => {
                // Find the instruction and parse it.
                let inst =
                    parse_instruction(instructions.get(name).expect("Cannot find instruction"));
                match inst.op {
                    Op::Location(x, y) => {
                        locations.insert(inst.name, (x, y));
                    }
                    Op::From(x, y, other) => {
                        stack.push((name, Some(Op::From(x, y, other))));
                        stack.push((other, None));
                    }
                    Op::Between(a, b) => {
                        stack.push((name, Some(Op::Between(a, b))));
                        stack.push((a, None));
                        stack.push((b, None));
                    }
                };
            }
        };
    }
    *locations
        .get("SHOVEL")
        .expect("Cannot find location of the shovel")
}

fn t_part_1() {
    assert_eq!(
        (10185, 13797),
        part_1(
            "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
        )
    );
    assert_eq!((10473, 16877), part_1(INPUT));
}

fn b_part_1() {
    part_1(std::hint::black_box(INPUT));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_7.txt");
