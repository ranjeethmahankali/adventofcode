/**/

use itertools::Itertools;
use std::collections::HashMap;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn count<'a>(
    record: &'a str,
    current_run: usize,
    runs: &'a [usize],
    cache: &mut HashMap<(&'a str, usize, &'a [usize]), usize>,
) -> usize {
    if let Some(cached) = cache.get(&(record, current_run, runs)) {
        return *cached;
    }
    let out = if runs.is_empty() {
        if record.contains('#') {
            return 0;
        } else {
            return 1;
        }
    } else if record.is_empty() {
        if current_run == runs[0] && runs.len() == 1 {
            return 1;
        } else {
            return 0;
        }
    } else if current_run > runs[0] {
        return 0;
    } else {
        match record.chars().next().unwrap() {
            '#' => count(&record[1..], current_run + 1, runs, cache),
            '.' if current_run == runs[0] => count(&record[1..], 0, &runs[1..], cache),
            '.' if current_run == 0 => count(&record[1..], 0, runs, cache),
            '.' if current_run < runs[0] => 0,
            '?' => {
                count(&record[1..], current_run + 1, runs, cache)
                    + if current_run == runs[0] {
                        count(&record[1..], 0, &runs[1..], cache)
                    } else if current_run == 0 {
                        count(&record[1..], 0, runs, cache)
                    } else {
                        0
                    }
            }
            _ => panic!("Invalid"),
        }
    };
    cache.insert((record, current_run, runs), out);
    out
}

fn part_1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| {
            let (rec, numstr) = line.split_once(' ').unwrap();
            count(
                rec,
                0,
                &numstr
                    .split(',')
                    .map(|nstr| nstr.parse::<usize>().unwrap())
                    .collect_vec(),
                &mut HashMap::<(&str, usize, &[usize]), usize>::new(),
            )
        })
        .sum()
}

fn part_2(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| {
            let (rec, numstr) = line.split_once(' ').unwrap();
            count(
                &std::iter::repeat_n(rec, 5).join("?"),
                0,
                &std::iter::repeat_n(numstr, 5)
                    .flat_map(|nums| nums.split(',').map(|nstr| nstr.parse::<usize>().unwrap()))
                    .collect_vec(),
                &mut HashMap::<(&str, usize, &[usize]), usize>::new(),
            )
        })
        .sum()
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 21);
    assert_eq!(part_1(INPUT), 7260);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 525152);
    assert_eq!(part_2(INPUT), 1909291258644);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
???.### 1,1,3
.??..??...?##. 1,1,3
?#?#?#?#?#?#?#? 1,3,1,6
????.#...#... 4,1,1
????.######..#####. 1,6,5
?###???????? 3,2,1
";

const INPUT: &str = include_str!("../../../inputs/2023/day_12.txt");
