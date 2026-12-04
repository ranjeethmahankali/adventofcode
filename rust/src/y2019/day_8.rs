/*!
--- Day 8: Space Image Format ---

The Elves' spirits are lifted when they realize you have an opportunity to reboot one of their Mars rovers, and so
they are curious if you would spend a brief sojourn on Mars. You land your ship near the rover.

When you reach the rover, you discover that it's already in the process of rebooting! It's just waiting for
someone to enter a BIOS password. The Elf responsible for the rover takes a picture of the password (your
puzzle input) and sends it to you via the Digital Sending Network.

Unfortunately, images sent via the Digital Sending Network aren't encoded with any normal encoding; instead,
they're encoded in a special Space Image Format. None of the Elves seem to remember why this is the case.
They send you the instructions to decode it.

Images are sent as a series of digits that each represent the color of a single pixel. The digits fill each row of the
image left-to-right, then move downward to the next row, filling rows top-to-bottom until every pixel of the
image is filled.

Each image actually consists of a series of identically-sized layers that are filled in this way. So, the first digit
corresponds to the top-left pixel of the first layer, the second digit corresponds to the pixel to the right of that
on the same layer, and so on until the last digit, which corresponds to the bottom-right pixel of the last layer.

For example, given an image 3 pixels wide and 2 pixels tall, the image data 123456789012 corresponds to the
following image layers:

Layer 1: 123
         456

Layer 2: 789
         012

The image you received is 25 pixels wide and 6 pixels tall.

To make sure the image wasn't corrupted during transmission, the Elves would like you to find the layer that
contains the fewest 0 digits. On that layer, what is the number of 1 digits multiplied by the number of 2 digits?
 */

use itertools::Itertools;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str, (width, height): (usize, usize)) -> usize {
    let image = input.trim().as_bytes();
    assert_eq!(
        image.len() % (width * height),
        0,
        "Image doesn't divide evenly into layers"
    );
    let (ones, twos) = image
        .chunks_exact(width * height)
        .min_by_key(|layer| layer.iter().filter(|&c| *c == b'0').count())
        .expect("Cannot find the layer")
        .iter()
        .fold(
            (0usize, 0usize),
            |(ones, twos): (usize, usize), c| match c {
                b'1' => (ones + 1, twos),
                b'2' => (ones, twos + 1),
                _ => (ones, twos),
            },
        );
    ones * twos
}

fn part_2(input: &str, (width, height): (usize, usize)) -> String {
    let image = input.trim().as_bytes();
    let layer_size = width * height;
    (0..layer_size)
        .map(|pix| {
            image
                .iter()
                .copied()
                .skip(pix)
                .step_by(layer_size)
                .find(|p| *p != b'2')
                .unwrap_or(b' ')
        })
        .chunks(width)
        .into_iter()
        .map(|row| {
            row.map(|c| match c {
                b'1' => 'X',
                _ => ' ',
            })
            .collect::<String>()
            .trim()
            .to_string()
        })
        .join("\n")
}

fn t_part_1() {
    assert_eq!(part_1(INPUT, (25, 6)), 1360);
}

fn t_part_2() {
    assert_eq!(
        part_2(INPUT, (25, 6)),
        "
XXXX XXX  X  X  XX  XXX
X    X  X X  X X  X X  X
XXX  X  X X  X X  X X  X
X    XXX  X  X XXXX XXX
X    X    X  X X  X X X
X    X     XX  X  X X  X
"
        .trim()
    );
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT), (25, 6)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT), (25, 6)));
}

const INPUT: &str = include_str!("../../../inputs/2019/day_8.txt");
