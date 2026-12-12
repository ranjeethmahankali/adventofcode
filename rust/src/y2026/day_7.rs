/*!
--- Day 7: Lava Flows ---

The Elves bring the train to a stop at the base of a large volcano. An entire barrel of quantum uncertainty has been buried here under the
ash and volcanic rock for security reasons.

For additional security reasons (and definitely not just because the Elf responsible for bringing the shovel forgot to bring the shovel), the
Elves didn't bring the shovel.

Fortunately, there is an emergency backup shovel nearby, which can be found by following the very convenient emergency backup shovel
location instructions (your puzzle input) that one of the Elves keeps taped to the inside of his hat at all times.

The location instructions describe a set of 2D locations, each named by a unique sequence of capital letters. The locations are described in
the following ways:

* X is at 123,456 means that location X is at coordinates 123,456.
* Y is -2,+8 from X means that location Y's coordinates can be found by starting at location X and then going -2,+8 from there. (So, if X
 were at 123,456, then Y would be at 121,464.)
* Z is between X and Y means that location Z is exactly halfway between locations X and Y. (So, if X were at 123,456 and Y were at
 121,464, then Z would be at 122,460.)

For example:

A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B

You can find the SHOVEL by following the instructions as necessary:

* SHOVEL is between F and C. F is at 9960,13817, but C is unknown.
* C is -91,+60 from D, but the location of D is unknown.
* D is between E (at 10379,13888) and B (unknown).
* B is +17,-161 from A (which is at 10606,13707). So, B must be at 10623,13546.
* Now that B and E are known, D must be exactly halfway between them at 10501,13717.
* That means C must be at 10410,13777 (-91,+60 from D).
* Since SHOVEL is exactly halfway between F (9960,13817) and C, SHOVEL must be at 10185,13797.

So, in this example, the SHOVEL is at 10185,13797.

As he hands you the document from the inside of his hat, the Elf warns you to be careful; there are a lot of extra unrelated instructions in
there for non-shovel things. What are the coordinates of the SHOVEL?

--- Part Two ---

The Elves excitedly locate the shovel under a pile of excellent metamorphic rocks! Unfortunately, there's another problem.

As an even further layer of security, the Elves also don't actually know where the barrel of quantum uncertainty was buried.

Fortunately, the Elf who gave you the instructions remembers one important detail: they buried it under a giant X.

Check your location instructions again. What are the coordinates of the X?
*/
use crate::Case;
use std::{
    collections::{HashMap, hash_map::Entry},
    ops::Range,
};

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

enum Op<'a> {
    Location(&'a str, i32, i32),
    From(&'a str, i32, i32, &'a str),
    Between(&'a str, &'a str, &'a str),
}

fn parse_instruction<'a>(line: &'a str) -> Op<'a> {
    let (name, rest) = line.split_once(' ').expect("Cannot split the first word");
    if let Some(coord_str) = rest.strip_prefix("is at ") {
        let (xstr, ystr) = coord_str.split_once(',').expect("Cannot split coordinates");
        let [x, y] = [xstr, ystr].map(|c| c.parse::<i32>().expect("Cannot parse integer"));
        Op::Location(name, x, y)
    } else if let Some(arg_str) = rest.strip_prefix("is between ") {
        let (xstr, ystr) = arg_str
            .split_once(" and ")
            .expect("Cannot split arguments of the 'between' op");
        Op::Between(name, xstr, ystr)
    } else if let Some(relative) = rest.strip_prefix("is ") {
        let (coords, other) = relative
            .split_once(" from ")
            .expect("Cannot parse 'from' op");
        let (xstr, ystr) = coords.split_once(',').expect("Cannot parse coords");
        let [x, y] = [xstr, ystr].map(|c| c.parse::<i32>().expect("Cannot parse integer"));
        Op::From(name, x, y, other)
    } else {
        unreachable!("Unknown instruction");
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
                        Op::Location(..) => {
                            panic!("Location instruction should not be deferred.")
                        }
                        Op::From(_name, rel_x, rel_y, other) => match locations.get(other) {
                            Some(&(pos_x, pos_y)) => (pos_x + rel_x, pos_y + rel_y),
                            None => panic!("Dependency was not computed"),
                        },
                        Op::Between(_name, a, b) => match (locations.get(a), locations.get(b)) {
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
                match inst {
                    Op::Location(name, x, y) => {
                        locations.insert(name, (x, y));
                    }
                    Op::From(name, x, y, other) => {
                        stack.push((name, Some(Op::From(name, x, y, other))));
                        stack.push((other, None));
                    }
                    Op::Between(name, a, b) => {
                        stack.push((name, Some(Op::Between(name, a, b))));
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

#[inline(always)]
fn get_var_idx<'a>(idxmap: &mut HashMap<&'a str, u32>, name: &'a str) -> u32 {
    let maybe = idxmap.len();
    match idxmap.entry(name) {
        Entry::Occupied(occupied) => *occupied.get(),
        Entry::Vacant(vacant) => *vacant.insert(maybe as u32),
    }
}

#[derive(Default)]
struct SparseMatrix {
    coeff: Vec<(u32, i32)>,
    offsets: Vec<usize>,
}

impl std::fmt::Display for SparseMatrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n_rows = self.offsets.len();
        for row in 0..n_rows {
            for (idx, c) in &self.coeff[self.get_coeff_range(row)] {
                write!(f, "({idx}, {c}), ")?;
            }
            writeln!(f, "")?;
        }
        Ok(())
    }
}

impl SparseMatrix {
    fn push_eq(&mut self, coeff: &[(u32, i32)]) {
        let offset = self.coeff.len();
        self.offsets.push(offset);
        self.coeff.extend_from_slice(coeff);
        self.coeff[offset..].sort();
    }

    fn get_coeff(sparse_coeff: &[(u32, i32)], idx: u32) -> i32 {
        for (i, coeff) in sparse_coeff {
            if *i > idx {
                return 0;
            } else if *i == idx {
                return *coeff;
            }
        }
        return 0;
    }

    fn get_coeff_range(&self, row_idx: usize) -> Range<usize> {
        let offset = self.offsets[row_idx];
        let next = self
            .offsets
            .get(row_idx + 1)
            .copied()
            .unwrap_or(self.coeff.len());
        offset..next
    }

    fn get_weights(a: i32, b: i32) -> (i32, i32) {
        let asign = a.signum();
        let bsign = b.signum();
        let (a, b) = (a.unsigned_abs(), b.unsigned_abs());
        let lcm = calc_lcm(a, b);
        let (wa, wb) = (lcm / a, lcm / b);
        if asign == bsign {
            (-(wa as i32), wb as i32)
        } else {
            (wa as i32, wb as i32)
        }
    }

    fn get_pivot_column(sparse_coeff: &[(u32, i32)], goal_var: u32) -> Option<(u32, i32)> {
        sparse_coeff
            .iter()
            // We skip 0 and 1 because they're reserved for x and y coordinates.
            // We also skip the goal_variable so that the elimination isolates it for the end.
            .find(|(i, c)| *i > 1 && *i != goal_var && *c != 0)
            .or_else(|| sparse_coeff.iter().find(|(i, c)| *i > 1 && *c != 0))
            .copied()
    }

    fn walk_coeff(
        left: &[(u32, i32)],
        right: &[(u32, i32)],
    ) -> impl Iterator<Item = (u32, i32, i32)> {
        let mut left = left.iter();
        let mut right = right.iter();
        let mut l = left.next().copied();
        let mut r = right.next().copied();
        std::iter::from_fn(move || match (l, r) {
            (None, None) => None,
            (None, Some((ri, rc))) => {
                let out = (ri, 0, rc);
                r = right.next().copied();
                Some(out)
            }
            (Some((li, lc)), None) => {
                let out = (li, lc, 0);
                l = left.next().copied();
                Some(out)
            }
            (Some((li, lc)), Some((ri, rc))) => match li.cmp(&ri) {
                std::cmp::Ordering::Less => {
                    let out = (li, lc, 0);
                    l = left.next().copied();
                    Some(out)
                }
                std::cmp::Ordering::Equal => {
                    let out = (li, lc, rc);
                    l = left.next().copied();
                    r = right.next().copied();
                    Some(out)
                }
                std::cmp::Ordering::Greater => {
                    let out = (ri, 0, rc);
                    r = right.next().copied();
                    Some(out)
                }
            },
        })
    }

    fn reduce_coeff(coeff: &mut [(u32, i32)]) {
        let gcd = coeff
            .iter()
            .fold(0, |gcd, (_ai, ac)| calc_gcd(ac.unsigned_abs(), gcd))
            .cast_signed();
        coeff.iter_mut().for_each(|(_i, c)| *c /= gcd);
    }

    fn solve_by_guassian_elimination(&mut self, goal_var: u32) -> (i32, i32) {
        let n_eq = self.offsets.len();
        let mut pivot_coeff = Vec::<(u32, i32)>::new();
        let mut other_mat = SparseMatrix::default();
        for i in 0..n_eq {
            pivot_coeff.clear();
            let irange = self.get_coeff_range(i);
            pivot_coeff.extend_from_slice(&self.coeff[irange.clone()]);
            let (ifirst, ic) = match Self::get_pivot_column(&pivot_coeff, goal_var) {
                Some(val) => val,
                None => continue,
            };
            if ifirst == goal_var {
                debug_assert_eq!(0, Self::get_coeff(&pivot_coeff, 0) % ic);
                debug_assert_eq!(0, Self::get_coeff(&pivot_coeff, 1) % ic);
                return (
                    Self::get_coeff(&pivot_coeff, 0) / ic,
                    Self::get_coeff(&pivot_coeff, 1) / ic,
                );
            }
            // Now we visit all rows of the matrix below i, and make the coefficient at position ifirst zero.
            other_mat.offsets.clear();
            other_mat.coeff.clear();
            for j in (i + 1)..n_eq {
                let jcoeff = &self.coeff[self.get_coeff_range(j)];
                let (wa, wb) = {
                    let jc = Self::get_coeff(jcoeff, ifirst);
                    if jc == 0 {
                        other_mat.offsets.push(other_mat.coeff.len());
                        other_mat.coeff.extend_from_slice(jcoeff);
                        continue;
                    }
                    Self::get_weights(ic, jc)
                };
                {
                    // Push the new eq to the other_mat.
                    let offset = other_mat.coeff.len();
                    other_mat.offsets.push(offset);
                    other_mat
                        .coeff
                        .extend(Self::walk_coeff(&pivot_coeff, jcoeff).filter_map(
                            |(idx, a, b)| {
                                let c = wa * a + wb * b;
                                if c == 0 { None } else { Some((idx, c)) }
                            },
                        ));
                    Self::reduce_coeff(&mut other_mat.coeff[offset..]);
                    let current_coeff = &other_mat.coeff[offset..];
                    if let Some((idx, c)) = Self::get_pivot_column(current_coeff, goal_var)
                        && idx == goal_var
                    {
                        debug_assert_eq!(0, Self::get_coeff(current_coeff, 0) % c);
                        debug_assert_eq!(0, Self::get_coeff(current_coeff, 1) % c);
                        return (
                            Self::get_coeff(current_coeff, 0) / c,
                            Self::get_coeff(current_coeff, 1) / c,
                        );
                    }
                }
            }
            self.coeff.truncate(irange.end);
            self.offsets.truncate(i + 1);
            self.coeff.extend(other_mat.coeff.drain(..));
            self.offsets
                .extend(other_mat.offsets.drain(..).map(|off| off + irange.end));
        }
        unreachable!(
            "The pivot column function intentionall saves the goal variable to the last. We should have isolated the goal variable and returned a solution by now."
        );
    }
}

#[inline(always)]
fn calc_lcm(a: u32, b: u32) -> u32 {
    (a / calc_gcd(a, b)) * b
}

#[inline(always)]
fn calc_gcd(a: u32, b: u32) -> u32 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn part_2(input: &str) -> (i32, i32) {
    let mut idxmap = HashMap::new();
    let x_coord = get_var_idx(&mut idxmap, "_x_coordinate");
    let y_coord = get_var_idx(&mut idxmap, "_y_coordinate");
    input
        .trim()
        .lines()
        .fold(
            SparseMatrix::default(),
            |mut mat, line| match parse_instruction(line) {
                Op::Location(name, x, y) => {
                    let idx = get_var_idx(&mut idxmap, name);
                    // x, y = name
                    mat.push_eq(&[(x_coord, x), (y_coord, y), (idx, 1)]);
                    mat
                }
                Op::From(name, x, y, other) => {
                    let (idx, other_idx) = (
                        get_var_idx(&mut idxmap, name),
                        get_var_idx(&mut idxmap, other),
                    );
                    // x, y = name - other
                    mat.push_eq(&[(x_coord, x), (y_coord, y), (idx, 1), (other_idx, -1)]);
                    mat
                }
                Op::Between(name, a, b) => {
                    // 0, 0 = 2 * name - a - b
                    let (idx, ai, bi) = (
                        get_var_idx(&mut idxmap, name),
                        get_var_idx(&mut idxmap, a),
                        get_var_idx(&mut idxmap, b),
                    );
                    mat.push_eq(&[(idx, 2), (ai, -1), (bi, -1)]);
                    mat
                }
            },
        )
        .solve_by_guassian_elimination(*idxmap.get("X").expect("Cannot find goal variable's index"))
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

fn t_part_2() {
    assert_eq!((12939, 11091), part_2(INPUT));
}

fn b_part_1() {
    part_1(std::hint::black_box(INPUT));
}

fn b_part_2() {
    part_2(std::hint::black_box(INPUT));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_7.txt");
