/*!
--- Day 16: The Floor Will Be Lava ---

With the beam of light completely focused somewhere, the reindeer leads you deeper still into the Lava
Production Facility. At some point, you realize that the steel facility walls have been replaced with cave, and the
doorways are just cave, and the floor is cave, and you're pretty sure this is actually just a giant cave.

Finally, as you approach what must be the heart of the mountain, you see a bright light in a cavern up ahead.
There, you discover that the beam of light you so carefully focused is emerging from the cavern wall closest to
the facility and pouring all of its energy into a contraption on the opposite side.

Upon closer inspection, the contraption appears to be a flat, two-dimensional square grid containing empty
space (.), mirrors (/ and \), and splitters (| and -).

The contraption is aligned so that most of the beam bounces around the grid, but each tile on the grid converts
some of the beam's light into heat to melt the rock in the cavern.

You note the layout of the contraption (your puzzle input). For example:

.|...\....
|.-.\.....
.....|-...
........|.
..........
.........\
..../.\\..
.-.-/..|..
.|....-|.\
..//.|....

The beam enters in the top-left corner from the left and heading to the right. Then, its behavior depends on
what it encounters as it moves:

* If the beam encounters empty space (.), it continues in the same direction.
* If the beam encounters a mirror (/ or \), the beam is reflected 90 degrees depending on the angle of the
  mirror. For instance, a rightward-moving beam that encounters a / mirror would continue upward in the
  mirror's column, while a rightward-moving beam that encounters a \ mirror would continue downward from the
  mirror's column.
* If the beam encounters the pointy end of a splitter (| or -), the beam passes through the splitter as if the
  splitter were empty space. For instance, a rightward-moving beam that encounters a - splitter would continue
  in the same direction.
* If the beam encounters the flat side of a splitter (| or -), the beam is split into two beams going in each of the
  two directions the splitter's pointy ends are pointing. For instance, a rightward-moving beam that encounters
  a | splitter would split into two beams: one that continues upward from the splitter's column and one that
  continues downward from the splitter's column.

Beams do not interact with other beams; a tile can have many beams passing through it at the same time. A tile
is energized if that tile has at least one beam pass through it, reflect in it, or split in it.

In the above example, here is how the beam of light bounces around the contraption:

>|<<<\....
> |v-.\^....
> .v...|->>>
> .v...v^.|.
> .v...v^...
> .v...v^..\
> .v../2\\..
> <->-/vv|..
> .|<<<2-|.\
> .v//.|.v..

Beams are only shown on empty tiles; arrows indicate the direction of the beams. If a tile contains beams
moving in multiple directions, the number of distinct directions is shown instead. Here is the same diagram but
instead only showing whether a tile is energized (#) or not (.):

######....
.#...#....
.#...#####
.#...##...
.#...##...
.#...##...
.#..####..
########..
.#######..
.#...#.#..

Ultimately, in this example, 46 tiles become energized.

The light isn't energizing enough tiles to produce lava; to debug the contraption, you need to start by analyzing
the current situation. With the beam starting in the top-left heading right, how many tiles end up being
energized?

--- Part Two ---

As you try to work out what might be wrong, the reindeer tugs on your shirt and leads you to a nearby control
panel. There, a collection of buttons lets you align the contraption so that the beam enters from any edge tile
and heading away from that edge. (You can choose either of two directions for the beam if it starts on a corner;
for instance, if the beam starts in the bottom-right corner, it can start heading either left or upward.)

So, the beam could start on any tile in the top row (heading downward), any tile in the bottom row (heading
upward), any tile in the leftmost column (heading right), or any tile in the rightmost column (heading left). To
produce lava, you need to find the configuration that energizes as many tiles as possible.

In the above example, this can be achieved by starting the beam in the fourth tile from the left in the top row:

.|<2<\....
|v-v\^....
.v.v.|->>>
.v.v.v^.|.
.v.v.v^...
.v.v.v^..\
.v.v/2\\..
<-2-/vv|..
.|<<<2-|.\
.v//.|.v..

Using this configuration, 51 tiles are energized:

.#####....
.#.#.#....
.#.#.#####
.#.#.##...
.#.#.##...
.#.#.##...
.#.#####..
########..
.#######..
.#...#.#..

Find the initial beam configuration that energizes the largest number of tiles; how many tiles are energized in
that configuration?
 */

use itertools::Itertools;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

#[derive(Debug)]
enum Direction {
    North,
    East,
    South,
    West,
}

enum Tile {
    Space,
    MirrorUp,
    MirrorDown,
    VSplit,
    HSplit,
}

use {Direction::*, Tile::*};

fn simulate_ray(tiles: &[Tile], rows: usize, cols: usize, pos: usize, dir: Direction) -> usize {
    let mut visited = vec![[false; 4]; tiles.len()];
    let mut rays: Vec<(usize, Direction)> = vec![(pos, dir)];
    while let Some((pos, dir)) = rays.pop() {
        let di = match dir {
            North => 0,
            East => 1,
            South => 2,
            West => 3,
        };
        if visited[pos][di] {
            continue;
        }
        visited[pos][di] = true;
        let nbs = [
            pos >= cols,
            (pos % cols) < (cols - 1),
            pos / cols < rows - 1,
            (pos % cols) > 0,
        ];
        match (&tiles[pos], dir) {
            (Space, North) | (MirrorUp, East) | (MirrorDown, West) | (VSplit, North) if nbs[0] => {
                rays.push((pos - cols, North));
            }
            (Space, East) | (MirrorUp, North) | (MirrorDown, South) | (HSplit, East) if nbs[1] => {
                rays.push((pos + 1, East));
            }
            (Space, South) | (MirrorUp, West) | (MirrorDown, East) | (VSplit, South) if nbs[2] => {
                rays.push((pos + cols, South));
            }
            (Space, West) | (MirrorUp, South) | (MirrorDown, North) | (HSplit, West) if nbs[3] => {
                rays.push((pos - 1, West));
            }
            (VSplit, East) | (VSplit, West) => {
                if nbs[0] {
                    rays.push((pos - cols, North));
                }
                if nbs[2] {
                    rays.push((pos + cols, South));
                }
            }
            (HSplit, North) | (HSplit, South) => {
                if nbs[1] {
                    rays.push((pos + 1, East));
                }
                if nbs[3] {
                    rays.push((pos - 1, West));
                }
            }
            _ => {}
        }
    }
    visited.iter().filter(|&v| v.iter().any(|f| *f)).count()
}

fn parse_tiles(input: &str) -> (Vec<Tile>, usize, usize) {
    let input = input.trim();
    let cols = input.find('\n').unwrap();
    let tiles = input
        .lines()
        .flat_map(|l| {
            l.chars().map(|c| match c {
                '.' => Space,
                '/' => MirrorUp,
                '\\' => MirrorDown,
                '|' => VSplit,
                '-' => HSplit,
                _ => panic!("Unrecognized tile: {}", c),
            })
        })
        .collect_vec();
    assert_eq!(tiles.len() % cols, 0);
    let rows = tiles.len() / cols;
    (tiles, rows, cols)
}

fn part_1(input: &str) -> usize {
    let (tiles, rows, cols) = parse_tiles(input);
    simulate_ray(&tiles, rows, cols, 0, East)
}

fn part_2(input: &str) -> usize {
    let (tiles, rows, cols) = parse_tiles(input);
    (0..cols)
        .map(|pos| (pos, South))
        .chain((0..rows).map(|r| (r * cols, East)))
        .chain((0..rows).map(|r| (r * cols + cols - 1, West)))
        .chain((0..cols).map(|c| ((rows - 1) * cols + c, North)))
        .map(|(pos, dir)| simulate_ray(&tiles, rows, cols, pos, dir))
        .max()
        .unwrap()
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 46);
    assert_eq!(part_1(INPUT), 8539);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 51);
    assert_eq!(part_2(INPUT), 8674);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = r#"
.|...\....
|.-.\.....
.....|-...
........|.
..........
.........\
..../.\\..
.-.-/..|..
.|....-|.\
..//.|....
"#;

const INPUT: &str = include_str!("../../../inputs/2023/day_16.txt");
