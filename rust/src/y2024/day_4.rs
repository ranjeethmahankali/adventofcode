/*!
--- Day 4: Ceres Search ---

"Looks like the Chief's not here. Next!" One of The Historians pulls out a device and pushes the only button
on it. After a brief flash, you recognize the interior of the Ceres monitoring station!

As the search for the Chief continues, a small Elf who lives on the station tugs on your shirt; she'd like to
know if you could help her with her word search (your puzzle input). She only has to find one word: XMAS.

This word search allows words to be horizontal, vertical, diagonal, written backwards, or even overlapping
other words. It's a little unusual, though, as you don't merely need to find one instance of XMAS - you need
to find all of them. Here are a few ways XMAS might appear, where irrelevant characters have been replaced
with .:

..X...
.SAMX.
.A..A.
XMAS.S
.X....

The actual word search will be full of letters instead. For example:

MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX

In this word search, XMAS occurs a total of 18 times; here's the same word search again, but where letters
not involved in any XMAS have been replaced with .:

....XXMAS.
.SAMXMS...
...S..A...
..A.A.MS.X
XMASAMX.MM
X.....XA.A
S.S.S.S.SS
.A.A.A.A.A
..M.M.M.MM
.X.X.XMASX

Take a look at the little Elf's word search. How many times does XMAS appear?

Your puzzle answer was 2500.

--- Part Two ---

The Elf looks quizzically at you. Did you misunderstand the assignment?

Looking for the instructions, you flip over the word search to find that this isn't actually an XMAS puzzle; it's
an X-MAS puzzle in which you're supposed to find two MAS in the shape of an X. One way to achieve that is like
this:

M.S
.A.
M.S

Irrelevant characters have again been replaced with . in the above diagram. Within the X, each MAS can be
written forwards or backwards.

Here's the same example from before, but this time all of the X-MASes have been kept instead:

.M.S......
..A..MSMS.
.M.S.MAA..
..A.ASMSM.
.M.S.M....
..........
S.S.S.S.S.
.A.A.A.A..
M.M.M.M.M.
..........

In this example, an X-MAS appears 9 times.

Flip the word search from the instructions back over to the word search side and try again. How many
times does an X-MAS appear?
*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn parse_grid(input: &str) -> (usize, usize, Vec<u8>) {
    input
        .trim()
        .lines()
        .fold(
            None,
            |grid: Option<(usize, usize, Vec<u8>)>, line| match grid {
                Some((rows, prev_cols, mut grid)) => {
                    assert_eq!(
                        line.len(),
                        prev_cols,
                        "Expecting the text to be laid out in a grid"
                    );
                    grid.extend_from_slice(line.as_bytes());
                    Some((1 + rows, prev_cols, grid))
                }
                None => Some((1, line.len(), line.bytes().collect())),
            },
        )
        .expect("Cannot parse grid")
}

fn part_1(input: &str) -> usize {
    let (rows, cols, grid) = parse_grid(input);
    assert_eq!(grid.len() % cols, 0);
    (0..grid.len())
        .map(|pos| {
            [
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
            ]
            .iter()
            .filter(|(xoff, yoff)| {
                b"XMAS"
                    .iter()
                    .fold(
                        (true, (pos % cols) as isize, (pos / cols) as isize),
                        |(found, x, y), letter| {
                            (
                                found
                                    && x > -1
                                    && y > -1
                                    && (x as usize) < cols
                                    && (y as usize) < rows
                                    && *letter == grid[(y as usize) * cols + (x as usize)],
                                x + xoff,
                                y + yoff,
                            )
                        },
                    )
                    .0
            })
            .count()
        })
        .sum()
}

fn part_2(input: &str) -> usize {
    let (rows, cols, grid) = parse_grid(input);
    (1..(cols - 1))
        .map(|x| {
            (1..(rows - 1))
                .filter(|y| {
                    let pos = y * cols + x;
                    grid[pos] == b'A'
                        && ((grid[pos - cols - 1] == b'M' && grid[pos + cols + 1] == b'S')
                            || (grid[pos - cols - 1] == b'S' && grid[pos + cols + 1] == b'M'))
                        && ((grid[pos - cols + 1] == b'M' && grid[pos + cols - 1] == b'S')
                            || (grid[pos - cols + 1] == b'S' && grid[pos + cols - 1] == b'M'))
                })
                .count()
        })
        .sum()
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 18);
    assert_eq!(part_1(INPUT), 2500);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 9);
    assert_eq!(part_2(INPUT), 1933);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX
";

const INPUT: &str = include_str!("../../../inputs/2024/day_4.txt");
