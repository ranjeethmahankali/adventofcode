/*!
--- Day 3: Mull It Over ---

"Our computers are having issues, so I have no idea if we have any Chief Historians in stock! You're
welcome to check the warehouse, though," says the mildly flustered shopkeeper at the North Pole
Toboggan Rental Shop. The Historians head out to take a look.

The shopkeeper turns to you. "Any chance you can see why our computers are having issues again?"

The computer appears to be trying to run a program, but its memory (your puzzle input) is corrupted. All
of the instructions have been jumbled up!

It seems like the goal of the program is just to multiply some numbers. It does that with instructions like
mul(X,Y), where X and Y are each 1-3 digit numbers. For instance, mul(44,46) multiplies 44 by 46 to get a result
of 2024. Similarly, mul(123,4) would multiply 123 by 4.

However, because the program's memory has been corrupted, there are also many invalid characters that
should be ignored, even if they look like part of a mul instruction. Sequences like mul(4*, mul(6,9!, ?(12,34), or
mul ( 2 , 4 ) do nothing.

For example, consider the following section of corrupted memory:

xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))

Only the four highlighted sections are real mul instructions. Adding up the result of each instruction
produces 161 (2*4 + 5*5 + 11*8 + 8*5).

Scan the corrupted memory for uncorrupted mul instructions. What do you get if you add up all of the
results of the multiplications?

Your puzzle answer was 165225049.

--- Part Two ---

As you scan through the corrupted memory, you notice that some of the conditional statements are also
still intact. If you handle some of the uncorrupted conditional statements in the program, you might be
able to get an even more accurate result.

There are two new instructions you'll need to handle:

* The do() instruction enables future mul instructions.
* The don't() instruction disables future mul instructions.

Only the most recent do() or don't() instruction applies. At the beginning of the program, mul instructions
are enabled.

For example:

xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))

This corrupted memory is similar to the example from before, but this time the mul(5,5) and mul(11,8)
instructions are disabled because there is a don't() instruction before them. The other mul instructions
function normally, including the one at the end that gets re-enabled by a do() instruction.

This time, the sum of the results is 48 (2*4 + 8*5).

Handle the new instructions; what do you get if you add up all of the results of just the enabled
multiplications?
*/

use itertools::Itertools;
use regex::Regex;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str) -> usize {
    Regex::new("mul\\(([0-9]{1,3}),([0-9]{1,3})\\)")
        .expect("Invalid regex")
        .captures_iter(input)
        .filter_map(|caps| {
            caps.iter()
                .skip(1)
                .flatten()
                .map(|cap| cap.as_str().parse::<usize>().expect("Cannot parse integer"))
                .collect_tuple::<(usize, usize)>()
        })
        .map(|(a, b)| a * b)
        .sum()
}

fn part_2(input: &str) -> usize {
    Regex::new("mul\\(([0-9]{1,3}),([0-9]{1,3})\\)|do\\(\\)|don't\\(\\)")
        .expect("Invalid regex")
        .captures_iter(input)
        .fold((true, 0usize), |(enabled, total), caps| {
            let mut caps = caps.iter();
            match caps
                .next()
                .and_then(|cap| cap.map(|cap| cap.as_str().split_once('('))) // Flatten the double nested options.
                .flatten()
            {
                Some((op, _)) => match (op, enabled) {
                    ("mul", true) => match caps
                        .filter_map(|cap| {
                            cap.map(|cap| {
                                cap.as_str().parse::<usize>().expect("Cannot parse integer")
                            })
                        })
                        .collect_tuple::<(usize, usize)>()
                    {
                        Some((a, b)) => (true, total + a * b),
                        None => (true, total),
                    },
                    ("mul", false) | ("don't", _) => (false, total),
                    ("do", _) => (true, total),
                    _ => (enabled, total),
                },
                None => (enabled, total),
            }
        })
        .1
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE_1), 161);
    assert_eq!(part_1(INPUT), 165225049);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE_2), 48);
    assert_eq!(part_2(INPUT), 108830766);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE_1: &str = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";
const EXAMPLE_2: &str = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
const INPUT: &str = include_str!("../../../inputs/2024/day_3.txt");
