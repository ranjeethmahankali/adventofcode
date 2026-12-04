use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1];
pub const BENCHES: &[Case] = cases![b_part_1];

fn solve(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| -> usize {
            let (goal, line) = line
                .strip_prefix('[')
                .expect("Line doesn't start with a square brace")
                .split_once(']')
                .expect("Cannot find closing bracket");
            let goal = goal.chars().enumerate().fold(0u16, |mask, (i, c)| {
                if c == '#' { mask | (1u16 << i) } else { mask }
            });
            let switches: Box<[u16]> = line
                .trim()
                .split_ascii_whitespace()
                .take_while(|w| w.starts_with('('))
                .map(|nums| {
                    nums.trim_matches(&['(', ')'])
                        .split(',')
                        .fold(0u16, |acc, n| {
                            let n = n.parse::<usize>().expect("Cannot parse usize from str");
                            acc | (1u16 << n)
                        })
                })
                .collect();
            (0..(1u16 << switches.len()))
                .filter(|pressed| {
                    goal == switches.iter().enumerate().fold(0u16, |acc, (i, s)| {
                        if (pressed & (1u16 << i)) != 0 {
                            acc ^ *s
                        } else {
                            acc
                        }
                    })
                })
                .map(|pressed| pressed.count_ones())
                .min()
                .expect("No solution found") as usize
        })
        .sum()
}

fn t_part_1() {
    assert_eq!(solve(EXAMPLE), 7);
    assert_eq!(solve(INPUT), 527);
}

fn b_part_1() {
    std::hint::black_box(solve(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

const INPUT: &str = include_str!("../../../inputs/2025/day_10.txt");
