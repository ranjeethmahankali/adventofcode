/*!
--- Day 9: Movie Theater ---

You slide down the firepole in the corner of the playground and land in the North Pole base movie theater!

The movie theater has a big tile floor with an interesting pattern. Elves here are redecorating the theater by switching
out some of the square tiles in the big grid they form. Some of the tiles are red; the Elves would like to find the largest
rectangle that uses red tiles for two of its opposite corners. They even have a list of where the red tiles are located in
the grid (your puzzle input).

For example:

7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3

Showing red tiles as # and other tiles as ., the above arrangement of red tiles would look like this:

..............
.......#...#..
..............
..#....#......
..............
..#......#....
..............
.........#.#..
..............

You can choose any two red tiles as the opposite corners of your rectangle; your goal is to find the largest rectangle
possible.

For example, you could make a rectangle (shown as O) with an area of 24 between 2,5 and 9,7:

..............
.......#...#..
..............
..#....#......
..............
..OOOOOOOO....
..OOOOOOOO....
..OOOOOOOO.#..
..............

Or, you could make a rectangle with area 35 between 7,1 and 11,7:

..............
.......OOOOO..
.......OOOOO..
..#....OOOOO..
.......OOOOO..
..#....OOOOO..
.......OOOOO..
.......OOOOO..
..............

You could even make a thin rectangle with an area of only 6 between 7,3 and 2,3:

..............
.......#...#..
..............
..OOOOOO......
..............
..#......#....
..............
.........#.#..
..............

Ultimately, the largest rectangle you can make in this example has area 50. One way to do this is between 2,5 and 11,1:

..............
..OOOOOOOOOO..
..OOOOOOOOOO..
..OOOOOOOOOO..
..OOOOOOOOOO..
..OOOOOOOOOO..
..............
.........#.#..
..............

Using two red tiles as opposite corners, what is the largest area of any rectangle you can make?

--- Part Two ---

The Elves just remembered: they can only switch out tiles that are red or green. So, your rectangle can only include red
or green tiles.

In your list, every red tile is connected to the red tile before and after it by a straight line of green tiles. The list wraps,
so the first red tile is also connected to the last red tile. Tiles that are adjacent in your list will always be on either the
same row or the same column.

Using the same example as before, the tiles marked X would be green:

..............
.......#XXX#..
.......X...X..
..#XXXX#...X..
..X........X..
..#XXXXXX#.X..
.........X.X..
.........#X#..
..............

In addition, all of the tiles inside this loop of red and green tiles are also green. So, in this example, these are the green
tiles:

..............
.......#XXX#..
.......XXXXX..
..#XXXX#XXXX..
..XXXXXXXXXX..
..#XXXXXX#XX..
.........XXX..
.........#X#..
..............

The remaining tiles are never red nor green.

The rectangle you choose still must have red tiles in opposite corners, but any other tiles it includes must now be red
or green. This significantly limits your options.

For example, you could make a rectangle out of red and green tiles with an area of 15 between 7,3 and 11,1:

..............
.......OOOOO..
.......OOOOO..
..#XXXXOOOOO..
..XXXXXXXXXX..
..#XXXXXX#XX..
.........XXX..
.........#X#..
..............

Or, you could make a thin rectangle with an area of 3 between 9,7 and 9,5:

..............
.......#XXX#..
.......XXXXX..
..#XXXX#XXXX..
..XXXXXXXXXX..
..#XXXXXXOXX..
.........OXX..
.........OX#..
..............

The largest rectangle you can make in this example using only red and green tiles has area 24. One way to do this is
between 9,5 and 2,3:

..............
.......#XXX#..
.......XXXXX..
..OOOOOOOOXX..
..OOOOOOOOXX..
..OOOOOOOOXX..
.........XXX..
.........#X#..
..............

Using two red tiles as opposite corners, what is the largest area of any rectangle you can make using only red and green
tiles?
 */

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1_and_2];

fn solve(input: &str) -> (usize, usize) {
    let tiles = input
        .trim()
        .lines()
        .map(|line| {
            let (x, y) = line
                .trim()
                .split_once(',')
                .expect("Cannot read coordinates");
            (
                x.parse::<usize>().expect("Cannot parse"),
                y.parse::<usize>().expect("Cannot parse"),
            )
        })
        .collect::<Box<[(usize, usize)]>>();
    // Makes sure the polygon only has axis aligned edges.
    debug_assert!(
        tiles
            .iter()
            .zip(tiles.iter().cycle().skip(1).take(tiles.len()))
            .all(|(&(px, py), &(qx, qy))| { px == qx || py == qy })
    );
    tiles
        .iter()
        .enumerate()
        .fold((0usize, 0usize), |best, (i, (ix, iy))| {
            tiles
                .iter()
                .skip(i + 1)
                .fold(best, |(part_1, part_2), (jx, jy)| {
                    let (xmin, xmax) = if ix > jx { (*jx, *ix) } else { (*ix, *jx) };
                    let (ymin, ymax) = if iy > jy { (*jy, *iy) } else { (*iy, *jy) };
                    let area = (xmax + 1 - xmin) * (ymax + 1 - ymin);
                    (
                        part_1.max(area),
                        if tiles
                            .iter()
                            .zip(tiles.iter().cycle().skip(1).take(tiles.len()))
                            .all(|(&(px, py), &(qx, qy))| {
                                if py == qy {
                                    // Horizontal.
                                    py >= ymax
                                        || py <= ymin
                                        || (px <= xmin && qx <= xmin)
                                        || (px >= xmax && qx >= xmax)
                                } else {
                                    // Vertical.
                                    px >= xmax
                                        || px <= xmin
                                        || (py <= ymin && qy <= ymin)
                                        || (py >= ymax && qy >= ymax)
                                }
                            })
                        {
                            part_2.max(area)
                        } else {
                            part_2
                        },
                    )
                })
        })
}

fn t_part_1_and_2() {
    assert_eq!(solve(EXAMPLE), (50, 24));
    assert_eq!(solve(INPUT), (4773451098, 1429075575));
}

fn b_part_1_and_2() {
    std::hint::black_box(solve(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
";

const INPUT: &str = include_str!("../../../inputs/2025/day_9.txt");
