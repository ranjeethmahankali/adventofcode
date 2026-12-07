/*!
--- Day 11: Cosmic Expansion ---

You continue following signs for "Hot Springs" and eventually come across an observatory. The Elf within turns
out to be a researcher studying cosmic expansion using the giant telescope here.

He doesn't know anything about the missing machine parts; he's only visiting for this research project.
However, he confirms that the hot springs are the next-closest area likely to have people; he'll even take you
straight there once he's done with today's observation analysis.

Maybe you can help him with the analysis to speed things up?

The researcher has collected a bunch of data and compiled the data into a single giant image (your puzzle
input). The image includes empty space (.) and galaxies (#). For example:

...#......
.......#..
#.........
..........
......#...
.#........
.........#
..........
.......#..
#...#.....

The researcher is trying to figure out the sum of the lengths of the shortest path between every pair of
galaxies. However, there's a catch: the universe expanded in the time it took the light from those galaxies to
reach the observatory.

Due to something involving gravitational effects, only some space expands. In fact, the result is that any rows or
columns that contain no galaxies should all actually be twice as big.

In the above example, three columns and two rows contain no galaxies:

   v  v  v
 ...#......
 .......#..
 #.........
>..........<
> ......#...
> .#........
> .........#
>..........<
> .......#..
> #...#.....
> ^  ^  ^

These rows and columns need to be twice as big; the result of cosmic expansion therefore looks like this:

....#........
.........#...
#............
.............
.............
........#....
.#...........
............#
.............
.............
.........#...
#....#.......

Equipped with this expanded universe, the shortest path between every pair of galaxies can be found. It can
help to assign every galaxy a unique number:

....1........
.........2...
3............
.............
.............
........4....
.5...........
............6
.............
.............
.........7...
8....9.......

In these 9 galaxies, there are 36 pairs. Only count each pair once; order within the pair doesn't matter. For each
pair, find any shortest path between the two galaxies using only steps that move up, down, left, or right exactly
one . or # at a time. (The shortest path between two galaxies is allowed to pass through another galaxy.)

For example, here is one of the shortest paths between galaxies 5 and 9:

....1........
.........2...
3............
.............
.............
........4....
.5...........
.##.........6
..##.........
...##........
....##...7...
8....9.......

This path has length 9 because it takes a minimum of nine steps to get from galaxy 5 to galaxy 9 (the eight
locations marked # plus the step onto galaxy 9 itself). Here are some other example shortest path lengths:

* Between galaxy 1 and galaxy 7: 15
* Between galaxy 3 and galaxy 6: 17
* Between galaxy 8 and galaxy 9: 5

In this example, after expanding the universe, the sum of the shortest path between all 36 pairs of galaxies is
374.

Expand the universe, then find the length of the shortest path between every pair of galaxies. What is the sum
of these lengths?

--- Part Two ---

The galaxies are much older (and thus much farther apart) than the researcher initially estimated.

Now, instead of the expansion you did before, make each empty row or column one million times larger. That is,
each empty row should be replaced with 1000000 empty rows, and each empty column should be replaced with
1000000 empty columns.

(In the example above, if each empty row or column were merely 10 times larger, the sum of the shortest paths
between every pair of galaxies would be 1030. If each empty row or column were merely 100 times larger, the sum
of the shortest paths between every pair of galaxies would be 8410. However, your universe will need to expand
far beyond these values.)

Starting with the same initial image, expand the universe according to these new rules, then find the length of
the shortest path between every pair of galaxies. What is the sum of these lengths?
 */

use itertools::Itertools;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn get_dist_sum(input: &str, expansion: usize) -> usize {
    let input = input.trim();
    let cols = input.find('\n').unwrap();
    let grid = input
        .as_bytes()
        .iter()
        .filter_map(|&c| if c != b'\n' { Some(c) } else { None })
        .collect_vec();
    let rows = grid.len() / cols;
    assert_eq!(grid.len() % cols, 0);
    let galaxies = grid
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            if *c == b'#' {
                Some((i / cols, i % cols))
            } else {
                None
            }
        })
        .collect_vec();
    let heights = (0..rows)
        .map(|row| {
            if grid[(row * cols)..(row * cols + cols)]
                .iter()
                .all(|c| *c == b'.')
            {
                expansion
            } else {
                1
            }
        })
        .collect_vec();
    let widths = (0..cols)
        .map(|ci| {
            if (0..rows).map(|ri| ri * cols + ci).all(|i| grid[i] == b'.') {
                expansion
            } else {
                1
            }
        })
        .collect_vec();
    (0..galaxies.len())
        .map(|i| {
            let (ri, ci) = galaxies[i];
            ((i + 1)..galaxies.len())
                .map(|j| {
                    let (rj, cj) = galaxies[j];
                    (ri..rj).map(|r| heights[r]).sum::<usize>()
                        + (usize::min(ci, cj)..usize::max(ci, cj))
                            .map(|r| widths[r])
                            .sum::<usize>()
                })
                .sum::<usize>()
        })
        .sum()
}

fn part_1(input: &str) -> usize {
    get_dist_sum(input, 2)
}

fn part_2(input: &str, expansion: usize) -> usize {
    get_dist_sum(input, expansion)
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 374);
    assert_eq!(part_1(INPUT), 10494813);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE, 10), 1030);
    assert_eq!(part_2(EXAMPLE, 100), 8410);
    assert_eq!(part_2(INPUT, 1_000_000), 840988812853);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT), 1_000_000));
}

const EXAMPLE: &str = "
...#......
.......#..
#.........
..........
......#...
.#........
.........#
..........
.......#..
#...#.....
";

const INPUT: &str = include_str!("../../../inputs/2023/day_11.txt");
