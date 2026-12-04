/*!
--- Day 14: Regolith Reservoir ---

The distress signal leads you to a giant waterfall! Actually, hang on - the signal seems like it's coming from the
waterfall itself, and that doesn't make any sense. However, you do notice a little path that leads behind the
waterfall.

Correction: the distress signal leads you behind a giant waterfall! There seems to be a large cave system here,
and the signal definitely leads further inside.

As you begin to make your way deeper underground, you feel the ground rumble for a moment. Sand begins
pouring into the cave! If you don't quickly figure out where the sand is going, you could quickly become
trapped!

Fortunately, your familiarity with analyzing the path of falling material will come in handy here. You scan a
two-dimensional vertical slice of the cave above you (your puzzle input) and discover that it is mostly air with
structures made of rock.

Your scan traces the path of each solid rock structure and reports the x,y coordinates that form the shape of the
path, where x represents distance to the right and y represents distance down. Each path appears as a single line
of text in your scan. After the first point of each path, each point indicates the end of a straight horizontal or
vertical line to be drawn from the previous point. For example:

498,4 -> 498,6 -> 496,6
503,4 -> 502,4 -> 502,9 -> 494,9

This scan means that there are two paths of rock; the first path consists of two straight lines, and the second
path consists of three straight lines. (Specifically, the first path consists of a line of rock from 498,4 through 498,6
and another line of rock from 498,6 through 496,6.)

The sand is pouring into the cave from point 500,0.

Drawing rock as #, air as ., and the source of the sand as +, this becomes:


  4     5  5
  9     0  0
  4     0  3
0 ......+...
1 ..........
2 ..........
3 ..........
4 ....#...##
5 ....#...#.
6 ..###...#.
7 ........#.
8 ........#.
9 #########.

Sand is produced one unit at a time, and the next unit of sand is not produced until the previous unit of sand
comes to rest. A unit of sand is large enough to fill one tile of air in your scan.

A unit of sand always falls down one step if possible. If the tile immediately below is blocked (by rock or sand),
the unit of sand attempts to instead move diagonally one step down and to the left. If that tile is blocked, the
unit of sand attempts to instead move diagonally one step down and to the right. Sand keeps moving as long as
it is able to do so, at each step trying to move down, then down-left, then down-right. If all three possible
destinations are blocked, the unit of sand comes to rest and no longer moves, at which point the next unit of
sand is created back at the source.

So, drawing sand that has come to rest as o, the first unit of sand simply falls straight down and then stops:

......+...
..........
..........
..........
....#...##
....#...#.
..###...#.
........#.
......o.#.
#########.

The second unit of sand then falls straight down, lands on the first one, and then comes to rest to its left:

......+...
..........
..........
..........
....#...##
....#...#.
..###...#.
........#.
.....oo.#.
#########.

After a total of five units of sand have come to rest, they form this pattern:

......+...
..........
..........
..........
....#...##
....#...#.
..###...#.
......o.#.
....oooo#.
#########.

After a total of 22 units of sand:

......+...
..........
......o...
.....ooo..
....#ooo##
....#ooo#.
..###ooo#.
....oooo#.
...ooooo#.
#########.

Finally, only two more units of sand can possibly come to rest:

......+...
..........
......o...
.....ooo..
....#ooo##
...o#ooo#.
..###ooo#.
....oooo#.
.o.ooooo#.
#########.

Once all 24 units of sand shown above have come to rest, all further sand flows out the bottom, falling into the
endless void. Just for fun, the path any new sand takes before falling forever is shown here with ~:

.......+...
.......~...
......~o...
.....~ooo..
....~#ooo##
...~o#ooo#.
..~###ooo#.
..~..oooo#.
.~o.ooooo#.
~#########.
~..........
~..........
~..........

Using your scan, simulate the falling sand. How many units of sand come to rest before sand starts flowing into
the abyss below?

--- Part Two ---

You realize you misread the scan. There isn't an endless void at the bottom of the scan - there's floor, and you're
standing on it!

You don't have time to scan the floor, so assume the floor is an infinite horizontal line with a y coordinate equal
to two plus the highest y coordinate of any point in your scan.

In the example above, the highest y coordinate of any point is 9, and so the floor is at y=11. (This is as if your scan
contained one extra rock path like -infinity,11 -> infinity,11.) With the added floor, the example above now
looks like this:

        ...........+........
        ....................
        ....................
        ....................
        .........#...##.....
        .........#...#......
        .......###...#......
        .............#......
        .............#......
        .....#########......
        ....................
<-- etc #################### etc -->

To find somewhere safe to stand, you'll need to simulate falling sand until a unit of sand comes to rest at 500,0,
blocking the source entirely and stopping the flow of sand into the cave. In the example above, the situation
finally looks like this after 93 units of sand come to rest:

............o............
...........ooo...........
..........ooooo..........
.........ooooooo.........
........oo#ooo##o........
.......ooo#ooo#ooo.......
......oo###ooo#oooo......
.....oooo.oooo#ooooo.....
....oooooooooo#oooooo....
...ooo#########ooooooo...
..ooooo.......ooooooooo..
#########################

Using your scan, simulate the falling sand until the source of the sand becomes blocked. How many units of sand
come to rest?

 */

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn parse_coords(input: &str) -> (usize, usize) {
    if let Some((xstr, ystr)) = input.trim().split_once(",") {
        (
            xstr.parse::<usize>().unwrap(),
            ystr.parse::<usize>().unwrap(),
        )
    } else {
        panic!("Unable to parse point");
    }
}

fn shift(coords: (usize, usize), origin: (usize, usize)) -> (usize, usize) {
    (coords.0 - origin.0, coords.1 - origin.1)
}

fn part_1(input: &str) -> usize {
    let (xmin, xmax, ymax) =
        input
            .trim()
            .lines()
            .fold((usize::MAX, 0, 0), |(xmin, xmax, ymax), line| {
                line.trim()
                    .split(" -> ")
                    .fold((xmin, xmax, ymax), |(x0, x1, y1), ptstr| {
                        let (x, y) = parse_coords(ptstr);
                        (
                            usize::min(x0, x - 1),
                            usize::max(x1, x + 2),
                            usize::max(y1, y + 2),
                        )
                    })
            });
    let ymin = 0usize;
    let cols = xmax - xmin;
    let rows = ymax - ymin;
    let mut tiles = input.trim().lines().filter(|line| !line.is_empty()).fold(
        vec!['.'; cols * rows],
        |mut tiles, line| {
            let mut piter = line.trim().split(" -> ");
            let (mut px, mut py) = shift(parse_coords(piter.next().unwrap()), (xmin, ymin));
            while let Some(curr) = piter.next() {
                let (cx, cy) = shift(parse_coords(curr), (xmin, ymin));
                if px == cx {
                    // Vertical line.
                    for y in usize::min(py, cy)..=usize::max(py, cy) {
                        tiles[y * cols + px] = '#';
                    }
                } else if py == cy {
                    // Horizontal line.
                    tiles[(py * cols + usize::min(px, cx))..=(py * cols + usize::max(px, cx))]
                        .fill('#');
                } else {
                    panic!("The line is neither horizontal nor vertical.");
                }
                (px, py) = (cx, cy);
            }
            tiles
        },
    );
    let (_, ymax) = shift((xmax, ymax), (xmin, ymin));
    let start: (usize, usize) = shift((500, 0), (xmin, ymin));
    let (mut x, mut y) = start;
    let mut counter = 0usize;
    loop {
        if y + 1 >= ymax {
            break;
        }
        let pos = (y + 1) * cols + x;
        let below = tiles[pos];
        if below == '.' {
            y += 1;
            continue;
        } else {
            if tiles[pos - 1] == '.' {
                y += 1;
                x -= 1;
                continue;
            } else if tiles[pos + 1] == '.' {
                y += 1;
                x += 1;
                continue;
            }
        }
        if y >= ymax - 1 {
            // Sand falling into the void.
            break;
        } else {
            // Sand stopped.
            tiles[y * cols + x] = 'o';
            (x, y) = start;
            counter += 1;
        }
    }
    return counter;
}

fn part_2(input: &str) -> usize {
    const STARTPOS: (usize, usize) = (500, 0);
    let (xmin, xmax, ymax) =
        input
            .trim()
            .lines()
            .fold((usize::MAX, 0, 0), |(xmin, xmax, ymax), line| {
                line.trim()
                    .split(" -> ")
                    .fold((xmin, xmax, ymax), |(x0, x1, y1), ptstr| {
                        let (x, y) = parse_coords(ptstr);
                        (
                            usize::min(x0, x - 1),
                            usize::max(x1, x + 2),
                            usize::max(y1, y + 3),
                        )
                    })
            });
    let ymin = 0usize;
    let xmin = usize::min(xmin, STARTPOS.0 - ymax - 1);
    let xmax = usize::max(xmax, STARTPOS.0 + ymax + 1);
    let cols = xmax - xmin;
    let rows = ymax - ymin;
    let mut tiles = input.trim().lines().filter(|line| !line.is_empty()).fold(
        vec!['.'; cols * rows],
        |mut tiles, line| {
            let mut piter = line.trim().split(" -> ");
            let (mut px, mut py) = shift(parse_coords(piter.next().unwrap()), (xmin, ymin));
            while let Some(curr) = piter.next() {
                let (cx, cy) = shift(parse_coords(curr), (xmin, ymin));
                if px == cx {
                    // Vertical line.
                    for y in usize::min(py, cy)..=usize::max(py, cy) {
                        tiles[y * cols + px] = '#';
                    }
                } else if py == cy {
                    // Horizontal line.
                    tiles[(py * cols + usize::min(px, cx))..=(py * cols + usize::max(px, cx))]
                        .fill('#');
                } else {
                    panic!("The line is neither horizontal nor vertical.");
                }
                (px, py) = (cx, cy);
            }
            tiles
        },
    );
    // Fill the last row.
    let (xmax, ymax) = shift((xmax, ymax), (xmin, ymin));
    tiles[((ymax - 1) * cols)..((ymax - 1) * cols + xmax)].fill('#');
    let start = shift(STARTPOS, (xmin, ymin));
    let (mut x, mut y) = start;
    let mut counter = 0usize;
    loop {
        if y + 1 >= ymax {
            break;
        }
        let pos = (y + 1) * cols + x;
        let below = tiles[pos];
        if below == '.' {
            y += 1;
            continue;
        } else {
            if tiles[pos - 1] == '.' {
                y += 1;
                x -= 1;
                continue;
            } else if tiles[pos + 1] == '.' {
                y += 1;
                x += 1;
                continue;
            }
        }
        counter += 1;
        if (x, y) == start {
            // The opening is plugged.
            break;
        } else {
            // Sand stopped.
            tiles[y * cols + x] = 'o';
            (x, y) = start;
        }
    }
    return counter;
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 24);
    assert_eq!(part_1(INPUT), 832);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 93);
    assert_eq!(part_2(INPUT), 27601);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const INPUT: &str = include_str!("../../../inputs/2022/day_14.txt");
const EXAMPLE: &str = "
498,4 -> 498,6 -> 496,6
503,4 -> 502,4 -> 502,9 -> 494,9
";
