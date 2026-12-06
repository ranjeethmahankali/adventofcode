/*!
--- Day 6: Obscured Airfield ---

Visibility from the storms is so bad that you don't even notice the towering control tower until you're almost right next to it. Although
there haven't been any planes in or out recently, an entire delivery of pixie dust is still here from one of the last planes that made it in.
Since it's not a very safe substance to handle, the Elves shoo you away while they transfer it to the train.

Because no planes are flying, the airfield staff are taking this opportunity to install a completely new airfield lighting system. The lighting
system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.

There's just one problem: the lighting system is currently all tangled up, and the Elves are having trouble untangling it. Fortunately, it
comes with an instruction manual (your puzzle input) which describes which lights are connected to which other lights.

For example, suppose you had the following instruction manual:

7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3

Each line of text contains the ID of a light, a dash, and then a comma-separated list of other light IDs that the first light is connected to.
So, the line 7-8 means "light 7 is connected to light 8", while the line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2"
(but says nothing about whether lights 7, 6, or 2 are connected with each other). Connections aren't directional; 1-2 means the same thing
as 2-1.

Visually, the above example unfolds into the following shape:

4--9--2
|  |  |
1--6--5
|  |  |
3--8--7

To begin, the Elves would like to know the ID of the light which is exactly in the middle of the grid. In the above example, the ID of the light
in the middle of the grid is 6.

Analyze the wire connections described in the instruction manual. What is the ID of the light which is exactly in the middle of the grid?

--- Part Two ---

Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance
apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the
correct orientation for the grid!

Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting
the lights with IDs 1, 2, and 3 at specific coordinates:

* The light with ID 1 goes at coordinates 47,30.
* The light with ID 2 goes at coordinates 29,59.
* The light with ID 3 goes at coordinates 56,35.

After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly
oriented.

In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID
3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and
3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list
above.)

Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?
*/

use std::collections::{HashMap, VecDeque};

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1];
pub const BENCHES: &[Case] = cases![b_part_1];

#[inline(always)]
fn ensure_length<T: Clone>(v: &mut Vec<T>, a: usize, b: usize, default: T) {
    let n = a.max(b) + 1;
    if v.len() < n {
        v.resize(n, default);
    }
}

fn part_1(input: &str) -> usize {
    // Parse the strings into integers.
    let (counts, links) = input.trim().lines().fold(
        (Vec::<usize>::new(), Vec::<[usize; 4]>::new()),
        |(mut counts, mut links), line| {
            let mut nums = line
                .split(&['-', ','])
                .map(|n| n.parse::<usize>().expect("Cannot parse integer") - 1); // Subtract because ids start from 1.
            let first = nums.next().unwrap();
            for n in nums {
                ensure_length(&mut counts, first, n, 0);
                ensure_length(&mut links, first, n, [usize::MAX; 4]);
                links[first][counts[first]] = n;
                counts[first] += 1;
                links[n][counts[n]] = first;
                counts[n] += 1;
            }
            (counts, links)
        },
    );
    let mut depths = vec![usize::MAX; counts.len()];
    // Push all edges onto the queue.
    let mut queue = VecDeque::<(usize, usize)>::from_iter(
        counts
            .iter()
            .enumerate()
            .filter_map(|(i, n)| if *n < 4 { Some((i, 0)) } else { None }),
    );
    while let Some((n, depth)) = queue.pop_front() {
        if depth < depths[n] {
            depths[n] = depth;
            queue.extend(links[n][..counts[n]].iter().map(|l| (*l, depth + 1)));
        }
    }
    1 + depths
        .iter()
        .enumerate()
        .max_by_key(|(_i, d)| **d)
        .expect("Cannot find the max of this list")
        .0
}

fn t_part_1() {
    assert_eq!(
        6,
        part_1(
            "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
        )
    );
    assert_eq!(part_1(INPUT), 625);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_6.txt");
