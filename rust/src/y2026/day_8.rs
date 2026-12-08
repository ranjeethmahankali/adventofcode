use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn solve(input: &str, password_start: usize) -> String {
    let mut words = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1);
    let seed = words.next().unwrap();
    let [start, pass_len] = [0, 1].map(|_| words.next().unwrap().parse::<usize>().unwrap());
    let start = start + password_start;
    (start..(start + pass_len))
        .map(|mut i| {
            while i > seed.len() {
                // Find the n for which the sum of n natural numbers contains (i - seed_len).
                // That tells us which 'run' this index falls in.
                // (n(n + 1) / 2) + s = i; => n^2 + n + 2s = 2i => (sqrt(1 + 8(i - s)) - 1) / 2
                let sqrval = 1 + 8 * (i - seed.len());
                let sqrtval = usize::isqrt(sqrval);
                let run = ((sqrtval - 1) / 2) + if sqrtval * sqrtval == sqrval { 0 } else { 1 };
                let (lower, upper) = ((run * run - run) / 2, (run * run + run) / 2);
                debug_assert!(lower < (i - seed.len()) && upper >= (i - seed.len()));
                i = run + (upper + seed.len() - i);
            }
            &seed[(i - 1)..i]
        })
        .collect::<String>()
}

fn t_part_1() {
    assert_eq!("dceacbed", solve(EXAMPLE, 0));
    assert_eq!("qrchgnvjnqjhgnqr", solve(INPUT, 0));
}

fn t_part_2() {
    assert_eq!("edebcaac", solve(EXAMPLE, 100000000000000));
    assert_eq!("hgqnvjrchhjqrchg", solve(INPUT, 100000000000000));
}

fn b_part_1() {
    solve(std::hint::black_box(INPUT), 0);
}

fn b_part_2() {
    solve(std::hint::black_box(INPUT), 100000000000000);
}

const EXAMPLE: &str = "
Seed: abcde
Password start: 60
Password length: 8";

const INPUT: &str = include_str!("../../../inputs/2026/day_8.txt");
