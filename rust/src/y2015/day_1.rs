use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str) -> i32 {
    let input = input.trim().as_bytes();
    let mut remaining = input;
    let mut n = remaining.len();
    let mut low_bit_count = 0u32;
    if n & 1 != 0 {
        low_bit_count += (remaining[0] & 0x01) as u32;
        remaining = &remaining[1..];
    }
    n >>= 1;
    if n & 1 != 0 {
        low_bit_count += (u16::from_ne_bytes([remaining[0], remaining[1]]) & 0x0101).count_ones();
        remaining = &remaining[2..];
    }
    n >>= 1;
    if n & 1 != 0 {
        low_bit_count +=
            (u32::from_ne_bytes([remaining[0], remaining[1], remaining[2], remaining[3]])
                & 0x01010101)
                .count_ones();
        remaining = &remaining[4..];
    }
    low_bit_count += unsafe { remaining.as_chunks_unchecked::<8>() }
        .iter()
        .map(|bytes| (u64::from_ne_bytes(*bytes) & 0x0101010101010101).count_ones())
        .sum::<u32>();
    (input.len() as i32) - 2 * (low_bit_count as i32)
}

fn part_2(input: &str) -> u32 {
    let input = input.trim().as_bytes();
    let mut floor = 0i32;
    let mut counter = 0u32;
    let (c8, rest) = input.as_chunks::<8>();
    c8.iter()
        .find_map(|window| {
            if floor < 8 {
                for (i, b) in window.iter().enumerate() {
                    floor += if *b == b'(' { 1 } else { -1 };
                    if floor == -1 {
                        return Some(counter + i as u32 + 1);
                    }
                }
            } else {
                floor +=
                    8 - 2 * (u64::from_ne_bytes(*window) & 0x0101010101010101).count_ones() as i32;
            }
            counter += 8;
            None
        })
        .or_else(|| {
            for (i, b) in rest.iter().enumerate() {
                floor += if *b == b'(' { 1 } else { -1 };
                if floor == -1 {
                    return Some(counter + i as u32 + 1);
                }
            }
            None
        })
        .expect("Cannot solve part 2")
}

fn t_part_1() {
    assert_eq!(part_1("(())"), 0);
    assert_eq!(part_1("()()"), 0);
    assert_eq!(part_1("((("), 3);
    assert_eq!(part_1("(()(()("), 3);
    assert_eq!(part_1("))((((("), 3);
    assert_eq!(part_1("())"), -1);
    assert_eq!(part_1("))("), -1);
    assert_eq!(part_1(")))"), -3);
    assert_eq!(part_1(")())())"), -3);
    assert_eq!(part_1(INPUT), 74);
}

fn t_part_2() {
    assert_eq!(part_2(")"), 1);
    assert_eq!(part_2("()())"), 5);
    assert_eq!(part_2(INPUT), 1795);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const INPUT: &str = include_str!("../../../inputs/2015/day_1.txt");
