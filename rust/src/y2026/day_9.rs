/*!
--- Day 9: Peaceful Parlor ---

The Elves don't actually need a shipment of anything from this ice cream parlor. They just wanted to stop for ice cream.

You all head inside and start to order when the staff there politely inform you that their soft serve machine is currently broken. Seeing the
look of dismay on the Elves' faces, you sigh and ask for a screwdriver.

The inside of the machine is a tangled mess of wires. You locate the mainboard and discover that something has damaged most of the
traces! The side with all the components seems fine, so you make a quick sketch of the damaged side (your puzzle input).

The mainboard uses an unusual design; everything is aligned to a grid. Each position on the grid contains one of the following tiles:

* # is an obstruction; no traces can pass through this tile.
* . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
* | is a vertical trace. It connects to the tiles above and below it.
* - is a horizontal trace. It connects to its left and right.
* The last four types of tiles are all corner-shaped traces:

 * F connects to the tile below it and the tile to the right.
 * 7 connects to the tile below it and the tile to the left.
 * L connects to the tile above it and the tile to the right.
 * J connects to the tile above it and the tile to the left.

Every tile on this side of the mainboard is supposed to be either an obstruction or a trace; you just need to figure out what the damaged
traces are supposed to be. Fortunately, if you can figure out the traces, the ice cream parlor has a PCB printer you can use to make a
replacement mainboard.

You aren't sure why, but on this side of the mainboard, traces always seem to connect in exactly two directions. (There are no T-shaped
junctions, for example.) With that knowledge, you should be able to work out what some of the damaged traces must be!

For example:

...#..
......
F...F.
L..7..
......
...#..

This mainboard has many damaged traces, but there are a few damaged traces that could only possibly be a single shape. For instance, the
top left corner must be an F shape, since there is no trace above it or to its left:

F..#..
......
F...F.
L..7..
......
...#..

Similarly, the damaged trace just left of the topmost obstruction must be a 7 shape, since it can't connect to anything above it, nor can it
connect to an obstruction:

F.7#..
......
F...F.
L..7..
......
...#..

Now, there is enough information to deduce the shape of the trace between those two: it must be a - shape, since there are already two
adjacent traces connecting to it:

F-7#..
......
F...F.
L..7..
......
...#..

Continuing in this way, deduce the shape of as many of the damaged traces as you can. In this example, you would end up with this:

F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ

The Elves are worried about how long the new mainboard will take to print. Each trace requires a different number of microseconds to
print:

* | takes 2 microseconds to print.
* - takes 3 microseconds to print.
* F takes 5 microseconds to print.
* 7 takes 7 microseconds to print.
* L takes 11 microseconds to print.
* J takes 13 microseconds to print.

However, these are only the base print times; to find the actual print time of a tile, you need to multiply the base print time by the tile's
position factor. The position factor starts at 1; it goes up by 1 for each tile between this tile and the top edge of the board, and it goes up by
1000 for each tile between this tile and the left edge of the board.

So, the print time of a tile in the top-left corner would be multiplied by a position factor of 1 (1 + 0 + 0), whereas the print time of a tile in
the bottom-right corner of a board which is 26 tiles tall and 3 tiles wide would be multiplied by a position factor of 2026 (1 + 25 + 2000). (If
that bottom-right tile were a J shape, it would take a total of 26338 microseconds (13 * 2026) to print that one trace.)

You can estimate how long the new mainboard will take to print by adding up the print time of all of the traces you know about so far.
(Don't add any time for obstructions or for damaged traces that you can't deduce the shape of.) In the above example, counting the
undamaged traces and the traces that you can deduce must be a specific shape, the total print time would be 290521 microseconds.

This tiny mainboard would take 50104 microseconds to print:

F-7
|#|
L-J

This larger mainboard has a lot of damaged traces:

..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........

After deducing the shapes of as many traces as possible, this resulting mainboard would take 1853455 microseconds to print:

F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J

Deduce the shapes of as many damaged traces as you can on the soft serve machine's mainboard. How many microseconds would it take to
print a partially-repaired mainboard with as many traces as you can deduce?

--- Part Two ---

It still isn't clear where the remaining damaged traces need to go, so you analyze the components on the other side of the mainboard.
After some careful scrutiny (and accidentally poking yourself at least once with a particularly sharp bit of wire), you determine that the
machine will only function if every trace on the board forms a single connected circuit.

You'll need to deduce the shape of every damaged trace on the board so that all of the traces form a single giant closed loop. Consider
again where the first example from above left off:

F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ

You can repair the rest of the damaged traces to make a single closed loop like this:

F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ

Printing the above mainboard would take 662985 microseconds.

The larger example mainboard from above can be repaired like this:

F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J

This larger mainboard would take 2663193 microseconds to print.

Figure out how to fully repair every damaged trace in the soft serve machine's mainboard. How many microseconds would it take to print?
*/

use std::{cell::RefCell, collections::VecDeque};

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1_and_2];

fn printing_time(cols: usize, grid: &[u8]) -> usize {
    grid.iter()
        .enumerate()
        .map(|(i, g)| {
            let (x, y) = (i % cols, i / cols);
            (1 + x * 1000 + y)
                * match g {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => 0,
                }
        })
        .sum()
}

#[derive(Debug)]
enum Choice {
    Yes,
    Maybe,
    No,
}
use Choice::*;

const DIR_LINKS: [[u8; 3]; 4] = [
    [b'-', b'7', b'J'],
    [b'|', b'7', b'F'],
    [b'F', b'L', b'-'],
    [b'L', b'|', b'J'],
];

#[inline(always)]
fn get_neighbors(rows: usize, cols: usize, grid: &[u8], i: usize, x: usize, y: usize) -> [u8; 4] {
    [
        if x < (cols - 1) { grid[i + 1] } else { b'#' },
        if y > 0 { grid[i - cols] } else { b'#' },
        if x > 0 { grid[i - 1] } else { b'#' },
        if y < (rows - 1) { grid[i + cols] } else { b'#' },
    ]
}

fn wave_function_collapse(
    rows: usize,
    cols: usize,
    grid: &mut [u8],
    indices: impl Iterator<Item = usize>,
    last_inesrted: Option<usize>,
) -> SolutionKind {
    #[derive(Default)]
    struct Buffers {
        queue: VecDeque<usize>,
        visited: Vec<bool>,
        modified: Vec<usize>,
    }
    thread_local! {
        static BUFFERS: RefCell<Buffers> = RefCell::new(Buffers::default());
    }
    BUFFERS.with_borrow_mut(
        |Buffers {
             queue,
             visited,
             modified,
         }| {
            modified.clear();
            if let Some(last) = last_inesrted {
                modified.push(last);
            }
            queue.clear();
            for i in indices {
                if grid[i] != b'.' {
                    continue;
                }
                queue.push_back(i);
                while let Some(i) = queue.pop_front() {
                    if grid[i] != b'.' {
                        continue;
                    }
                    let (x, y) = (i % cols, i / cols);
                    // Check all 4 directions to see if connection is possible.
                    grid[i] =
                        match get_connection_choices(get_neighbors(rows, cols, grid, i, x, y)) {
                            [Yes, Yes, Maybe | No, Maybe | No]
                            | [Maybe | Yes, Maybe | Yes, No, No] => b'L',
                            [Yes, Maybe | No, Yes, Maybe | No]
                            | [Maybe | Yes, No, Maybe | Yes, No] => b'-',
                            [Yes, Maybe | No, Maybe | No, Yes]
                            | [Maybe | Yes, No, No, Maybe | Yes] => b'F',
                            [Maybe | No, Yes, Yes, Maybe | No]
                            | [No, Maybe | Yes, Maybe | Yes, No] => b'J',
                            [Maybe | No, Yes, Maybe | No, Yes]
                            | [No, Maybe | Yes, No, Maybe | Yes] => b'|',
                            [Maybe | No, Maybe | No, Yes, Yes]
                            | [No, No, Maybe | Yes, Maybe | Yes] => b'7',
                            _ => continue,
                        };
                    modified.push(i);
                    if x < (cols - 1) && grid[i + 1] == b'.' {
                        queue.push_back(i + 1);
                    }
                    if y > 0 && grid[i - cols] == b'.' {
                        queue.push_back(i - cols);
                    }
                    if x > 0 && grid[i - 1] == b'.' {
                        queue.push_back(i - 1);
                    }
                    if y < (rows - 1) && grid[i + cols] == b'.' {
                        queue.push_back(i + cols);
                    }
                }
            }
            // Now classify the solution immediately. We do this here, so that we can reuse above buffers.
            visited.resize(grid.len(), false);
            classify_solution(cols, grid, visited, modified.iter().copied())
        },
    )
}

fn get_connection_choices(nbs: [u8; 4]) -> [Choice; 4] {
    [0, 1, 2, 3].map(|dir| {
        if DIR_LINKS[dir].contains(&nbs[dir]) {
            Yes
        } else if nbs[dir] == b'.' {
            Maybe
        } else {
            No
        }
    })
}

enum SolutionKind {
    Invalid,
    Partial,
    Full,
}

fn classify_solution(
    cols: usize,
    grid: &[u8],
    visited: &mut [bool],
    modified: impl Iterator<Item = usize>,
) -> SolutionKind {
    let mut open_chain_found = false;
    visited.fill(false);
    'outer: for start in modified {
        if visited[start] || grid[start] == b'.' || grid[start] == b'#' {
            continue;
        }
        // dbg!(start);
        let mut prev = start;
        visited[prev] = true;
        let mut pos = match grid[prev] {
            b'|' => prev + cols,
            b'-' => prev + 1,
            b'F' => prev + cols,
            b'7' => prev + cols,
            b'L' => prev + 1,
            b'J' => prev - 1,
            _ => continue,
        };
        loop {
            if pos == start {
                return if open_chain_found {
                    SolutionKind::Invalid
                } else if visited
                    .iter()
                    .enumerate()
                    .all(|(i, v)| grid[i] == b'#' || *v)
                {
                    SolutionKind::Full
                } else {
                    SolutionKind::Invalid
                };
            }
            visited[pos] = true;
            let cand = match grid[pos] {
                b'|' => [pos + cols, pos - cols],
                b'-' => [pos + 1, pos - 1],
                b'F' => [pos + cols, pos + 1],
                b'7' => [pos + cols, pos - 1],
                b'L' => [pos + 1, pos - cols],
                b'J' => [pos - 1, pos - cols],
                b'.' => {
                    open_chain_found = true;
                    continue 'outer;
                }
                _ => unreachable!("Invalid circuit"),
            };
            let choice = cand[0] == prev;
            prev = pos;
            pos = if choice { cand[1] } else { cand[0] };
        }
    }
    SolutionKind::Partial
}

fn solve(input: &str) -> (usize, usize) {
    let (rows, cols, grid) = input.trim().lines().fold(
        (0usize, 0usize, Vec::<u8>::with_capacity(input.len())),
        |(rows, mut cols, mut grid), line| {
            if cols == 0 {
                cols = line.len();
            }
            assert_eq!(cols, line.len());
            grid.extend_from_slice(line.as_bytes());
            (rows + 1, cols, grid)
        },
    );
    let mut grid = grid.into_boxed_slice();
    let indices = 0..grid.len();
    let solkind = wave_function_collapse(rows, cols, &mut grid, indices, None);
    let part_1 = printing_time(cols, &grid);
    let mut stack = Vec::<(Box<[u8]>, SolutionKind)>::new();
    stack.push((grid, solkind));
    let part_2 = loop {
        let (grid, kind) = match stack.pop() {
            Some(s) => s,
            None => unreachable!("Cannot find a solution"),
        };
        match kind {
            SolutionKind::Invalid => {} // Do nothing.
            SolutionKind::Partial => {
                // Generate new possiblities and push them onto the stack.
                let grid = &grid;
                stack.extend(
                    (0..grid.len())
                        .find(|i| grid[*i] == b'.')
                        .iter()
                        .flat_map(|i| {
                            let (x, y) = (i % cols, i / cols);
                            let choices =
                                get_connection_choices(get_neighbors(rows, cols, &grid, *i, x, y));
                            [
                                (b'|', [1, 3, 0, 2]),
                                (b'-', [0, 2, 1, 3]),
                                (b'F', [0, 3, 1, 2]),
                                (b'7', [2, 3, 0, 1]),
                                (b'L', [0, 1, 2, 3]),
                                (b'J', [1, 2, 0, 3]),
                            ]
                            .iter()
                            .filter_map(move |(cand, dirs)| match dirs.map(|d| &choices[d]) {
                                [Yes | Maybe, Yes | Maybe, Maybe | No, Maybe | No] => {
                                    let mut next_grid = grid.to_vec().into_boxed_slice();
                                    next_grid[*i] = *cand;
                                    let kind = wave_function_collapse(
                                        rows,
                                        cols,
                                        &mut next_grid,
                                        [
                                            if x < (cols - 1) { Some(i + 1) } else { None },
                                            if y > 0 { Some(i - cols) } else { None },
                                            if x > 0 { Some(i - 1) } else { None },
                                            if y < (rows - 1) { Some(i + cols) } else { None },
                                        ]
                                        .iter()
                                        .filter_map(|n| *n),
                                        Some(*i),
                                    );
                                    match kind {
                                        SolutionKind::Invalid => None,
                                        _ => Some((next_grid, kind)),
                                    }
                                }
                                _ => None,
                            })
                        }),
                );
            }
            SolutionKind::Full => break printing_time(cols, &grid),
        }
    };
    (part_1, part_2)
}

fn t_part_1_and_2() {
    assert_eq!(
        (290521, 662985), // 909269?
        solve(
            "
...#..
......
F...F.
L..7..
......
...#..
",
        )
    );
    assert_eq!(
        (1853455, 2663193),
        solve(
            "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
        )
    );
    assert_eq!((7972978718, 8699919838), solve(INPUT));
}

fn b_part_1_and_2() {
    solve(std::hint::black_box(INPUT));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_9.txt");
