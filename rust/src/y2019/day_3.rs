/*!
--- Day 3: Crossed Wires ---

The gravity assist was successful, and you're well on your way to the Venus refuelling station. During the rush back on Earth, the fuel management system
wasn't completely installed, so that's next on the priority list.

Opening the front panel reveals a jumble of wires. Specifically, two wires are connected to a central port and extend outward on a grid. You trace the path
each wire takes as it leaves the central port, one wire per line of text (your puzzle input).

The wires twist and turn, but the two wires occasionally cross paths. To fix the circuit, you need to find the intersection point closest to the central port.
Because the wires are on a grid, use the Manhattan distance for this measurement. While the wires do technically cross right at the central port where they
both start, this point does not count, nor does a wire count as crossing with itself.

For example, if the first wire's path is R8,U5,L5,D3, then starting from the central port (o), it goes right 8, up 5, left 5, and finally down 3:

...........
...........
...........
....+----+.
....|....|.
....|....|.
....|....|.
.........|.
.o-------+.
...........

Then, if the second wire's path is U7,R6,D4,L4, it goes up 7, right 6, down 4, and left 4:

...........
.+-----+...
.|.....|...
.|..+--X-+.
.|..|..|.|.
.|.-X--+.|.
.|..|....|.
.|.......|.
.o-------+.
...........

These wires cross at two locations (marked X), but the lower-left one is closer to the central port: its distance is 3 + 3 = 6.

Here are a few more examples:

* R75,D30,R83,U83,L12,D49,R71,U7,L72
  U62,R66,U55,R34,D71,R55,D58,R83 = distance 159
* R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
  U98,R91,D20,R16,D67,R40,U7,R15,U6,R7 = distance 135

What is the Manhattan distance from the central port to the closest intersection?

--- Part Two ---

It turns out that this circuit is very timing-sensitive; you actually need to minimize the signal delay.

To do this, calculate the number of steps each wire takes to reach each intersection; choose the intersection where the sum of both wires' steps is lowest.
If a wire visits a position on the grid multiple times, use the steps value from the first time it visits that position when calculating the total value of a specific
intersection.

The number of steps a wire takes is the total number of grid squares the wire has entered to get to that location, including the intersection being
considered. Again consider the example from above:

...........
.+-----+...
.|.....|...
.|..+--X-+.
.|..|..|.|.
.|.-X--+.|.
.|..|....|.
.|.......|.
.o-------+.
...........

In the above example, the intersection closest to the central port is reached after 8+5+5+2 = 20 steps by the first wire and 7+6+4+3 = 20 steps by the
second wire for a total of 20+20 = 40 steps.

However, the top-right intersection is better: the first wire takes only 8+5+2 = 15 and the second wire takes only 7+6+2 = 15, a total of 15+15 = 30
steps.

Here are the best steps for the extra examples from above:

* R75,D30,R83,U83,L12,D49,R71,U7,L72
  U62,R66,U55,R34,D71,R55,D58,R83 = 610 steps
* R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
  U98,R91,D20,R16,D67,R40,U7,R15,U6,R7 = 410 steps

What is the fewest combined steps the wires must take to reach an intersection?

 */

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1_and_2];

#[derive(Debug)]
struct Segment {
    start: (i32, i32),
    horizontal: bool,
    len: i32,
    step_offset: usize,
}

impl Segment {
    pub fn bounds(&self) -> (i32, i32, i32) {
        match self.horizontal {
            true => {
                if self.len < 0 {
                    (self.start.1, self.start.0 + self.len, self.start.0)
                } else {
                    (self.start.1, self.start.0, self.start.0 + self.len)
                }
            }
            false => {
                if self.len < 0 {
                    (self.start.0, self.start.1 + self.len, self.start.1)
                } else {
                    (self.start.0, self.start.1, self.start.1 + self.len)
                }
            }
        }
    }

    pub fn end(&self) -> (i32, i32) {
        if self.horizontal {
            (self.start.0 + self.len, self.start.1)
        } else {
            (self.start.0, self.start.1 + self.len)
        }
    }
}

fn segments(input: &str) -> impl Iterator<Item = Segment> {
    let mut curpos = (0i32, 0i32);
    let mut offset = 0usize;
    input.split(',').map(move |word| {
        let (horizontal, sign) = match &word[..1] {
            "U" => (false, -1),
            "R" => (true, 1),
            "D" => (false, 1),
            "L" => (true, -1),
            _ => panic!("Invalid direction"),
        };
        let len = sign * word[1..].parse::<i32>().expect("Cannot parse length");
        let seg = Segment {
            start: curpos,
            horizontal,
            len,
            step_offset: offset,
        };
        curpos = seg.end();
        offset += len.unsigned_abs() as usize;
        seg
    })
}

fn intersect(a: &Segment, b: &Segment) -> Option<(i32, i32, usize, usize)> {
    match (a.horizontal, b.horizontal) {
        (true, false) => {
            let (ay, ax0, ax1) = a.bounds();
            let (bx, by0, by1) = b.bounds();
            if (by0..=by1).contains(&ay) && (ax0..=ax1).contains(&bx) {
                Some((
                    bx,
                    ay,
                    (bx - a.start.0).unsigned_abs() as usize,
                    (ay - b.start.1).unsigned_abs() as usize,
                ))
            } else {
                None
            }
        }
        (false, true) => {
            let (ax, ay0, ay1) = a.bounds();
            let (by, bx0, bx1) = b.bounds();
            if (ay0..=ay1).contains(&by) && (bx0..=bx1).contains(&ax) {
                Some((
                    ax,
                    by,
                    (by - a.start.1).unsigned_abs() as usize,
                    (ax - b.start.0).unsigned_abs() as usize,
                ))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn part_1_and_2(input: &str) -> (usize, usize) {
    let mut lines = input.trim().lines();
    let first = segments(lines.next().expect("First wire path")).collect::<Vec<_>>();
    let mut min_part_1 = usize::MAX;
    let mut min_part_2 = usize::MAX;
    for s2 in segments(lines.next().expect("Second wire path")) {
        for s1 in first.iter() {
            if let Some((x, y, offset_1, offset_2)) = intersect(s1, &s2) {
                // Not a real intersection.
                if x == 0 && y == 0 {
                    continue;
                }
                // Part 1's score.
                let l_direct = x.unsigned_abs() as usize + y.unsigned_abs() as usize;
                if l_direct < min_part_1 {
                    min_part_1 = l_direct;
                }
                // Part 2's score.
                let l_offset = (s1.step_offset) + s2.step_offset + offset_1 + offset_2;
                if l_offset < min_part_2 {
                    min_part_2 = l_offset;
                }
            }
        }
    }
    (min_part_1, min_part_2)
}

fn t_part_1_and_2() {
    assert_eq!(part_1_and_2(EXAMPLE_1), (6, 30));
    assert_eq!(part_1_and_2(EXAMPLE_2), (159, 610));
    assert_eq!(part_1_and_2(EXAMPLE_3), (135, 410));
    assert_eq!(part_1_and_2(INPUT), (2193, 63526));
}

fn b_part_1_and_2() {
    std::hint::black_box(part_1_and_2(std::hint::black_box(INPUT)));
}

const EXAMPLE_1: &str = "R8,U5,L5,D3
U7,R6,D4,L4";

const EXAMPLE_2: &str = "R75,D30,R83,U83,L12,D49,R71,U7,L72
U62,R66,U55,R34,D71,R55,D58,R83";

const EXAMPLE_3: &str = "R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
U98,R91,D20,R16,D67,R40,U7,R15,U6,R7";

const INPUT: &str = include_str!("../../../inputs/2019/day_3.txt");
