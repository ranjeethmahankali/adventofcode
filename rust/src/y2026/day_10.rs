/*!
--- Day 10: Icy Expanse ---

The train comes to rest alongside a large frozen lake. The thick layer of ice makes the lakebed an ideal location for harvesting time
crystals, which are absolutely critical for... actually, nobody seems to know what they're for. But you apparently need a lot of them.

The time crystals are harvested by groups of robots; to prevent interference, each group of robots is isolated from the others. Before time
crystals can be safely collected from a particular group of robots, all of the robots need to be simultaneously safe in specially-shielded
shelters.

Each robot's area is mildly labyrinthian; after hearing stories of your adventures on Neptune, the Elves have asked if you can help navigate
the robots to safety. They would like to minimize the amount of time that the delicate harvesting operations are disrupted.

Fortunately, the Elves already have a complete map of the region managed by each group of robots (your puzzle input). Regions are
separated by blank lines; each region consists of paths (.), crystals (#), robots (@), and shelters (S). (Robots are shown in their starting
position; each robot starts on a path tile.) For example:

###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################

As many times as you need to, you can send any single robot an instruction to move up, down, left, or right. For each region, you need to
determine the fewest instructions required to move all robots onto a shelter. Robots may only occupy paths or shelters; they will never
move onto crystals, as doing so would disrupt them. Two robots may not simultaneously occupy the same path or shelter.

Consider the first region in the above example:

###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

This region contains three robots and three shelters. The fewest instructions required to place all three robots in separate shelters is 28;
one way to do this is:

* The leftmost robot can move to a shelter in 8 instructions: DDDDRRRR
* The middle robot can move to a shelter in 8 instructions: RRRRDDDD
* The last robot can move to a shelter in 12 instructions: DDDDRRUURRDD

The second region contains four robots. The fewest instructions required to place all four robots in shelters is 36.

The third region contains three robots. The fewest instructions required to place all three robots in shelters is 48.

Due to issues with signal interference, the Elves need to know what you get if you multiply together the minimum instructions required for
each region. In this example, this product is 28 * 36 * 48 = 48384.

For each region, determine the minimum number of instructions required to move every robot in that region into its own shelter. What do
you get if you multiply these values together?

--- Part Two ---

Unfortunately, transmitting the instruction sequences you've proposed would generate too much interference and risk destabilizing the
time crystals.

There is an alternative that could reduce the amount of transmitted data, but it's experimental and harder to use: broadcast mode.

In broadcast mode, you can no longer send instructions to a single robot. Instead, you can only send an instruction to all robots in a group.
So, if you send a group an instruction to move right, every robot in the group will move right if it is able to do so (and will otherwise do
nothing).

For each group, you need to find the minimum number of instructions required so that every robot is in a shelter at the same time. Robots
don't all need to enter the shelter at the same time; robots can wait in shelters while other robots in the group finish their journey.
However, robots still follow instructions while in a shelter; if a robot is in a shelter but receives an instruction it can follow, it will leave the
shelter, and will need to be instructed to return to it.

Using broadcast mode, the group of robots in the first region of the above example can be moved into shelters after only 21 instructions.
One way to achieve this is via RRRRDLLLLDDDDRRUURRDD:

Initial state:
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 1 (right):
###################
#@#...#.@...#.@...#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 2 (right):
###################
#@#...#..@..#..@..#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 3 (right):
###################
#@#...#...@.#...@.#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 4 (right):
###################
#@#...#....@#....@#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 5 (down):
###################
#.#...#.....#....@#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 6 (left):
###################
#.#...#.....#...@.#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 7 (left):
###################
#.#...#.....#..@..#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 8 (left):
###################
#.#...#.....#.@...#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 9 (left):
###################
#.#...#.....#@....#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 10 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#@#####
#@..#.#.#.#@#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

After instruction 11 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#@#...#
#@#####.#.#@#.#.#.#
#....S#...#S#...#S#
###################

After instruction 12 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#@#.#.#
#@...S#...#@#...#S#
###################

After instruction 13 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#@...S#...#@#@..#S#
###################

After instruction 14 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#.@..S#...#@#.@.#S#
###################

After instruction 15 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#..@.S#...#@#..@#S#
###################

After instruction 16 (up):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#@#.#@#.#
#..@.S#...#S#...#S#
###################

After instruction 17 (up):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#@#.#@..#
#.#####.#.#.#.#.#.#
#..@.S#...#S#...#S#
###################

After instruction 18 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#@#.#.@.#
#.#####.#.#.#.#.#.#
#...@S#...#S#...#S#
###################

After instruction 19 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#@#.#..@#
#.#####.#.#.#.#.#.#
#....@#...#S#...#S#
###################

After instruction 20 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#@#.#.#@#
#....@#...#S#...#S#
###################

After instruction 21 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....@#...#@#...#@#
###################

In the second region of the example, the fewest instructions required to place all four robots in shelters is 16; one way to do this is by
broadcasting the instruction sequence DDRRRRDDLLDRDRRR.

In the third region of the example, the fewest instructions required to place all three robots in shelters is 34; one way to do this is by
broadcasting the instruction sequence RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD.

Using broadcast mode, for each region, determine the minimum number of instructions required to move every robot in that region into
its own shelter. What do you get if you multiply these values together?
 */

use crate::Case;
use std::collections::{BinaryHeap, HashMap, VecDeque, hash_map::Entry};

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

/// The trace_back_fn will be called with the position on the grid, as you walk the shortest path
/// from the shelter back to the start. It will include both the shelter (first call), and the start
/// (last call).
fn find_shelter<F: FnMut(usize)>(
    input: &[u8],
    cols: usize,
    rows: usize,
    start: usize,
    mut trace_back_fn: F,
) -> (usize, usize) {
    let mut open = BinaryHeap::<(std::cmp::Reverse<usize>, usize, usize)>::new();
    open.push((std::cmp::Reverse(0), start, usize::MAX));
    let mut best_so_far = vec![(usize::MAX, usize::MAX); input.len()].into_boxed_slice();
    best_so_far[start] = (0, usize::MAX);
    while let Some((std::cmp::Reverse(n_inst), pos, prev)) = open.pop() {
        if n_inst > best_so_far[pos].0 {
            // We already visited this position along a shorter path.
            continue;
        }
        best_so_far[pos] = (n_inst, prev);
        if input[pos] == b'S' {
            let mut i = pos;
            while i != usize::MAX {
                trace_back_fn(i);
                i = best_so_far[i].1;
            }
            return (pos, n_inst);
        }
        let (x, y) = (pos % (1 + cols), pos / (1 + cols));
        let next_inst_count = 1 + n_inst;
        if x < (cols - 1) {
            let next = pos + 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
        if x > 0 {
            let next = pos - 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
        if y < (rows - 1) {
            let next = pos + cols + 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
        if y > 0 {
            let next = pos - cols - 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
    }
    unreachable!("Failed to find the shortest path for each robot.");
}

fn part_1(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|input| {
            let input = input.trim();
            let cols = input.find("\n").expect("Cannot find newline");
            let rows = input.len() / (1 + cols);
            let input = input.as_bytes();
            input
                .iter()
                .enumerate()
                .filter_map(move |(i, c)| if *c == b'@' { Some(i) } else { None })
                .map(move |robot_pos| -> usize {
                    find_shelter(input, cols, rows, robot_pos, |_| {}).1
                })
                .sum::<usize>()
        })
        .product()
}

#[derive(Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

// fn debug_print_map(input: &[u8], init_pos: &[usize], pos: &[usize]) {
//     // DEBUG - print current state.
//     let mut out = input.to_vec().into_boxed_slice();
//     for p in init_pos.iter() {
//         out[*p] = b'.';
//     }
//     for p in pos.iter() {
//         out[*p] = b'@';
//     }
//     println!("\n{}\n", str::from_utf8(&out).unwrap());
// }

fn fast_march_heuristic(grid: &[u8], rows: usize, cols: usize, h: &mut [usize]) {
    debug_assert_eq!(grid.len(), h.len());
    h.fill(usize::MAX);
    let mut queue = VecDeque::from_iter(
        grid.iter()
            .enumerate()
            .filter_map(|(i, &c)| if c == b'S' { Some((i, 0)) } else { None }),
    );
    while let Some((pos, dist)) = queue.pop_front() {
        h[pos] = h[pos].min(dist);
        let next_dist = dist + 1;
        queue.extend(
            [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                .iter()
                .filter_map(|dir| {
                    let (x, y) = (pos % (1 + cols), pos / (1 + cols));
                    let next_pos = match dir {
                        Dir::Up if y < (rows - 1) => {
                            let next = pos + cols + 1;
                            if grid[next] != b'#' { next } else { pos }
                        }
                        Dir::Down if y > 0 => {
                            let next = pos - cols - 1;
                            if grid[next] != b'#' { next } else { pos }
                        }
                        Dir::Left if x > 0 => {
                            let next = pos - 1;
                            if grid[next] != b'#' { next } else { pos }
                        }
                        Dir::Right if x < (cols - 1) => {
                            let next = pos + 1;
                            if grid[next] != b'#' { next } else { pos }
                        }
                        _ => pos,
                    };
                    if next_pos != pos && h[next_pos] > next_dist {
                        Some((next_pos, next_dist))
                    } else {
                        None
                    }
                }),
        );
    }
}

fn part_2(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|input| -> usize {
            let input = input.trim();
            let cols = input.find("\n").expect("Cannot find newline");
            let rows = input.len() / (1 + cols);
            let input = input.as_bytes();
            let mut open = BinaryHeap::<(std::cmp::Reverse<usize>, usize, Box<[usize]>)>::new();
            let init_pos: Box<[usize]> = input
                .iter()
                .enumerate()
                .filter_map(|(pos, &tile)| if tile == b'@' { Some(pos) } else { None })
                .collect();
            let mut h_cost = vec![usize::MAX; input.len()].into_boxed_slice();
            fast_march_heuristic(input, rows, cols, &mut h_cost);
            open.push((
                std::cmp::Reverse(
                    init_pos
                        .iter()
                        .map(|p| h_cost[*p])
                        .max()
                        .expect("Cannot find the max h"),
                ),
                0,
                init_pos.clone(),
            ));
            let mut g_cost_map = HashMap::<Box<[usize]>, usize>::new();
            g_cost_map.insert(init_pos.clone(), 0);
            while let Some((std::cmp::Reverse(_h), g, pos)) = open.pop() {
                if pos.iter().all(|p| input[*p] == b'S') {
                    return g;
                }
                if match g_cost_map.entry(pos.clone()) {
                    Entry::Occupied(occupied) => g > *occupied.get(),
                    Entry::Vacant(_) => false,
                } {
                    continue;
                }
                let tentative_g = g + 1;
                open.extend(
                    [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                        .iter()
                        .filter_map(|dir| {
                            let mut next_h = 0;
                            let next_pos: Box<[usize]> = pos
                                .iter()
                                .map(|p| {
                                    let (x, y) = (p % (1 + cols), p / (1 + cols));
                                    let next_pos = match dir {
                                        Dir::Up if y < (rows - 1) => {
                                            let next = p + cols + 1;
                                            if input[next] != b'#' { next } else { *p }
                                        }
                                        Dir::Down if y > 0 => {
                                            let next = p - cols - 1;
                                            if input[next] != b'#' { next } else { *p }
                                        }
                                        Dir::Left if x > 0 => {
                                            let next = p - 1;
                                            if input[next] != b'#' { next } else { *p }
                                        }
                                        Dir::Right if x < (cols - 1) => {
                                            let next = p + 1;
                                            if input[next] != b'#' { next } else { *p }
                                        }
                                        _ => *p,
                                    };
                                    next_h = next_h.max(h_cost[next_pos]);
                                    next_pos
                                })
                                .collect();
                            if next_pos != pos
                                && match g_cost_map.entry(next_pos.clone()) {
                                    Entry::Occupied(mut occupied) => {
                                        if tentative_g < *occupied.get() {
                                            occupied.insert(tentative_g);
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                    Entry::Vacant(vacant) => {
                                        vacant.insert_entry(tentative_g);
                                        true
                                    }
                                }
                            {
                                Some((
                                    std::cmp::Reverse(next_h + tentative_g),
                                    tentative_g,
                                    next_pos,
                                ))
                            } else {
                                None
                            }
                        }),
                );
            }
            unreachable!("Cannot find solution.");
        })
        .product()
}

fn t_part_1() {
    assert_eq!(48384, part_1(EXAMPLE));
    assert_eq!(42378592256, part_1(INPUT)); // 3723886592 - was too low.
}

fn t_part_2() {
    assert_eq!(11424, part_2(EXAMPLE));
    assert_eq!(901710108, part_2(INPUT));
}

fn b_part_1() {
    part_1(std::hint::black_box(INPUT));
}

fn b_part_2() {
    part_2(std::hint::black_box(INPUT));
}

const EXAMPLE: &str = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

const INPUT: &str = include_str!("../../../inputs/2026/day_10.txt");
