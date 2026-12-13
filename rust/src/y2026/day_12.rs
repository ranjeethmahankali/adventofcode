/*!
--- Day 12: Unfathomable Workshop ---

At long last, the very long train rolls into the station outside Santa's workshop. The only thing left to do is to bring all the supplies you've
collected inside. One of the workshop Elves asks if you could please just bring everything to the receiving department in the back of the
workshop so that it can be sorted.

Before you can grab anything from the train, another Elf hands you a schematic of the workshop (your puzzle input). The fact that it's a
schematic and not a map is already cause for concern; apparently, you can't actually run an operation of this scale in a normal workshop,
and so some recent discoveries in space-warping technology have been implemented.

The schematic describes different types of rooms; each room type has a single-character name and can be deployed any number of times in
either recursive mode (shown first after each room name) or mundane mode (shown second after each room name).

A room deployed in recursive mode acts like a template which is automatically filled with other rooms. The diagram consists of a square
grid of characters; each character corresponds to the name of a type of room to deploy in that position.

A room deployed in mundane mode takes on the shape shown in the second diagram below the room's name. The diagram consists of a
square grid of either walls (#) or empty space (.). Every room deployed in mundane mode has a single opening along each of its four outer
walls; these act as doorways through which adjacent rooms can be accessed.

For example:

Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##

In both this example and your actual input, the entire workshop consists of a single instance of room T (room names are case-sensitive)
deployed in recursive mode.

If you were to immediately deploy (in mundane mode) each room requested by room T, room T's 5x5 map of room names would expand
into a 25x25 map of walls and floors:

##.####.####.####.####.##
###.##..####..###..####.#
..#....#....#....#....#..
#.#####..##..###..###.###
##.####.####.####.####.##
##.####.####.####.####.##
#..#####.##..#####.###..#
..#....#....#....#....#..
##..##.#####..##.####..##
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..####..#
..#....#....#....#....#..
#...##...##..####..##...#
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..#####.#
..#....#....#....#....#..
#..###..###..####..##.###
##.####.####.####.####.##
##.####.####.####.####.##
###.####.###..####.###..#
..#....#....#....#....#..
#.####.####..###.####..##
##.####.####.####.####.##

You can enter the workshop by starting on any empty space in the leftmost column. The receiving department in the back of the workshop
can be reached by ending on any empty space in the rightmost column. Because many items from the train are quite heavy, you'll need to find
the path that takes the fewest steps; because many items from the train are quite bulky, you can only step up, down, left, or right.

In the above map, the fewest steps to start on the leftmost column and reach the rightmost column is 40. One way to do that is marked
here with the starting position as S and each step taken as O:

##.####.####.####.####.##
###.##..####..###..####.#
..#....#....#....#....#..
#.#####..##..###..###.###
##.####.####.####.####.##
##.####.####.####.####.##
#..#####.##..#####.###..#
..#....#....#....#....#..
##..##.#####..##.####..##
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..####..#
SO#OOOO#OOOO#....#OOOO#OO
#OOO##OOO##OO####OO##OOO#
##.####.####O####O####.##
##.####.####O####O####.##
##..###..###OO##OO#####.#
..#....#....#OOOO#....#..
#..###..###..####..##.###
##.####.####.####.####.##
##.####.####.####.####.##
###.####.###..####.###..#
..#....#....#....#....#..
#.####.####..###.####..##
##.####.####.####.####.##

However, this alone wouldn't give the workshop enough space. Instead, you'll need to first perform recursive expansion.

To perform recursive expansion, replace each room name in your current map with an entire copy of that room deployed in recursive
mode. Because you start with a recursive deployment of room T, your initial map (before any recursive expansions have been performed)
consists of the first diagram immediately below Room "T": in your schematic.

So, in this example, you would start with this map:

92tt9
2929t
TTt2T
ttt29
99t9t

After a single recursive expansion, you would have this much larger map:

9222992299t9tt9t9tt992229
ttt9t222t29t2tt9t2ttttt9t
t2ttt222t2t9t9tt9t9tt2ttt
t9t299t222tt22ttt22tt9t29
9tt9t292299tt299tt299tt9t
92299922299229992229t9tt9
222t2ttt9t222t2ttt9t9t2tt
222t2t2ttt222t2t2tttt9t9t
9t222t9t299t222t9t29tt22t
292299tt9t292299tt9t9tt29
92tt992tt9t9tt99229992tt9
2929t2929t9t2tt222t22929t
TTt2TTTt2Tt9t9t222t2TTt2T
ttt29ttt29tt22t9t222ttt29
99t9t99t9t9tt292922999t9t
t9tt9t9tt9t9tt99229992229
9t2tt9t2tt9t2tt222t2ttt9t
t9t9tt9t9tt9t9t222t2t2ttt
tt22ttt22ttt22t9t222t9t29
9tt299tt299tt29292299tt9t
9222992229t9tt992229t9tt9
ttt9tttt9t9t2ttttt9t9t2tt
t2tttt2tttt9t9tt2tttt9t9t
t9t29t9t29tt22tt9t29tt22t
9tt9t9tt9t9tt299tt9t9tt29

To get the final map, after all recursive expansions have been performed, you will still need to perform the final step of deploying all rooms
shown in your map in mundane mode. In the above example, performing a single recursive expansion leaves you with a 25x25 map;
deploying all of those rooms in mundane mode would then leave you with a 125x125 map! Merely the top-left corner of that map is shown
here:

##.####.####.####.####.####.####.####.####.####.####.####.####.####.## -->
###.##..###..###..#####.####.##..###..#####.####.###..####.###..###..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.#####..###..###..##.####.#####..###..##.####.####..###.####..###..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   M
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   o
##..###..###..####.###..##..###..###..####..##..#####.###..##..####..#   r
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..   e
#..###..###..###.####..####..###..###..##..####..##.####..####..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   m
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   a
##..##..####..###..###..##..###..###..####..##..####..####.###..####.#   p
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..####..##..###..###..####..###..###..##..####..##..###.####..###.###   t
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   h
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   i
##..####.###..##..#####.####.###..##..###..###..####..###..##..###..##   s
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###.####..####..##.####.####..####..###..###..##..###..####..###..#   w
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   a
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   y
###.###..###..####.###..##..#####.##..###..#####.####.###..###..##..##   !
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.####..###..###.####..####..##.#####..###..##.####.####..###..####..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.## -->

|                                                                    |
V                         More map this way!                         V

Of course, this is still not enough space. Instead, you will need to start with a recursive deployment of room T, perform a total of eight
recursive expansions, and then deploy every room in mundane mode.

In this example, after no recursive expansions you would be left with a 25x25 map, after one recursive expansion you would be left with a
125x125 map, but after all eight recursive expansions you would be left with a 9765625x9765625 map!

Merely the top-left corner of that massive map is shown here:

##.####.####.####.####.####.####.####.####.####.####.####.####.####.## -->
###.##..###..###..#####.####.##..###..#####.####.####.##..###..#####.#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.#####..###..###..##.####.#####..###..##.####.####.#####..###..##.###
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   M
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   o
##..###..###..####.###..##..###..###..####..##..###..###..###..####..#   r
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..   e
#..###..###..###.####..####..###..###..##..####..###..###..###..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   m
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   a
##..##..####..###..###..##..###..###..####..##..###..###..###..####..#   p
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..####..##..###..###..####..###..###..##..####..###..###..###..##..##   t
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   h
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   i
##..####.###..##..#####.####.###..##..###..###..#####.###..##..###..##   s
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###.####..####..##.####.####..####..###..###..##.####..####..###..#   w
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   a
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##   y
###.###..###..####.###..##..#####.##..###..#####.##..#####.##..###..##   !
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.####..###..###.####..####..##.#####..###..##.#####..##.#####..###..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.## -->

|                                                                    |
V                         More map this way!                         V

Once you have your fully-expanded map, you need to find the fewest steps required to get from any position in the leftmost column (the
front door) to any position in the rightmost column (the receiving department). In the above example, this would take 19472200 steps.

Start with a recursive deployment of room T, perform a total of eight recursive expansions, and then deploy every room on your resulting
map in mundane mode. Then, what is the fewest steps required to get from any empty space in the leftmost column to any empty space in the
rightmost column?
*/

use std::collections::VecDeque;

use crate::Case;

pub const TESTS: &[Case] = cases![t_mundane_costs, t_first_level_example, t_solution];
pub const BENCHES: &[Case] = cases![b_solution];

/*

Vague Plan
--------------

The shortest path in the ungodly large workshop map will be the sum of shortest paths through every
tile. The solution will be based on this understanding.

I want to find the shortest paths between the 4 openings of each 'mundane' graph. Then collapse that
into a direct look up for that tile. That is, the tile after that point can simply answer whether it
can traverse between any two of it's 4 neighbors, and if yes, at what cost. For the example, this is
just a 5x5 pathfinding. And for the main problem this is a 19x19 pathfinding.

Then I can do the same for one level up. The size of the problem stays roughly the same. I will use
the collapsed lookup's of each tile, to find the shortest path across the various 'recursive' mode
definitions of each room. Still a 5x5 pathfinding problem with different edge weights. Just so
happens weights are summed from the previous pathfinding problem.

I think if I just do this 8 times for each tile, i.e. 8 x (5x5 pathfindings) x number of
tiles... roughly speaking, the final answer should be the left to right cost of the tile 'T'.

I think I should just write a generic 5x5 tile solver that works with any set of Option<usize>
weights to move from tile to tile. None implies there is no edge. Then I can just iteratively use
the same solver, update the weights for the next iteration based on the solution of the previous
iteration. The first level weights are all either Some(1), or None.

Grids are always square. Each room has 6 costs, for each pair of edges you want to traverse
between. These costs can be ordered implicitly using CCW order. First 3 costs are from the left
edge, to go bottom, right, and top edges respectively (sweeping CCW). The next 2 costs are from the
bottom edge (again CCW from the left), to right and top edges (CCW), and the last cost goes from the
right edge to the top edge.

 */

fn solve_recursive_grid(
    dim: usize,
    cost: &[[Option<usize>; 6]],
    buf: &mut RecursiveBuffers,
) -> [Option<usize>; 6] {
    debug_assert_eq!(dim * dim, cost.len());
    let ports: [(u16, Dir); 4] = [
        ((dim as u16 / 2) * (dim as u16), Left),
        ((dim as u16 - 1) * (dim as u16) + (dim as u16 / 2), Bottom),
        ((dim as u16 / 2) * (dim as u16) + (dim as u16 - 1), Right),
        (dim as u16 / 2, Top),
    ]; // From the left going CCW.
    let mut out = [None; 6];
    let RecursiveBuffers { queue, distance } = buf;
    for (iport, &(start, start_dir)) in ports.iter().enumerate().take(3) {
        queue.clear();
        queue.push_back((start_dir, start, 0, false));
        distance.resize(dim * dim, [usize::MAX; 4]);
        distance.fill([usize::MAX; 4]);
        while let Some((port, pos, dist, skip_neighbors)) = queue.pop_front() {
            let known_dist = &mut distance[pos as usize][port as usize];
            if dist < *known_dist {
                *known_dist = dist;
                if skip_neighbors {
                    continue;
                }
                // Push children.
                let dim = dim as u16;
                let (x, y) = (pos % dim, pos / dim);
                match port {
                    Left => {
                        if let Some(c) = cost[pos as usize][1] {
                            queue.push_back((Right, pos, dist + c, true));
                            if x < dim - 1 {
                                queue.push_back((Left, pos + 1, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][2] {
                            queue.push_back((Top, pos, dist + c, true));
                            if y > 0 {
                                queue.push_back((Bottom, pos - dim, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][0] {
                            queue.push_back((Bottom, pos, dist + c, true));
                            if y < dim - 1 {
                                queue.push_back((Top, pos + dim, 1 + dist + c, false));
                            }
                        }
                    }
                    Bottom => {
                        if let Some(c) = cost[pos as usize][0] {
                            queue.push_back((Left, pos, dist + c, true));
                            if x > 0 {
                                queue.push_back((Right, pos - 1, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][3] {
                            queue.push_back((Right, pos, dist + c, true));
                            if x < dim - 1 {
                                queue.push_back((Left, pos + 1, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][4] {
                            queue.push_back((Top, pos, dist + c, true));
                            if y > 0 {
                                queue.push_back((Bottom, pos - dim, 1 + dist + c, false));
                            }
                        }
                    }
                    Right => {
                        if let Some(c) = cost[pos as usize][1] {
                            queue.push_back((Left, pos, dist + c, true));
                            if x > 0 {
                                queue.push_back((Right, pos - 1, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][5] {
                            queue.push_back((Top, pos, dist + c, true));
                            if y > 0 {
                                queue.push_back((Bottom, pos - dim, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][3] {
                            queue.push_back((Bottom, pos, dist + c, true));
                            if y < dim - 1 {
                                queue.push_back((Top, pos + dim, 1 + dist + c, false));
                            }
                        }
                    }
                    Top => {
                        if let Some(c) = cost[pos as usize][2] {
                            queue.push_back((Left, pos, dist + c, true));
                            if x > 0 {
                                queue.push_back((Right, pos - 1, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][5] {
                            queue.push_back((Right, pos, dist + c, true));
                            if x < dim - 1 {
                                queue.push_back((Left, pos + 1, 1 + dist + c, false));
                            }
                        }
                        if let Some(c) = cost[pos as usize][4] {
                            queue.push_back((Bottom, pos, dist + c, true));
                            if y < dim - 1 {
                                queue.push_back((Top, pos + dim, 1 + dist + c, false));
                            }
                        }
                    }
                }
            }
        }
        let (dst_offset, dst_count) = match iport {
            0 => (0, 3),
            1 => (3, 2),
            2 => (5, 1),
            _ => unreachable!("Not a valid port index"),
        };
        for (&(target, target_dir), dst) in ports
            .iter()
            .skip(iport + 1)
            .zip(out.iter_mut().skip(dst_offset).take(dst_count))
        {
            let dist = distance[target as usize][target_dir as usize];
            *dst = if dist == usize::MAX {
                None
            } else {
                Some(dist as usize)
            };
        }
    }
    out
}

#[derive(Default)]
struct MundaneBuffers {
    queue: VecDeque<(u16, u16)>,
    distance: Vec<u16>,
}

#[derive(Debug, Clone, Copy)]
enum Dir {
    Left = 0,
    Bottom = 1,
    Right = 2,
    Top = 3,
}
use Dir::*;

#[derive(Default)]
struct RecursiveBuffers {
    queue: VecDeque<(Dir, u16, usize, bool)>,
    distance: Vec<[usize; 4]>,
}

fn solve_mundane_grid(dim: usize, grid: &[u8], buf: &mut MundaneBuffers) -> [Option<usize>; 6] {
    debug_assert_eq!(
        dim * (dim + 1) - 1,
        grid.len(),
        "Accounting for new lines after each row"
    );
    let ports: [u16; 4] = [
        (dim as u16 / 2) * (1 + dim as u16),
        (dim as u16 - 1) * (dim as u16 + 1) + (dim as u16 / 2),
        (dim as u16 / 2) * (1 + dim as u16) + (dim as u16 - 1),
        dim as u16 / 2,
    ]; // From the left going CCW.
    debug_assert!(ports.iter().all(|p| grid[*p as usize] == b'.'));
    let mut out = [None; 6];
    let MundaneBuffers { queue, distance } = buf;
    distance.resize((dim + 1) * (dim + 1), u16::MAX);
    for (iport, &start) in ports.iter().enumerate().take(3) {
        queue.clear();
        queue.push_back((start, 0));
        distance.fill(u16::MAX);
        while let Some((pos, dist)) = queue.pop_front() {
            if grid[pos as usize] == b'#' {
                continue;
            }
            let known_dist = &mut distance[pos as usize];
            if dist < *known_dist {
                *known_dist = dist;
                let dim = dim as u16;
                // Push children.
                let (x, y) = (pos % (1 + dim), pos / (1 + dim));
                if x > 0 {
                    queue.push_back((pos - 1, 1 + dist));
                }
                if x < dim - 1 {
                    queue.push_back((1 + pos, 1 + dist));
                }
                if y > 0 {
                    queue.push_back((pos - dim - 1, 1 + dist));
                }
                if y < dim - 1 {
                    queue.push_back((pos + dim + 1, 1 + dist));
                }
            }
        }
        let (dst_offset, dst_count) = match iport {
            0 => (0, 3),
            1 => (3, 2),
            2 => (5, 1),
            _ => unreachable!("Not a valid port index"),
        };
        for (&target, dst) in ports
            .iter()
            .skip(iport + 1)
            .zip(out.iter_mut().skip(dst_offset).take(dst_count))
        {
            let dist = distance[target as usize];
            *dst = if dist == u16::MAX {
                None
            } else {
                Some(dist as usize)
            };
        }
    }
    out
}

#[derive(Default)]
struct Room<'a> {
    recursive_map: &'a [u8],
    mundane_map: &'a [u8],
    cost: Vec<[Option<usize>; 6]>,
}

fn parse_rooms<'a>(input: &'a str) -> ([Room<'a>; 256], Box<[u8]>, usize) {
    let mut dim = 0usize;
    let (rooms, room_ids) = input
        .trim()
        .strip_prefix("Room \"")
        .expect("Cannot strip the initial prefix")
        .split("Room \"")
        .fold(
            (
                std::array::from_fn::<Room, 256, _>(|_| Room::default()),
                Vec::<u8>::new(),
            ),
            |(mut rooms, mut room_ids), room_str| {
                let (room_name, rest) = room_str
                    .split_once("\":\n\n")
                    .expect("Cannot parse room name");
                debug_assert_eq!(room_name.len(), 1);
                let room_id = room_name.as_bytes()[0];
                let (recursive_map, mundane_map) = rest
                    .trim()
                    .split_once("\n\n")
                    .expect("Cannot split the two kinds of maps");
                let cur_dim = recursive_map.find('\n').expect("Cannot find room size");
                let old_dim = std::mem::replace(&mut dim, cur_dim);
                debug_assert!(old_dim == cur_dim || old_dim == 0);
                debug_assert_eq!(
                    cur_dim,
                    mundane_map.find('\n').expect("Cannot find room size")
                );
                let mundane_map = mundane_map.trim().as_bytes();
                rooms[room_id as usize] = Room {
                    recursive_map: recursive_map.trim().as_bytes(),
                    mundane_map,
                    cost: Default::default(),
                };
                room_ids.push(room_id);
                (rooms, room_ids)
            },
        );
    (rooms, room_ids.into_boxed_slice(), dim)
}

#[inline]
fn solve_one_more_recursion(
    rooms: &mut [Room<'_>; 256],
    dim: usize,
    recursive_buf: &mut RecursiveBuffers,
    cost_buf: &mut Vec<[Option<usize>; 6]>,
    room_id: u8,
) {
    let level = rooms[room_id as usize].cost.len() - 1;
    let recursive_map = rooms[room_id as usize].recursive_map;
    cost_buf.clear();
    cost_buf.extend(recursive_map.iter().filter_map(|&t| {
        if t == b'\n' {
            None
        } else {
            Some(rooms[t as usize].cost[level])
        }
    }));
    let cost = solve_recursive_grid(dim, &*cost_buf, recursive_buf);
    rooms[room_id as usize].cost.push(cost);
}

fn solve(input: &str) -> usize {
    let (mut rooms, room_ids, dim) = parse_rooms(input);
    let mut recursive_buf = RecursiveBuffers::default();
    let mut mundane_buf = MundaneBuffers::default();
    let mut stack = Vec::<(u8, u8, bool)>::new();
    stack.push((b'T', 8, false));
    // Reuse this for all stages - because this whole thing is single threaded.
    for &room_id in room_ids.iter() {
        let cost = solve_mundane_grid(dim, rooms[room_id as usize].mundane_map, &mut mundane_buf);
        rooms[room_id as usize].cost.push(cost);
    }
    let mut cost_buf: Vec<[Option<usize>; 6]> = vec![[None; 6]; dim * dim];
    for _level in 0..8 {
        for &room_id in room_ids.iter() {
            solve_one_more_recursion(&mut rooms, dim, &mut recursive_buf, &mut cost_buf, room_id);
        }
    }
    // Only room T needs the last level. Saving some work.
    solve_one_more_recursion(&mut rooms, dim, &mut recursive_buf, &mut cost_buf, b'T');
    rooms[b'T' as usize].cost[9][1].expect("Cannot find solution")
}

fn t_mundane_costs() {
    let (rooms, _, dim) = parse_rooms(EXAMPLE);
    let mut mundane_buf = MundaneBuffers::default();
    assert_eq!(
        [Some(4), Some(6), Some(8), Some(4), Some(6), Some(4)],
        solve_mundane_grid(dim, rooms[b'T' as usize].mundane_map, &mut mundane_buf),
    );
    assert_eq!(
        [Some(4), None, None, None, None, Some(4)],
        solve_mundane_grid(dim, rooms[b't' as usize].mundane_map, &mut mundane_buf),
    );
    assert_eq!(
        [None, None, None, None, None, None],
        solve_mundane_grid(dim, rooms[b'9' as usize].mundane_map, &mut mundane_buf),
    );
    assert_eq!(
        [None, None, Some(4), Some(4), None, None],
        solve_mundane_grid(dim, rooms[b'2' as usize].mundane_map, &mut mundane_buf),
    );
}

fn t_first_level_example() {
    let (mut rooms, room_ids, dim) = parse_rooms(EXAMPLE);
    let mut recursive_buf = RecursiveBuffers::default();
    let mut mundane_buf = MundaneBuffers::default();
    let mut stack = Vec::<(u8, u8, bool)>::new();
    stack.push((b'T', 8, false));
    // Reuse this for all stages - because this whole thing is single threaded.
    for &room_id in room_ids.iter() {
        let cost = solve_mundane_grid(dim, rooms[room_id as usize].mundane_map, &mut mundane_buf);
        rooms[room_id as usize].cost.push(cost);
    }
    // Solve the first level for all rooms.
    let mut cost_buf: Vec<[Option<usize>; 6]> = vec![[None; 6]; dim * dim];
    let room_id = b'T';
    let recursive_map = rooms[room_id as usize].recursive_map;
    cost_buf.clear();
    cost_buf.extend(recursive_map.iter().filter_map(|&t| {
        if t == b'\n' {
            None
        } else {
            Some(rooms[t as usize].cost[0])
        }
    }));
    let cost = solve_recursive_grid(dim, &cost_buf, &mut recursive_buf)[1].unwrap();
    assert_eq!(40, cost);
}

fn t_solution() {
    assert_eq!(19472200, solve(EXAMPLE));
    assert_eq!(918417571642790, solve(INPUT));
}

fn b_solution() {
    solve(std::hint::black_box(INPUT));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_12.txt");

const EXAMPLE: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;
