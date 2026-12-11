/*!
--- Day 11: Sprawling Warehouse ---

The Elves bring the train to a stop at a massive storage facility that seems to go on forever. Due to its proximity to the North Pole
complex, a vast array of useful things have been staged here. Today, the Elves just need to grab the official North Pole hard copy of pi.

You all make your way inside and find the on-duty warehouse manager. He explains that the bad weather recently caused a nearby tree to
fall and take out the power lines for the facility. Although they managed to repair the power lines, the brief power outage had given one
of the Elves an opportunity to take a walk, during which she found a particularly cool rock. When she brought the rock back, another Elf
got a little too excited about it, startling yet another Elf across the warehouse, who spilled his coffee on the only computer old enough to
run the warehouse logistics software that tracks where items are located.

They do have a backup copy of the warehouse logistics software (your puzzle input), but no computer to run it on. Fortunately, he does
remember that the official North Pole hard copy of pi is item number 2026. You should be able to feed that item number into the software to
get the location of pi.

The logistics software runs on a computer that has only a single register called the accumulator, or acc for short. The software is written in
a simple but unusual assembly language which only has two instructions:

* acc = acc + X takes the current value of the accumulator, adds X to it, and stores the result back into the accumulator.
* acc = X - acc takes the value X, subtracts the value of the accumulator from it, and stores the result into the accumulator.

So, if the accumulator contains 11, the instruction acc = acc + -3 would change the accumulator to 8. After that, the instruction acc = 93
- acc would change the accumulator to 85.

Optionally, any instruction can be modified by a single conditional expression which appears after the instruction. This condition can be in
one of two forms:

* ... if acc < Y means the instruction is only run if the accumulator's value is less than Y.
* ... if acc > Y means the instruction is only run if the accumulator's value is greater than Y.

So, if the accumulator starts with the value 90, running the instruction acc = acc + 10 if acc < 100 would change the accumulator to
100. If the same instruction were run a second time, it would do nothing, leaving 100 in the accumulator.

For example, suppose you had the following logistics software:

acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359

To run the program, initialize the accumulator to the item number of the item you would like to locate, 2026. Then, execute each
instruction from top to bottom. Afterward, the accumulator will contain the ID of the location where that item is stored.

In the above example, running the logistics software on item number 2026 produces a location ID of 3545.

What location ID does the logistics software report for item number 2026?

--- Part Two ---

You and the other Elves head over to the location you identified. However, instead of finding the official North Pole hard copy of pi, you
only find a book titled "Warehouse Logistics Software Operation Manual".

According to the manual, someone misremembered what the logistics software actually does. Rather than taking an item number and
returning its location ID, the logistics software actually takes a location ID and returns the item number of the item stored there.

Location IDs are integers, but are otherwise unconstrained; they can even be negative! The Elves need the complete hard copy of pi and
can't afford to miss any pieces, so you need to figure out every location ID which produces the item number of the hard copy, 2026.

In the above example, there are exactly 40 location IDs which produce item number 2026:

412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507

How many location IDs produce item number 2026?

*/

use std::ops::{Add, Sub};

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn run_prog(input: &str, acc: isize) -> isize {
    input.trim().lines().fold(acc, |acc, line| {
        let line = &line[6..]; // Strip the 'acc = ' prefix.
        if let Some(rest) = line.strip_prefix("acc + ") {
            match rest.split_once(' ') {
                Some((value, rest)) => {
                    let value = value.parse::<isize>().expect("Cannot parse integer");
                    let rest = &rest[7..]; // Strip 'if acc '.
                    let (cmp, rhs) = rest.split_once(' ').expect("Cannot parse inequality");
                    let rhs = rhs.parse::<isize>().expect("Cannot parse integer");
                    if cmp == "<" {
                        if acc < rhs { acc + value } else { acc }
                    } else {
                        if acc > rhs { acc + value } else { acc }
                    }
                }
                None => acc + rest.parse::<isize>().expect("Cannot parse integer"),
            }
        } else {
            let (value, rest) = line.split_once(" - ").expect("Cannot parse subtraction");
            let value = value.parse::<isize>().expect("Cannot parse integer");
            if let Some(rest) = rest.strip_prefix("acc if acc ") {
                let (cmp, rhs) = rest.split_once(' ').expect("Cannot parse inequality");
                let rhs = rhs.parse::<isize>().expect("Cannot parse integer");
                if cmp == "<" {
                    if acc < rhs { value - acc } else { acc }
                } else {
                    if acc > rhs { value - acc } else { acc }
                }
            } else {
                value - acc
            }
        }
    })
}

fn part_1(input: &str) -> isize {
    run_prog(input, 2026isize)
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Num {
    Many(isize, isize),
    One(isize),
}

impl Add<isize> for Num {
    type Output = Self;

    fn add(self, rhs: isize) -> Self::Output {
        match self {
            Num::Many(start, end) => Num::Many(
                if start == isize::MIN {
                    isize::MIN
                } else {
                    start + rhs
                },
                if end == isize::MAX {
                    isize::MAX
                } else {
                    end + rhs
                },
            ),
            Num::One(val) => Num::One(val + rhs),
        }
    }
}

impl Sub<isize> for Num {
    type Output = Self;

    fn sub(self, rhs: isize) -> Self::Output {
        match self {
            Num::Many(start, end) => Num::Many(
                if start == isize::MIN {
                    isize::MIN
                } else {
                    start - rhs
                },
                if end == isize::MAX {
                    isize::MAX
                } else {
                    end - rhs
                },
            ),
            Num::One(val) => Num::One(val - rhs),
        }
    }
}

impl Sub<Num> for isize {
    type Output = Num;

    fn sub(self, rhs: Num) -> Self::Output {
        match rhs {
            Num::Many(start, end) => Num::Many(
                if end == isize::MAX {
                    isize::MIN
                } else {
                    self - end + 1
                },
                if start == isize::MIN {
                    isize::MAX
                } else {
                    self - start + 1
                },
            ),
            Num::One(val) => Num::One(self - val),
        }
    }
}

#[derive(Debug)]
struct NumSet {
    nums: Vec<Num>,
}

impl NumSet {
    fn from_iter(epoch: usize, nums: impl Iterator<Item = Num>) -> Self {
        let mut out = NumSet {
            nums: nums.collect(),
        };
        // In the early stages, merging makes a huge difference. In the later stages, list gets
        // longer, merging gets slower, and the payoff also goes down. This perfect square trick is
        // just to merge less and less frequently as we go forward. And this doubled the speed the
        // the benchmark.
        if epoch.isqrt().pow(2) != epoch {
            return out;
        }
        out.nums.retain(|n| match n {
            Num::Many(a, b) if a == b => false,
            _ => true,
        });
        out.nums.sort_by(|a, b| match (a, b) {
            (Num::Many(a, _), Num::Many(b, _))
            | (Num::Many(a, _), Num::One(b))
            | (Num::One(a), Num::Many(b, _))
            | (Num::One(a), Num::One(b)) => a.cmp(b),
        });
        let mut write = 0usize;
        for read in 1..out.nums.len() {
            let merged = match (&out.nums[write], &out.nums[read]) {
                (Num::Many(a_start, a_end), Num::Many(b_start, b_end)) if a_end >= b_start => {
                    Some(Num::Many(*a_start, *b_end.max(a_end)))
                }
                (Num::Many(..), Num::Many(..)) => None,
                (Num::One(val), Num::Many(start, end)) | (Num::Many(start, end), Num::One(val))
                    if (*val >= *start) && (*val < *end) =>
                {
                    Some(Num::Many(*start, *end))
                }
                (Num::One(val), Num::Many(start, end)) | (Num::Many(start, end), Num::One(val))
                    if *val + 1 == *start =>
                {
                    Some(Num::Many(*val, *end))
                }
                (Num::One(val), Num::Many(start, end)) | (Num::Many(start, end), Num::One(val))
                    if *val == *end =>
                {
                    Some(Num::Many(*start, *val + 1))
                }
                (Num::One(a), Num::One(b)) if *b == *a + 1 => Some(Num::Many(*a, *b + 1)),
                _ => None,
            };
            match merged {
                Some(merged) => {
                    out.nums[write] = merged;
                }
                None => {
                    write += 1;
                    out.nums[write] = out.nums[read];
                }
            }
        }
        out.nums.truncate(write + 1);
        out
    }

    fn count(&self) -> usize {
        self.nums
            .iter()
            .map(|n| match n {
                Num::Many(lo, hi) => (hi - lo) as usize,
                Num::One(_) => 1,
            })
            .sum()
    }
}

impl Num {
    fn split_lt(self, limit: isize) -> [Option<Self>; 2] {
        match self {
            Num::Many(start, end) if end <= limit => [Some(Num::Many(start, end)), None],
            Num::Many(start, end) if start < limit && end > limit => {
                [Some(Num::Many(start, limit)), Some(Num::Many(limit, end))]
            }
            Num::Many(start, end) => [None, Some(Num::Many(start, end))],
            Num::One(val) if val < limit => [Some(Num::One(val)), None],
            Num::One(val) => [None, Some(Num::One(val))],
        }
    }

    fn split_gt(self, limit: isize) -> [Option<Self>; 2] {
        match self {
            Num::Many(start, end) if end <= (limit + 1) => [None, Some(Num::Many(start, end))],
            Num::Many(start, end) if end > (limit + 1) && start <= limit => [
                Some(Num::Many(limit + 1, end)),
                Some(Num::Many(start, limit + 1)),
            ],
            Num::Many(start, end) => [Some(Num::Many(start, end)), None],
            Num::One(val) if val > limit => [Some(Num::One(val)), None],
            Num::One(val) => [None, Some(Num::One(val))],
        }
    }
}

fn part_2(input: &str) -> usize {
    input
        .trim()
        .lines()
        .rev()
        .fold(
            (
                0usize,
                NumSet {
                    nums: vec![Num::One(2026)],
                },
            ),
            |(epoch, acc), line| {
                let line = &line[6..]; // Strip the 'acc = ' prefix.
                if let Some(rest) = line.strip_prefix("acc + ") {
                    match rest.split_once(' ') {
                        Some((value, rest)) => {
                            let value = value.parse::<isize>().expect("Cannot parse integer");
                            let rest = &rest[7..]; // Strip 'if acc '.
                            let (cmp, rhs) = rest.split_once(' ').expect("Cannot parse inequality");
                            let rhs = rhs.parse::<isize>().expect("Cannot parse integer");
                            (
                                epoch + 1,
                                NumSet::from_iter(
                                    epoch,
                                    acc.nums.into_iter().flat_map(|a| {
                                        if cmp == "<" {
                                            (a - value).split_lt(rhs)[0]
                                                .into_iter()
                                                .chain(a.split_lt(rhs)[1].into_iter())
                                        } else {
                                            (a - value).split_gt(rhs)[0]
                                                .into_iter()
                                                .chain(a.split_gt(rhs)[1].into_iter())
                                        }
                                    }),
                                ),
                            )
                        }
                        None => {
                            let value = rest.parse::<isize>().expect("Cannot parse integer");
                            (
                                epoch + 1,
                                NumSet::from_iter(epoch, acc.nums.into_iter().map(|a| a - value)),
                            )
                        }
                    }
                } else {
                    let (value, rest) = line.split_once(" - ").expect("Cannot parse subtraction");
                    let value = value.parse::<isize>().expect("Cannot parse integer");
                    if let Some(rest) = rest.strip_prefix("acc if acc ") {
                        let (cmp, rhs) = rest.split_once(' ').expect("Cannot parse inequality");
                        let rhs = rhs.parse::<isize>().expect("Cannot parse integer");
                        (
                            epoch + 1,
                            NumSet::from_iter(
                                epoch,
                                acc.nums.into_iter().flat_map(|a| {
                                    if cmp == "<" {
                                        (value - a).split_lt(rhs)[0]
                                            .into_iter()
                                            .chain(a.split_lt(rhs)[1].into_iter())
                                    } else {
                                        (value - a).split_gt(rhs)[0]
                                            .into_iter()
                                            .chain(a.split_gt(rhs)[1].into_iter())
                                    }
                                }),
                            ),
                        )
                    } else {
                        (
                            epoch + 1,
                            NumSet::from_iter(epoch, acc.nums.into_iter().map(|a| value - a)),
                        )
                    }
                }
            },
        )
        .1
        .count()
}

fn t_part_1() {
    assert_eq!(3545, part_1(EXAMPLE));
    assert_eq!(309390566, part_1(INPUT));
}

fn t_part_2() {
    assert!(
        [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ]
        .into_iter()
        .all(|val| run_prog(EXAMPLE, val) == 2026)
    );
    assert_eq!(40, part_2(EXAMPLE));
    assert_eq!(235077761236140, part_2(INPUT));
}

fn b_part_1() {
    part_1(std::hint::black_box(INPUT));
}

fn b_part_2() {
    part_2(std::hint::black_box(INPUT));
}

const EXAMPLE: &str = "
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

const INPUT: &str = include_str!("../../../inputs/2026/day_11.txt");
