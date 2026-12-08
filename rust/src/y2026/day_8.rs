use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1];
pub const BENCHES: &[Case] = cases![b_part_1];

fn part_1(input: &str) -> String {
    let mut words = input.trim().lines().map(|line| {
        let (_left, right) = line.split_once(": ").expect("Cannot split input line");
        right
    });
    let mut pass = words
        .next()
        .expect("Cannot read seed")
        .bytes()
        .collect::<Vec<_>>();
    let [start, passlen] = [0, 1].map(|_| {
        words
            .next()
            .expect("Cannot read password start")
            .parse::<usize>()
            .expect("Cannot parse integer")
    });
    let target_len = start + passlen;
    let mut i = 0;
    while pass.len() < target_len {
        let before = pass.len();
        pass.extend_from_within(i..(2 * i + 1));
        pass[before..].reverse();
        i += 1;
    }
    pass.rotate_left(start - 1);
    pass.truncate(passlen);
    String::from_utf8(pass).expect("Cannot convert string")
}

fn t_part_1() {
    assert_eq!("dceacbed", part_1(EXAMPLE));
    assert_eq!("qrchgnvjnqjhgnqr", part_1(INPUT));
}

fn b_part_1() {
    part_1(std::hint::black_box(INPUT));
}

const EXAMPLE: &str = "
Seed: abcde
Password start: 60
Password length: 8";

const INPUT: &str = include_str!("../../../inputs/2026/day_8.txt");
