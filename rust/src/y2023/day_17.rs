/*!
--- Day 17: Clumsy Crucible ---

The lava starts flowing rapidly once the Lava Production Facility is operational. As you leave, the reindeer offers
you a parachute, allowing you to quickly reach Gear Island.

As you descend, your bird's-eye view of Gear Island reveals why you had trouble finding anyone on your way up:
half of Gear Island is empty, but the half below you is a giant factory city!

You land near the gradually-filling pool of lava at the base of your new lavafall. Lavaducts will eventually carry
the lava throughout the city, but to make use of it immediately, Elves are loading it into large crucibles on
wheels.

The crucibles are top-heavy and pushed by hand. Unfortunately, the crucibles become very difficult to steer at
high speeds, and so it can be hard to go in a straight line for very long.

To get Desert Island the machine parts it needs as soon as possible, you'll need to find the best way to get the
crucible from the lava pool to the machine parts factory. To do this, you need to minimize heat loss while
choosing a route that doesn't require the crucible to go in a straight line for too long.

Fortunately, the Elves here have a map (your puzzle input) that uses traffic patterns, ambient temperature, and
hundreds of other parameters to calculate exactly how much heat loss can be expected for a crucible entering
any particular city block.

For example:

2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533

Each city block is marked by a single digit that represents the amount of heat loss if the crucible enters that
block. The starting point, the lava pool, is the top-left city block; the destination, the machine parts factory, is
the bottom-right city block. (Because you already start in the top-left block, you don't incur that block's heat
loss unless you leave that block and then return to it.)

Because it is difficult to keep the top-heavy crucible going in a straight line for very long, it can move at most
three blocks in a single direction before it must turn 90 degrees left or right. The crucible also can't reverse
direction; after entering each city block, it may only turn left, continue straight, or turn right.

One way to minimize heat loss is this path:

2>>34^>>>1323
32v>>>35v5623
32552456v>>54
3446585845v52
4546657867v>6
14385987984v4
44578769877v6
36378779796v>
465496798688v
456467998645v
12246868655<v
25465488877v5
43226746555v>

This path never moves more than three consecutive blocks in the same direction and incurs a heat loss of only
102.

Directing the crucible from the lava pool to the machine parts factory, but not moving more than three
consecutive blocks in the same direction, what is the least heat loss it can incur?

--- Part Two ---

The crucibles of lava simply aren't large enough to provide an adequate supply of lava to the machine parts
factory. Instead, the Elves are going to upgrade to ultra crucibles.

Ultra crucibles are even more difficult to steer than normal crucibles. Not only do they have trouble going in a
straight line, but they also have trouble turning!

Once an ultra crucible starts moving in a direction, it needs to move a minimum of four blocks in that direction
before it can turn (or even before it can stop at the end). However, it will eventually start to get wobbly: an ultra
crucible can move a maximum of ten consecutive blocks without turning.

In the above example, an ultra crucible could follow this path to minimize heat loss:

2>>>>>>>>1323
32154535v5623
32552456v4254
34465858v5452
45466578v>>>>
143859879845v
445787698776v
363787797965v
465496798688v
456467998645v
122468686556v
254654888773v
432267465553v

In the above example, an ultra crucible would incur the minimum possible heat loss of 94.

Here's another example:

111111111111
999999999991
999999999991
999999999991
999999999991

Sadly, an ultra crucible would need to take an unfortunate path like this one:

1>>>>>>>1111
9999999v9991
9999999v9991
9999999v9991
9999999v>>>>

This route causes the ultra crucible to incur the minimum possible heat loss of 71.

Directing the ultra crucible from the lava pool to the machine parts factory, what is the least heat loss it can
incur?
 */

use std::collections::BinaryHeap;

use itertools::Itertools;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn parse_grid(input: &str) -> (Vec<usize>, usize, usize) {
    let input = input.trim();
    let cols = input.find('\n').unwrap();
    let vals = input
        .lines()
        .flat_map(|l| l.chars().map(|c| c.to_digit(10).unwrap() as usize))
        .collect_vec();
    assert_eq!(vals.len() % cols, 0);
    let rows = vals.len() / cols;
    (vals, rows, cols)
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
enum Direction {
    North,
    East,
    South,
    West,
}
use Direction::*;

impl Direction {
    fn opposite(&self) -> Self {
        match self {
            North => South,
            East => West,
            South => North,
            West => East,
        }
    }

    fn index(&self) -> usize {
        match self {
            North => 0,
            East => 1,
            South => 2,
            West => 3,
        }
    }
}

#[derive(PartialEq, Eq)]
struct Node {
    pos: usize,
    dir: Option<Direction>,
    distance: usize,
    cost: usize,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.cost.partial_cmp(&self.cost)
    }
}

fn solve<const MIN: usize, const MAX: usize>(input: &str) -> usize {
    let (tiles, rows, cols) = parse_grid(input);
    let mut open = BinaryHeap::<Node>::new();
    let mut history = vec![(false, usize::MAX); tiles.len() * 4 * MAX];
    open.push(Node {
        pos: 0,
        dir: None,
        distance: 0,
        cost: 0,
    });
    while let Some(Node {
        pos,
        dir,
        distance,
        cost,
    }) = open.pop()
    {
        match dir {
            // Mark node as visited.
            Some(d) => history[pos * 4 * MAX + d.index() * MAX + distance].0 = true,
            None => {
                for d in 0..4 {
                    history[pos * 4 * MAX + d * MAX + distance].0 = true;
                }
            }
        };
        open.extend([North, East, South, West].iter().filter_map(|&d| {
            let (same_dir, opp_dir) = match dir {
                Some(pdir) => (pdir == d, pdir.opposite() == d),
                None => (true, false),
            };
            if (distance < MIN && !same_dir)
                    || (distance > MAX - 1 && same_dir) // constraints
                    || opp_dir // no backtracking.
                    || match d { // don't go outside grid.
                        North => pos < cols,
                        East => pos % cols == cols - 1,
                        South => pos / cols == rows - 1,
                        West => pos % cols == 0,
                    }
            {
                return None;
            }
            let npos = match d {
                North => pos - cols,
                East => pos + 1,
                South => pos + cols,
                West => pos - 1,
            };
            let ndist = 1 + if same_dir { distance } else { 0 };
            let nkey = npos * (4 * MAX) + d.index() * MAX + ndist;
            let ncost = cost + tiles[npos];
            let (visited, prevcost) = history[nkey];
            if visited || prevcost <= ncost {
                return None;
            }
            history[nkey].1 = ncost;
            Some(Node {
                pos: npos,
                dir: Some(d),
                distance: ndist,
                cost: ncost,
            })
        }));
    }
    // Get min cost of last tile.
    history[(tiles.len() - 1) * 4 * MAX..]
        .iter()
        .map(|(_visited, cost)| *cost)
        .min()
        .unwrap()
}

fn part_1(input: &str) -> usize {
    solve::<0, 3>(input)
}

fn part_2(input: &str) -> usize {
    solve::<4, 10>(input)
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 102);
    assert_eq!(part_1(INPUT), 638);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 94);
    assert_eq!(part_2(INPUT), 748);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533
";

const INPUT: &str = include_str!("../../../inputs/2023/day_17.txt");
