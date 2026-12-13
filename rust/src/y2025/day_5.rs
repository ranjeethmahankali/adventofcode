/*!
--- Day 5: Cafeteria ---

As the forklifts break through the wall, the Elves are delighted to discover that there was a cafeteria on the
other side after all.

You can hear a commotion coming from the kitchen. "At this rate, we won't have any time left to put the
wreaths up in the dining hall!" Resolute in your quest, you investigate.

"If only we hadn't switched to the new inventory management system right before Christmas!" another Elf
exclaims. You ask what's going on.

The Elves in the kitchen explain the situation: because of their complicated new inventory management system,
they can't figure out which of their ingredients are fresh and which are spoiled. When you ask how it works, they
give you a copy of their database (your puzzle input).

The database operates on ingredient IDs. It consists of a list of fresh ingredient ID ranges, a blank line, and a list
of available ingredient IDs. For example:

3-5
10-14
16-20
12-18

1
5
8
11
17
32

The fresh ID ranges are inclusive: the range 3-5 means that ingredient IDs 3, 4, and 5 are all fresh. The ranges can
also overlap; an ingredient ID is fresh if it is in any range.

The Elves are trying to determine which of the available ingredient IDs are fresh. In this example, this is done as
follows:

* Ingredient ID 1 is spoiled because it does not fall into any range.
* Ingredient ID 5 is fresh because it falls into range 3-5.
* Ingredient ID 8 is spoiled.
* Ingredient ID 11 is fresh because it falls into range 10-14.
* Ingredient ID 17 is fresh because it falls into range 16-20 as well as range 12-18.
* Ingredient ID 32 is spoiled.

So, in this example, 3 of the available ingredient IDs are fresh.

Process the database file from the new inventory management system. How many of the available ingredient
IDs are fresh?

--- Part Two ---

The Elves start bringing their spoiled inventory to the trash chute at the back of the kitchen.

So that they can stop bugging you when they get new inventory, the Elves would like to know all of the IDs that
the fresh ingredient ID ranges consider to be fresh. An ingredient ID is still considered fresh if it is in any range.

Now, the second section of the database (the available ingredient IDs) is irrelevant. Here are the fresh
ingredient ID ranges from the above example:

3-5
10-14
16-20
12-18

The ingredient IDs that these ranges consider to be fresh are 3, 4, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, and 20. So, in
this example, the fresh ingredient ID ranges consider a total of 14 ingredient IDs to be fresh.

Process the database file again. How many ingredient IDs are considered to be fresh according to the fresh
ingredient ID ranges?
*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1_and_2];

fn parse_input(input: &str) -> (Box<[usize]>, Box<[usize]>) {
    let (ranges, nums) = input
        .trim()
        .split_once("\n\n")
        .expect("Unable to split input into ranges and ids");
    let ranges: Box<[(usize, usize)]> = ranges
        .trim()
        .lines()
        .map(|line| {
            let (lstr, rstr) = line.split_once("-").expect("Cannot parse range");
            (
                lstr.parse::<usize>().expect("Cannot parse integer"),
                rstr.parse::<usize>().expect("Cannot parse integer"),
            )
        })
        .collect();
    let n_ranges = ranges.len();
    let mut bounds: Box<[(usize, usize, bool)]> = ranges
        .iter()
        .enumerate()
        .flat_map(|(i, (l, r))| {
            std::iter::once((*l, i, true)).chain(std::iter::once((*r, i, false)))
        })
        .collect();
    bounds.sort_by(|(aval, ai, aflag), (bval, bi, bflag)| {
        (aval, ai, std::cmp::Reverse(aflag)).cmp(&(bval, bi, std::cmp::Reverse(bflag)))
    });
    let mut n_active = 0usize;
    let mut active = vec![false; n_ranges].into_boxed_slice();
    let mut combined = Vec::<usize>::with_capacity(n_ranges);
    for (val, i, starting) in bounds {
        if starting {
            if n_active == 0 {
                if let Some(last) = combined.last().copied()
                    && last == val
                {
                    // New range is starting exactly where the previous one
                    // stopped. So just ignore both and combine into one
                    // range.
                    combined.pop();
                } else {
                    combined.push(val);
                }
            }
            active[i] = true;
            n_active += 1;
        } else {
            let removed = std::mem::replace(&mut active[i], false);
            if removed {
                n_active -= 1;
                if n_active == 0 {
                    combined.push(val);
                }
            }
        }
    }
    (
        combined.into_boxed_slice(),
        nums.trim()
            .lines()
            .map(|num| num.parse::<usize>().expect("Cannot parse integer"))
            .collect(),
    )
}

fn solve(input: &str) -> (usize, usize) {
    let (ranges, nums) = parse_input(input);
    let part_1 = nums
        .iter()
        .filter(|n| match ranges.binary_search(n) {
            Ok(_) => true,
            Err(i) => i % 2 != 0,
        })
        .count();
    let part_2 = ranges
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| pair[1] + 1 - pair[0])
        .sum();
    (part_1, part_2)
}

fn t_part_1_and_2() {
    assert_eq!(solve(EXAMPLE), (3, 14));
    assert_eq!(solve(INPUT), (726, 354226555270043));
}

fn b_part_1_and_2() {
    std::hint::black_box(solve(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
3-5
10-14
16-20
12-18

1
5
8
11
17
32
";

const INPUT: &str = include_str!("../../../inputs/2025/day_5.txt");
