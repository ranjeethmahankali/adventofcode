/*!

--- Day 18: Lavaduct Lagoon ---

Thanks to your efforts, the machine parts factory is one of the first factories up and running since the lavafall
came back. However, to catch up with the large backlog of parts requests, the factory will also need a large
supply of lava for a while; the Elves have already started creating a large lagoon nearby for this purpose.

However, they aren't sure the lagoon will be big enough; they've asked you to take a look at the dig plan (your
puzzle input). For example:

R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)

The digger starts in a 1 meter cube hole in the ground. They then dig the specified number of meters up (U),
down (D), left (L), or right (R), clearing full 1 meter cubes as they go. The directions are given as seen from
above, so if "up" were north, then "right" would be east, and so on. Each trench is also listed with the color that
the edge of the trench should be painted as an RGB hexadecimal color code.

When viewed from above, the above example dig plan would result in the following loop of trench (#) having
been dug out from otherwise ground-level terrain (.):

#######
#.....#
###...#
..#...#
..#...#
###.###
#...#..
##..###
.#....#
.######

At this point, the trench could contain 38 cubic meters of lava. However, this is just the edge of the lagoon; the
next step is to dig out the interior so that it is one meter deep as well:

#######
#######
#######
..#####
..#####
#######
#####..
#######
.######
.######

Now, the lagoon can contain a much more respectable 62 cubic meters of lava. While the interior is dug out, the
edges are also painted according to the color codes in the dig plan.

The Elves are concerned the lagoon won't be large enough; if they follow their dig plan, how many cubic meters
of lava could it hold?

--- Part Two ---

The Elves were right to be concerned; the planned lagoon would be much too small.

After a few minutes, someone realizes what happened; someone swapped the color and instruction parameters
when producing the dig plan. They don't have time to fix the bug; one of them asks if you can extract the
correct instructions from the hexadecimal codes.

Each hexadecimal code is six hexadecimal digits long. The first five hexadecimal digits encode the distance in
meters as a five-digit hexadecimal number. The last hexadecimal digit encodes the direction to dig: 0 means R, 1
means D, 2 means L, and 3 means U.

So, in the above example, the hexadecimal codes can be converted into the true instructions:

* #70c710 = R 461937
* #0dc571 = D 56407
* #5713f0 = R 356671
* #d2c081 = D 863240
* #59c680 = R 367720
* #411b91 = D 266681
* #8ceee2 = L 577262
* #caa173 = U 829975
* #1b58a2 = L 112010
* #caa171 = D 829975
* #7807d2 = L 491645
* #a77fa3 = U 686074
* #015232 = L 5411
* #7a21e3 = U 500254

Digging out this loop and its interior produces a lagoon that can hold an impressive 952408144115 cubic meters of
lava.

Convert the hexadecimal color codes into the correct instructions; if the Elves follow this new dig plan, how
many cubic meters of lava could the lagoon hold?

 */

use itertools::Itertools;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str) -> isize {
    // Everytime we go right, we subtract the infinite area to the
    // north, everytime we go left, we add the infinite area
    // to the north. In addition to this general idea, because the
    // boundary is also included in the area, we need to add up
    // the blocks when traversing downwards (NOT upwards). And
    // finally add 1 because we never counted the starting square.
    1 + input
        .trim()
        .lines()
        .fold((0isize, 0isize), |(area, lat), line| {
            let (dir, dist, _) = line.split(' ').collect_tuple().unwrap();
            let dist = dist.parse::<isize>().unwrap();
            match dir {
                "R" => (area - dist * lat, lat),
                "L" => (area + dist * (lat + 1), lat),
                "U" => (area, lat - dist),
                "D" => (area + dist, lat + dist),
                _ => (area, lat),
            }
        })
        .0
}

fn part_2(input: &str) -> isize {
    // Same as part 1 with different way to parse inputs.
    1 + input
        .trim()
        .lines()
        .fold((0isize, 0isize), |(area, lat), line| {
            let (_, _, hex) = line.split(' ').collect_tuple().unwrap();
            assert_eq!(hex.len(), 9);
            let dist = isize::from_str_radix(&hex[2..7], 16).unwrap();
            let dir = isize::from_str_radix(&hex[7..8], 16).unwrap();
            match dir {
                0 => (area - dist * lat, lat),
                1 => (area + dist, lat + dist),
                2 => (area + dist * (lat + 1), lat),
                3 => (area, lat - dist),
                _ => (area, lat),
            }
        })
        .0
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 62);
    assert_eq!(part_1(INPUT), 67891);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 952408144115);
    assert_eq!(part_2(INPUT), 94116351948493);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)
";

const INPUT: &str = include_str!("../../../inputs/2023/day_18.txt");
