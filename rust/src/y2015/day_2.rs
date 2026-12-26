/*!
--- Day 2: I Was Told There Would Be No Math ---

The elves are running low on wrapping paper, and so they need to submit an order for more. They have a list of the dimensions (length l,
width w, and height h) of each present, and only want to order exactly as much as they need.

Fortunately, every present is a box (a perfect right rectangular prism), which makes calculating the required wrapping paper for each gift a
little easier: find the surface area of the box, which is 2*l*w + 2*w*h + 2*h*l. The elves also need a little extra paper for each present: the
area of the smallest side.

For example:

* A present with dimensions 2x3x4 requires 2*6 + 2*12 + 2*8 = 52 square feet of wrapping paper plus 6 square feet of slack, for a total
 of 58 square feet.
* A present with dimensions 1x1x10 requires 2*1 + 2*10 + 2*10 = 42 square feet of wrapping paper plus 1 square foot of slack, for a
 total of 43 square feet.

All numbers in the elves' list are in feet. How many total square feet of wrapping paper should they order?

--- Part Two ---

The elves are also running low on ribbon. Ribbon is all the same width, so they only have to worry about the length they need to order,
which they would again like to be exact.

The ribbon required to wrap a present is the shortest distance around its sides, or the smallest perimeter of any one face. Each present also
requires a bow made out of ribbon as well; the feet of ribbon required for the perfect bow is equal to the cubic feet of volume of the
present. Don't ask how they tie the bow, though; they'll never tell.

For example:

* A present with dimensions 2x3x4 requires 2+2+3+3 = 10 feet of ribbon to wrap the present plus 2*3*4 = 24 feet of ribbon for the bow,
 for a total of 34 feet.
* A present with dimensions 1x1x10 requires 1+1+1+1 = 4 feet of ribbon to wrap the present plus 1*1*10 = 10 feet of ribbon for the bow,
 for a total of 14 feet.

How many total feet of ribbon should they order?
*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_solve];
pub const BENCHES: &[Case] = cases![b_solve];

fn solve(input: &str) -> (u32, u32) {
    let (mut paper, mut ribbon, mut dims, mut idim, mut current) =
        (0u32, 0u32, [0u32; 3], 0usize, 0u32);
    for c in input.trim().bytes() {
        match c {
            b'x' => {
                dims[idim] = current;
                idim += 1;
                current = 0;
            }
            b'\n' => {
                dims[idim] = current;
                idim = 0;
                current = 0;
                let ab = dims[0] * dims[1];
                let bc = dims[1] * dims[2];
                let ca = dims[2] * dims[0];
                paper += 2 * (ab + bc + ca) + ab.min(bc).min(ca);
                ribbon += 2 * (dims[0] + dims[1] + dims[2] - dims[0].max(dims[1]).max(dims[2]))
                    + dims[0] * dims[1] * dims[2];
            }
            _ => {
                current = current * 10 + (c - b'0') as u32;
            }
        }
    }
    dims[idim] = current;
    let ab = dims[0] * dims[1];
    let bc = dims[1] * dims[2];
    let ca = dims[2] * dims[0];
    paper += 2 * (ab + bc + ca) + ab.min(bc).min(ca);
    ribbon += 2 * (dims[0] + dims[1] + dims[2] - dims[0].max(dims[1]).max(dims[2]))
        + dims[0] * dims[1] * dims[2];
    (paper, ribbon)
}

fn t_solve() {
    assert_eq!(solve("2x3x4"), (58, 34));
    assert_eq!(solve("1x1x10"), (43, 14));
    assert_eq!(solve(INPUT), (1598415, 3812909));
}

fn b_solve() {
    std::hint::black_box(solve(std::hint::black_box(INPUT)));
}

const INPUT: &str = include_str!("../../../inputs/2015/day_2.txt");
