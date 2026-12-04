/*!
--- Day 3: Foggy Forest ---

The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest quality petrichor possible. The
best petrichor comes from natural forests, but the Elves are having trouble remembering whether this part of the forest is natural or
artificial.

The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them to sometimes appear in
predictable arrangements. Even if the forest has been left unattended for a while, these predictable arrangements can sometimes still be
detected.

That's where you come in. The Elves hand you a map of all of the trees in the area (your puzzle input).

The map is a grid where each position either contains a tree (#) or just ground (.). Your job is to count the number of times that four trees
occur exactly at the four corners of a grid-aligned square.

For example, each of these small maps contains one square:

#...#
.....
.....
.....
#...#
.#..#
.....
.....
.#..#
.....
.....
.....
.##..
.##..
.....
#.###
.##.#
##.##
.#.#.
.##.#

These maps each contain two squares:

#..#
.##.
.##.
#..#
#...#
.....
..#.#
.....
#.#.#
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
.##..
.##.#
.....
#.##.
..##.

This map contains 5 squares (four small and one large):

#.#.#
.....
#.#.#
.....
#.#.#

This map contains 30 squares:

#####
#####
#####
#####
#####

Analyze your map of all the trees in the area. How many squares does the map contain?

--- Part Two ---

As you're finishing your analysis, one of the Elves points out that the local afforestation protocols don't actually require that the trees be
planted in a grid-aligned way. The resulting squares might be rotated!

Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, these maps each contain one
square:

#...#
.....
.....
.....
#...#
.#...
....#
.....
#....
...#.
..#..
.....
#...#
.....
..#..
....#..
.......
#......
.......
......#
.......
..#....

These maps each contain 6 squares (four small squares, a medium square, and a large square):

#..#..#
.......
.......
#..#..#
.......
ff.......
#..#..#
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..

This map contains 5 squares:

#.###
.##.#
##.##
.#.#.
.##.#

This map contains 196 squares:

#######
#######
#######
#######
#######
#######
#######

Analyze your map again. Allowing for rotated squares, how many squares does the map contain?

*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str) -> usize {
    let (flags, rows, cols) = {
        let rows = input.trim().lines().count();
        let mut lines = input.trim().lines();
        let first_line = lines.next().expect("Cannot read first line");
        let cols = first_line.as_bytes().len();
        let mut flags = first_line.bytes().map(|c| c == b'#').collect::<Vec<_>>();
        flags.extend(lines.flat_map(|line| line.bytes().map(|c| c == b'#')));
        (flags.into_boxed_slice(), rows, cols)
    };
    flags
        .iter()
        .enumerate()
        .filter(|(_i, f)| **f)
        .map(|(pos, _flag)| {
            let (x, y) = (pos % cols, pos / cols);
            let n = (cols - x).min(rows - y);
            (1..n)
                .filter(|i| flags[pos + i] && flags[pos + i * cols] && flags[pos + i * cols + i])
                .count()
        })
        .sum()
}

fn part_2(input: &str) -> usize {
    let (trees, flags, cols, rows) = input.trim().lines().enumerate().fold(
        (
            Vec::<(isize, isize)>::new(),
            Vec::<bool>::with_capacity(input.len()),
            0usize,
            0usize,
        ),
        |(mut trees, mut flags, mut cols, rows), (y, line)| {
            let old = std::mem::replace(&mut cols, line.len());
            assert!(old == 0 || old == cols);
            for (x, c) in line.bytes().enumerate() {
                if c == b'#' {
                    trees.push((x as isize, y as isize));
                    flags.push(true);
                } else {
                    flags.push(false);
                }
            }
            (trees, flags, cols, rows + 1)
        },
    );
    trees
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let ymax = y + (rows as isize - y).min(*x) + 1;
            trees[(i + 1)..]
                .iter()
                .take_while(move |(_cx, cy)| *cy < ymax)
                .filter(|(cx, cy)| -> bool {
                    let (dx, dy) = (y - cy, cx - x);
                    cx > x
                        && cy >= y
                        && [(x + dx, y + dy), (cx + dx, cy + dy)]
                            .iter()
                            .all(|(xx, yy)| {
                                *xx >= 0
                                    && (*xx as usize) < cols
                                    && *yy >= 0
                                    && (*yy as usize) < rows
                                    && flags[*yy as usize * cols + *xx as usize]
                            })
                })
                .count()
        })
        .sum()
}

fn t_part_1() {
    assert_eq!(
        1,
        part_1(
            "
#...#
.....
.....
.....
#...#
"
        )
    );
    assert_eq!(
        1,
        part_1(
            "
.#..#
.....
.....
.#..#
.....
"
        )
    );
    assert_eq!(
        1,
        part_1(
            "
.....
.....
.##..
.##..
.....
"
        )
    );
    assert_eq!(
        1,
        part_1(
            "
#.###
.##.#
##.##
.#.#.
.##.#
"
        )
    );
    assert_eq!(
        2,
        part_1(
            "
#..#
.##.
.##.
#..#
"
        )
    );
    assert_eq!(
        2,
        part_1(
            "
#...#
.....
..#.#
.....
#.#.#
"
        )
    );
    assert_eq!(
        2,
        part_1(
            "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
        )
    );
    assert_eq!(
        2,
        part_1(
            "
.##..
.##.#
.....
#.##.
..##.
"
        )
    );
    assert_eq!(
        5,
        part_1(
            "
#.#.#
.....
#.#.#
.....
#.#.#
"
        )
    );
    assert_eq!(
        30,
        part_1(
            "
#####
#####
#####
#####
#####
"
        )
    );
    assert_eq!(part_1(INPUT), 340);
}

fn t_part_2() {
    assert_eq!(
        1,
        part_2(
            "
#...#
.....
.....
.....
#...#
"
        )
    );
    assert_eq!(
        1,
        part_2(
            "
.#...
....#
.....
#....
...#.
"
        )
    );
    assert_eq!(
        1,
        part_2(
            "
..#..
.....
#...#
.....
..#..
"
        )
    );
    assert_eq!(
        1,
        part_2(
            "
....#..
.......
#......
.......
......#
.......
..#....
"
        )
    );
    assert_eq!(
        6,
        part_2(
            "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
        )
    );
    assert_eq!(
        6,
        part_2(
            "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
        )
    );
    assert_eq!(
        5,
        part_2(
            "
#.###
.##.#
##.##
.#.#.
.##.#
"
        )
    );
    assert_eq!(
        196,
        part_2(
            "
#######
#######
#######
#######
#######
#######
#######
"
        )
    );
    assert_eq!(part_2(INPUT), 1353);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_3.txt");
