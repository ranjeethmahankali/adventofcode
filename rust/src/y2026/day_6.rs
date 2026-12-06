/*!
--- Day 6: Obscured Airfield ---

Visibility from the storms is so bad that you don't even notice the towering control tower until you're almost right next to it. Although
there haven't been any planes in or out recently, an entire delivery of pixie dust is still here from one of the last planes that made it in.
Since it's not a very safe substance to handle, the Elves shoo you away while they transfer it to the train.

Because no planes are flying, the airfield staff are taking this opportunity to install a completely new airfield lighting system. The lighting
system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.

There's just one problem: the lighting system is currently all tangled up, and the Elves are having trouble untangling it. Fortunately, it
comes with an instruction manual (your puzzle input) which describes which lights are connected to which other lights.

For example, suppose you had the following instruction manual:

7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3

Each line of text contains the ID of a light, a dash, and then a comma-separated list of other light IDs that the first light is connected to.
So, the line 7-8 means "light 7 is connected to light 8", while the line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2"
(but says nothing about whether lights 7, 6, or 2 are connected with each other). Connections aren't directional; 1-2 means the same thing
as 2-1.

Visually, the above example unfolds into the following shape:

4--9--2
|  |  |
1--6--5
|  |  |
3--8--7

To begin, the Elves would like to know the ID of the light which is exactly in the middle of the grid. In the above example, the ID of the light
in the middle of the grid is 6.

Analyze the wire connections described in the instruction manual. What is the ID of the light which is exactly in the middle of the grid?

--- Part Two ---

Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance
apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the
correct orientation for the grid!

Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting
the lights with IDs 1, 2, and 3 at specific coordinates:

* The light with ID 1 goes at coordinates 47,30.
* The light with ID 2 goes at coordinates 29,59.
* The light with ID 3 goes at coordinates 56,35.

After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly
oriented.

In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID
3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and
3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list
above.)

Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?

--- Part Two ---

Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance
apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the
correct orientation for the grid!

Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting
the lights with IDs 1, 2, and 3 at specific coordinates:

* The light with ID 1 goes at coordinates 47,30.
* The light with ID 2 goes at coordinates 29,59.
* The light with ID 3 goes at coordinates 56,35.

After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly
oriented.

In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID
3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and
3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list
above.)

Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?
*/

use std::collections::VecDeque;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1_and_2];

/// Find the chain of edges, then do a sweep to the connected nodes to assign the coordinate
/// value. Return the largest coordinate seen.
fn sweep_coord(
    links: &[Link],
    positions: &mut [[i32; 2]],
    visited: &mut Vec<bool>,
    corner: usize,
    queue: &mut VecDeque<(usize, i32)>,
    coord: usize,
) -> i32 {
    // Tag chain of edge nodes.
    queue.push_back((corner, 0));
    visited.fill(false);
    visited[corner] = true;
    let mut next = links[corner].links[coord];
    loop {
        queue.push_back((next, 0));
        visited[next] = true;
        if links[next].count == 2 {
            break;
        }
        next = *links[next].links[..links[next].count]
            .iter()
            .find(|n| links[**n].count < 4 && !visited[**n])
            .expect("Cannot find next");
    }
    // Sweep the chain and assign coordinate.
    let mut cmax = 0i32;
    while let Some((n, c)) = queue.pop_front() {
        positions[n][coord] = c;
        cmax = cmax.max(c);
        if let Some(&next) = links[n].links[..links[n].count]
            .iter()
            .find(|n| !visited[**n])
        {
            queue.push_back((next, c + 1));
            visited[next] = true;
        }
    }
    cmax
}

#[derive(Default)]
struct Link {
    links: [usize; 4],
    count: usize,
}

fn link_lights(links: &mut Vec<Link>, left: usize, right: usize) {
    let n = 1 + left.max(right);
    if n > links.len() {
        links.resize_with(n, || Link::default());
    }
    let nleft = links[left].count;
    let nright = links[right].count;
    assert!(nleft < 4 && nright < 4);
    links[left].links[nleft] = right;
    links[right].links[nright] = left;
    links[left].count += 1;
    links[right].count += 1;
}

/// Solve the puzzle `input` for both parts 1 and 2. `placements` and `query` are for the second
/// part of the puzzle. Returns a tuple of solutions for parts 1 and 2. Solution for the second part
/// itself is a tuple of the coordinates of the queried light bulb.
fn solve(input: &str, placements: [(usize, i32, i32); 3], query: usize) -> (usize, (i32, i32)) {
    // Parse the strings into integers.
    let links = {
        let mut links = Vec::new();
        let mut bytes = input.trim().bytes().peekable();
        'parse_line: loop {
            // Parse the left integer.
            let mut left = 0usize;
            while let Some(c) = bytes.next()
                && c != b'-'
            {
                left = left * 10 + ((c - b'0') as usize);
            }
            loop {
                let mut right = 0usize;
                'parse_right: while let Some(c) = bytes.next() {
                    match c {
                        b',' => {
                            link_lights(&mut links, left, right);
                            break 'parse_right;
                        }
                        b'\n' => {
                            link_lights(&mut links, left, right);
                            continue 'parse_line;
                        }
                        c => right = right * 10 + ((c - b'0') as usize),
                    }
                }
                if bytes.peek().is_none() {
                    link_lights(&mut links, left, right);
                    break 'parse_line links;
                }
            }
        }
    };
    let mut positions = vec![[i32::MAX; 2]; links.len()];
    let mut visited = vec![false; links.len()];
    let corner = links
        .iter()
        .position(|n| n.count == 2)
        .expect("Cannot find a corner light");
    positions[corner] = [0, 0];
    visited[corner] = true;
    let mut queue = VecDeque::<(usize, i32)>::new();
    let [xmax, ymax] = [0, 1].map(|coord| {
        sweep_coord(
            &links,
            &mut positions,
            &mut visited,
            corner,
            &mut queue,
            coord,
        )
    });
    let light_middle = {
        let target = [(xmax + 1) / 2, (ymax + 1) / 2];
        positions
            .iter()
            .position(move |p| *p == target)
            .expect("Cannot find middle light")
    };
    let (id0, x0, y0) = placements[0];
    let (id1, mut x1, mut y1) = placements[1];
    let (id2, mut x2, mut y2) = placements[2];
    let [cx0, cy0] = positions[id0];
    let [mut cx1, mut cy1] = positions[id1];
    let [mut cx2, mut cy2] = positions[id2];
    (x1, y1, x2, y2) = (x1 - x0, y1 - y0, x2 - x0, y2 - y0);
    (cx1, cy1, cx2, cy2) = (cx1 - cx0, cy1 - cy0, cx2 - cx0, cy2 - cy0);
    let rotmat = [
        [1, 0, 0, 1],
        [-1, 0, 0, 1],
        [1, 0, 0, -1],
        [-1, 0, 0, -1],
        [0, 1, 1, 0],
        [0, -1, 1, 0],
        [0, 1, -1, 0],
        [0, -1, -1, 0],
    ]
    .iter()
    .find(|mat| {
        mat[0] * cx1 + mat[1] * cy1 == x1
            && mat[2] * cx1 + mat[3] * cy1 == y1
            && mat[0] * cx2 + mat[1] * cy2 == x2
            && mat[2] * cx2 + mat[3] * cy2 == y2
    })
    .expect("Cannot solve for rotation");
    let [mut qx, mut qy] = positions[query];
    qx -= cx0;
    qy -= cy0;
    let rqx = rotmat[0] * qx + rotmat[1] * qy;
    let rqy = rotmat[2] * qx + rotmat[3] * qy;
    (light_middle, (rqx + x0, rqy + y0))
}

fn t_part_1_and_2() {
    assert_eq!(
        (6, (12, 22)),
        solve(
            "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            [(1, 11, 20), (2, 10, 22), (3, 12, 20)],
            7
        )
    );
    assert_eq!(
        solve(INPUT, [(1, 47, 30), (2, 29, 59), (3, 56, 35),], 2026),
        (625, (43, 37))
    );
}

fn b_part_1_and_2() {
    solve(
        std::hint::black_box(INPUT),
        std::hint::black_box([(1, 47, 30), (2, 29, 59), (3, 56, 35)]),
        std::hint::black_box(2026),
    );
}

const INPUT: &str = include_str!("../../../inputs/2026/day_6.txt");
