/*!
--- Day 4: Printing Department ---

You ride the escalator down to the printing department. They're clearly getting ready for Christmas; they have
lots of large rolls of paper everywhere, and there's even a massive printer in the corner (to handle the really big
print jobs).

Decorating here will be easy: they can make their own decorations. What you really need is a way to get further
into the North Pole base while the elevators are offline.

"Actually, maybe we can help with that," one of the Elves replies when you ask for help. "We're pretty sure
there's a cafeteria on the other side of the back wall. If we could break through the wall, you'd be able to keep
moving. It's too bad all of our forklifts are so busy moving those big rolls of paper around."

If you can optimize the work the forklifts are doing, maybe they would have time to spare to break through the
wall.

The rolls of paper (@) are arranged on a large grid; the Elves even have a helpful diagram (your puzzle input)
indicating where everything is located.

For example:

..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.

The forklifts can only access a roll of paper if there are fewer than four rolls of paper in the eight adjacent
positions. If you can figure out which rolls of paper the forklifts can access, they'll spend less time looking and
more time breaking down the wall to the cafeteria.

In this example, there are 13 rolls of paper that can be accessed by a forklift (marked with x):

..xx.xx@x.
x@@.@.@.@@
@@@@@.x.@@
@.@@@@..@.
x@.@@@@.@x
.@@@@@@@.@
.@.@.@.@@@
x.@@@.@@@@
.@@@@@@@@.
x.x.@@@.x.

Consider your complete diagram of the paper roll locations. How many rolls of paper can be accessed by a
forklift?

--- Part Two ---

Now, the Elves just need help accessing as much of the paper as they can.

Once a roll of paper can be accessed by a forklift, it can be removed. Once a roll of paper is removed, the
forklifts might be able to access more rolls of paper, which they might also be able to remove. How many total
rolls of paper could the Elves remove if they keep repeating this process?

Starting with the same example as above, here is one way you could remove as many rolls of paper as possible,
using highlighted @ to indicate that a roll of paper is about to be removed, and using x to indicate that a roll of
paper was just removed:

Initial state:
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.

Remove 13 rolls of paper:
..xx.xx@x.
x@@.@.@.@@
@@@@@.x.@@
@.@@@@..@.
x@.@@@@.@x
.@@@@@@@.@
.@.@.@.@@@
x.@@@.@@@@
.@@@@@@@@.
x.x.@@@.x.

Remove 12 rolls of paper:
.......x..
.@@.x.x.@x
x@@@@...@@
x.@@@@..x.
.@.@@@@.x.
.x@@@@@@.x
.x.@.@.@@@
..@@@.@@@@
.x@@@@@@@.
....@@@...

Remove 7 rolls of paper:
..........
.x@.....x.
.@@@@...xx
..@@@@....
.x.@@@@...
..@@@@@@..
...@.@.@@x
..@@@.@@@@
..x@@@@@@.
....@@@...

Remove 5 rolls of paper:
..........
..x.......
.x@@@.....
..@@@@....
...@@@@...
..x@@@@@..
...@.@.@@.
..x@@.@@@x
...@@@@@@.
....@@@...

Remove 2 rolls of paper:
..........
..........
..x@@.....
..@@@@....
...@@@@...
...@@@@@..
...@.@.@@.
...@@.@@@.
...@@@@@x.
....@@@...

Remove 1 roll of paper:
..........
..........
...@@.....
..x@@@....
...@@@@...
...@@@@@..
...@.@.@@.
...@@.@@@.
...@@@@@..
....@@@...

Remove 1 roll of paper:
..........
..........
...x@.....
...@@@....
...@@@@...
...@@@@@..
...@.@.@@.
...@@.@@@.
...@@@@@..
....@@@...

Remove 1 roll of paper:
..........
..........
....x.....
...@@@....
...@@@@...
...@@@@@..
...@.@.@@.
...@@.@@@.
...@@@@@..
....@@@...

Remove 1 roll of paper:
..........
..........
..........
...x@@....
...@@@@...
...@@@@@..
...@.@.@@.
...@@.@@@.
...@@@@@..
....@@@...

Stop once no more rolls of paper are accessible by a forklift. In this example, a total of 43 rolls of paper can be
removed.

Start with your original diagram. How many rolls of paper in total can be removed by the Elves and their
forklifts?
*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn neighbors(pos: usize, (n_rows, n_cols): (usize, usize)) -> impl Iterator<Item = usize> {
    let (row, col) = (pos / n_cols, pos % n_cols);
    let (has_top, has_bottom, has_left, has_right) =
        (row > 0, row + 1 < n_rows, col > 0, col + 1 < n_cols);
    [
        (
            has_top && has_left,
            pos.wrapping_sub(n_cols).wrapping_sub(1),
        ),
        (has_top, pos.wrapping_sub(n_cols)),
        (
            has_top && has_right,
            pos.wrapping_sub(n_cols).wrapping_add(1),
        ),
        (has_left, pos.wrapping_sub(1)),
        (has_right, pos.wrapping_add(1)),
        (
            has_bottom && has_left,
            pos.wrapping_add(n_cols).wrapping_sub(1),
        ),
        (has_bottom, pos.wrapping_add(n_cols)),
        (
            has_bottom && has_right,
            pos.wrapping_add(n_cols).wrapping_add(1),
        ),
    ]
    .into_iter()
    .filter_map(|(flag, nb)| if flag { Some(nb) } else { None })
}

fn part_1(input: &str) -> usize {
    let cols = input
        .trim()
        .lines()
        .next()
        .expect("Cannot retrieve first line")
        .len();
    let grid: Vec<_> = input
        .trim()
        .lines()
        .flat_map(|line| line.trim().as_bytes().iter().map(|c| *c == b'@'))
        .collect();
    let rows = grid.len() / cols;
    assert_eq!(rows * cols, grid.len());
    grid.iter()
        .enumerate()
        .filter(|&(i, val)| *val && neighbors(i, (rows, cols)).filter(|n| grid[*n]).count() < 4)
        .count()
}

fn part_2(input: &str) -> usize {
    let cols = input
        .trim()
        .lines()
        .next()
        .expect("Cannot retrieve first line")
        .len();
    let mut grid: Vec<_> = input
        .trim()
        .lines()
        .flat_map(|line| line.trim().as_bytes().iter().map(|c| *c == b'@'))
        .collect();
    let rows = grid.len() / cols;
    assert_eq!(rows * cols, grid.len());
    let mut total = 0usize;
    let mut to_remove: Vec<usize> = Default::default();
    loop {
        to_remove.extend(
            grid.iter()
                .enumerate()
                .filter(|&(i, val)| {
                    *val && neighbors(i, (rows, cols)).filter(|n| grid[*n]).count() < 4
                })
                .map(|(i, _)| i),
        );
        if to_remove.is_empty() {
            break;
        }
        total += to_remove.len();
        for i in to_remove.drain(..) {
            grid[i] = false;
        }
    }
    total
}

fn t_part_1_and_2() {
    assert_eq!(part_1(EXAMPLE), 13);
    assert_eq!(part_1(INPUT), 1428);
    assert_eq!(part_2(EXAMPLE), 43);
    assert_eq!(part_2(INPUT), 8936);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

const INPUT: &str = include_str!("../../../inputs/2025/day_4.txt");
