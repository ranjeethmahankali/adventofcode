/*!
--- Day 8: Treetop Tree House ---

The expedition comes across a peculiar patch of tall trees all planted carefully in a grid. The Elves explain that a
previous expedition planted these trees as a reforestation effort. Now, they're curious if this would be a good
location for a tree house.

First, determine whether there is enough tree cover here to keep a tree house hidden. To do this, you need to
count the number of trees that are visible from outside the grid when looking directly along a row or column.

The Elves have already launched a quadcopter to generate a map with the height of each tree (your puzzle
input). For example:

30373
25512
65332
33549
35390

Each tree is represented as a single digit whose value is its height, where 0 is the shortest and 9 is the tallest.

A tree is visible if all of the other trees between it and an edge of the grid are shorter than it. Only consider
trees in the same row or column; that is, only look up, down, left, or right from any given tree.

All of the trees around the edge of the grid are visible - since they are already on the edge, there are no trees to
block the view. In this example, that only leaves the interior nine trees to consider:

* The top-left 5 is visible from the left and top. (It isn't visible from the right or bottom since other trees of
 height 5 are in the way.)
* The top-middle 5 is visible from the top and right.
* The top-right 1 is not visible from any direction; for it to be visible, there would need to only be trees of
 height 0 between it and an edge.
* The left-middle 5 is visible, but only from the right.
* The center 3 is not visible from any direction; for it to be visible, there would need to be only trees of at most
 height 2 between it and an edge.
* The right-middle 3 is visible from the right.
* In the bottom row, the middle 5 is visible, but the 3 and 4 are not.

With 16 trees visible on the edge and another 5 visible in the
interior, a total of 21 trees are visible in this arrangement.

Consider your map; how many trees are visible from outside the grid?

--- Part Two ---

Content with the amount of tree cover available, the Elves just need to know the best spot to build their tree
house: they would like to be able to see a lot of trees.

To measure the viewing distance from a given tree, look up, down, left, and right from that tree; stop if you
reach an edge or at the first tree that is the same height or taller than the tree under consideration. (If a tree is
right on the edge, at least one of its viewing distances will be zero.)

The Elves don't care about distant trees taller than those found by the rules above; the proposed tree house has
large eaves to keep it dry, so they wouldn't be able to see higher than the tree house anyway.

In the example above, consider the middle 5 in the second row:

30373
25512
65332
33549
35390

* Looking up, its view is not blocked; it can see 1 tree (of height 3).
* Looking left, its view is blocked immediately; it can see only 1 tree (of height 5, right next to it).
* Looking right, its view is not blocked; it can see 2 trees.
* Looking down, its view is blocked eventually; it can see 2 trees (one of height 3, then the tree of height 5 that
 blocks its view).

A tree's scenic score is found by multiplying together its viewing distance in each of the four directions. For this
tree, this is 4 (found by multiplying 1 * 1 * 2 * 2).

However, you can do even better: consider the tree of height 5 in the middle of the fourth row:

30373
25512
65332
33549
35390

* Looking up, its view is blocked at 2 trees (by another tree with a height of 5).
* Looking left, its view is not blocked; it can see 2 trees.
* Looking down, its view is also not blocked; it can see 1 tree.
* Looking right, its view is blocked at 2 trees (by a massive tree of height 9).

This tree's scenic score is 8 (2 * 2 * 1 * 2); this is the ideal spot for the tree house.

Consider each tree on your map. What is the highest scenic score possible for any tree?

 */

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

struct Grid<T: Clone> {
    vals: Vec<T>,
    cols: usize,
}

impl<T: Clone> Grid<T> {
    fn from<I: Iterator<Item = T>>(iter: I, cols: usize) -> Grid<T> {
        Grid {
            vals: iter.collect(),
            cols,
        }
    }

    fn new(rows: usize, cols: usize, val: T) -> Grid<T> {
        Grid {
            vals: vec![val; rows * cols],
            cols,
        }
    }

    fn get(&self, row: usize, col: usize) -> Option<&T> {
        self.vals.get(row * self.cols + col)
    }

    fn set(&mut self, row: usize, col: usize, val: T) {
        self.vals[row * self.cols + col] = val;
    }

    fn dims(&self) -> (usize, usize) {
        (self.vals.len() / self.cols, self.cols)
    }
}

fn march<I: Iterator<Item = (usize, usize)>>(
    positer: I,
    grid: &Grid<i8>,
    visible: &mut Grid<bool>,
    is_row: bool,
) {
    let mut pmax: Option<i8> = None;
    let mut pcoord: Option<usize> = None;
    for (row, col) in positer {
        let coord = if is_row { row } else { col };
        if pcoord != Some(coord) {
            pcoord = Some(coord);
            pmax = None;
        }
        let h = grid.get(row, col).unwrap();
        if match pmax {
            Some(m) => {
                pmax = Some(i8::max(m, *h));
                *h > m
            }
            None => {
                pmax = Some(*h);
                true
            }
        } {
            visible.set(row, col, true);
        }
    }
}

fn part_1(input: &str) -> usize {
    let input = input.trim();
    let grid = Grid::from(
        input
            .lines()
            .map(|line| line.chars().map(|c| c.to_digit(10).unwrap() as i8))
            .flatten(),
        input.find('\n').unwrap(),
    );
    let (rows, cols) = grid.dims();
    let mut visible = Grid::<bool>::new(rows, cols, false);
    march(
        (0..rows).map(|r| (0..cols).map(move |c| (r, c))).flatten(),
        &grid,
        &mut visible,
        true,
    );
    march(
        (0..rows)
            .map(|r| (0..cols).rev().map(move |c| (r, c)))
            .flatten(),
        &grid,
        &mut visible,
        true,
    );
    march(
        (0..cols).map(|c| (0..rows).map(move |r| (r, c))).flatten(),
        &grid,
        &mut visible,
        false,
    );
    march(
        (0..cols)
            .map(|c| (0..rows).rev().map(move |r| (r, c)))
            .flatten(),
        &grid,
        &mut visible,
        false,
    );
    visible.vals.iter().filter(|&&v| v).count()
}

fn part_2(input: &str) -> usize {
    let input = input.trim();
    let grid = Grid::from(
        input
            .lines()
            .map(|line| line.chars().map(|c| c.to_digit(10).unwrap() as i8))
            .flatten(),
        input.find('\n').unwrap(),
    );
    let (rows, cols) = grid.dims();
    let rows = rows as i32;
    let cols = cols as i32;
    (0..rows)
        .map(|r| (0..cols).map(move |c| (r, c)))
        .flatten()
        .map(|(r, c)| {
            const STEPS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let htree = grid.get(r as usize, c as usize).unwrap();
            STEPS
                .iter()
                .map(|(sr, sc)| {
                    let (mut nr, mut nc) = (r + *sr, c + *sc);
                    if !(nr > -1 && nr < rows && nc > -1 && nc < cols) {
                        return 0;
                    }
                    let mut h = grid.get(nr as usize, nc as usize).unwrap();
                    let mut count = 0usize;
                    while nr > -1 && nr < rows && nc > -1 && nc < cols && h < htree {
                        count += 1;
                        h = grid.get(nr as usize, nc as usize).unwrap();
                        (nr, nc) = (nr + *sr, nc + *sc);
                    }
                    count
                })
                .product()
        })
        .max()
        .unwrap()
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 21);
    assert_eq!(part_1(INPUT), 1825);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 8);
    assert_eq!(part_2(INPUT), 235200);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
30373
25512
65332
33549
35390
";

const INPUT: &str = include_str!("../../../inputs/2022/day_8.txt");
