/*!
--- Day 1: Trebuchet?! ---

Something is wrong with global snow production, and you've been
selected to take a look. The Elves have even given you a map; on it,
they've used stars to mark the top fifty locations that are likely to
be having problems.

You've been doing this long enough to know that to restore snow
operations, you need to check all fifty stars by December 25th.

Collect stars by solving puzzles. Two puzzles will be made available
on each day in the Advent calendar; the second puzzle is unlocked when
you complete the first. Each puzzle grants one star. Good luck!

You try to ask why they can't just use a weather machine ("not
powerful enough") and where they're even sending you ("the sky") and
why your map looks mostly blank ("you sure ask a lot of questions")
and hang on did you just say the sky ("of course, where do you think
snow comes from") when you realize that the Elves are already loading
you into a trebuchet ("please hold still, we need to strap you in").

As they're making the final adjustments, they discover that their
calibration document (your puzzle input) has been amended by a very
young Elf who was apparently just excited to show off her art
skills. Consequently, the Elves are having trouble reading the values
on the document.

The newly-improved calibration document consists of lines of text;
each line originally contained a specific calibration value that the
Elves now need to recover. On each line, the calibration value can be
found by combining the first digit and the last digit (in that order)
to form a single two-digit number.

For example:

1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet

In this example, the calibration values of these four lines are 12,
38, 15, and 77. Adding these together produces 142.

Consider your entire calibration document. What is the sum of all of
the calibration values?

--- Part Two ---

Your calculation isn't quite right. It looks like some of the digits
are actually spelled out with letters: one, two, three, four, five,
six, seven, eight, and nine also count as valid "digits".

Equipped with this new information, you now need to find the real
first and last digit on each line. For example:

two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen

In this example, the calibration values are 29, 83, 13, 24, 42, 14,
and 76. Adding these together produces 281.

What is the sum of all of the calibration values?
 */

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str) -> usize {
    let input = input.trim();
    let mut total = 0;
    for line in input.lines() {
        let mut digits: String = line
            .chars()
            .filter_map(|c| if c.is_ascii_digit() { Some(c) } else { None })
            .collect();
        let mut numstr: String = String::new();
        numstr.push(digits.chars().next().unwrap());
        numstr.push(digits.pop().unwrap());
        let num: usize = numstr.parse().unwrap();
        total += num;
    }
    total
}

fn part_2(input: &str) -> usize {
    let input = input.trim();
    const SPELLED: [(&str, usize); 18] = [
        ("1", 1),
        ("2", 2),
        ("3", 3),
        ("4", 4),
        ("5", 5),
        ("6", 6),
        ("7", 7),
        ("8", 8),
        ("9", 9),
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
    ];
    let mut total = 0usize;
    for line in input.lines() {
        let mut leftpos = line.len();
        let mut rightpos = 0usize;
        let mut leftnum = 0usize;
        let mut rightnum = 0usize;
        for (numstr, num) in SPELLED {
            if let Some(i) = line.find(numstr) {
                if i < leftpos || (i == 0 && leftnum == 0) {
                    leftpos = i;
                    leftnum = num;
                }
                if i > rightpos || (i == 0 && rightnum == 0) {
                    rightpos = i;
                    rightnum = num;
                }
            }
            if let Some(i) = line.rfind(numstr) {
                if i < leftpos || (i == 0 && leftnum == 0) {
                    leftpos = i;
                    leftnum = num;
                }
                if i > rightpos || (i == 0 && rightnum == 0) {
                    rightpos = i;
                    rightnum = num;
                }
            }
        }
        let val = leftnum * 10 + rightnum;
        total += val;
    }
    total
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 142);
    assert_eq!(part_1(INPUT), 54968);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE_2), 281);
    assert_eq!(part_2(INPUT), 54094);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet
";

const EXAMPLE_2: &str = "two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen";

const INPUT: &str = include_str!("../../../inputs/2023/day_1.txt");
