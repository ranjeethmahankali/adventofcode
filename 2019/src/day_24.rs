#[cfg(test)]
mod test {
    use itertools::Itertools;
    use std::collections::{HashSet, VecDeque};

    fn part_1(input: &str) -> u32 {
        let mut state = input
            .trim()
            .lines()
            .flat_map(|line| line.as_bytes().iter())
            .enumerate()
            .fold(0u32, |state, (i, byte)| match byte {
                b'.' => state,
                b'#' => state | (1 << i),
                _ => panic!("Unrecognized character"),
            });
        let mut set: HashSet<u32> = HashSet::with_capacity(512);
        debug_assert!(set.insert(state));
        const NBS: [u32; 25] = [
            34, 69, 138, 276, 520, 1089, 2210, 4420, 8840, 16656, 34848, 70720, 141440, 282880,
            532992, 1115136, 2263040, 4526080, 9052160, 17055744, 2129920, 5308416, 10616832,
            21233664, 8912896,
        ];
        loop {
            state = NBS.iter().enumerate().fold(0u32, |next, (i, nbs)| {
                match ((nbs & state).count_ones(), (state >> i) & 1) {
                    (1, _) | (2, 0) => next | (1 << i),
                    _ => next & !(1 << i),
                }
            });
            if !set.insert(state) {
                break state;
            }
        }
    }

    fn ensure_padding(mut state: VecDeque<u32>) -> VecDeque<u32> {
        match state.front().copied() {
            Some(032) => {}
            _ => state.push_front(0u32),
        }
        match state.back().copied() {
            Some(0u32) => {}
            _ => state.push_back(0u32),
        }
        state
    }

    fn _compute_nbs() {
        println!(
            "const NBS: [(u32, u32, u32); 25] = {:?};",
            (0u32..25)
                .map(|i| {
                    let middle = if i == 12 {
                        0u32
                    } else {
                        [
                            (i.wrapping_sub(5), i / 5 > 0),
                            (i.wrapping_sub(1), i % 5 > 0),
                            (i.wrapping_add(1), i % 5 < 4),
                            (i.wrapping_add(5), i / 5 < 4),
                        ]
                        .iter()
                        .filter_map(|(i, flag)| if *flag { Some(*i) } else { None })
                        .fold(0u32, |mask, i| mask | (1 << i))
                    };
                    let left = match i {
                        7 => 0b_11111_u32,
                        11 => 0b_00001_00001_00001_00001_00001_u32,
                        13 => 0b_10000_10000_10000_10000_10000_u32,
                        17 => 0b_11111_u32 << 20,
                        _ => 0u32,
                    };
                    let right = match i {
                        0 => 0b_10_00100_00000_u32,   // top left corner.
                        4 => 0b_1000_00100_00000_u32, // top right.
                        20 => 0b_100_00010_u32 << 10, // bottom left.
                        24 => 0b_100_01000_u32 << 10, // bottom right.
                        1 | 2 | 3 => 1u32 << 7,       // top.
                        5 | 10 | 15 => 1u32 << 11,    // left.
                        9 | 14 | 19 => 1u32 << 13,    // right.
                        21 | 22 | 23 => 1u32 << 17,   // bottom.
                        _ => 0u32,
                    };
                    (left, middle & !(1 << 12), right)
                })
                .collect::<Vec<_>>()
        );
    }

    fn _print_state(state: &VecDeque<u32>) {
        println!(
            "{}\n--------------------\n",
            (0..5)
                .map(|row| {
                    state
                        .iter()
                        .map(|s| {
                            let s = 0b_11111 & (s >> (row * 5));
                            (0..5)
                                .map(|col| {
                                    if row == 2 && col == 2 {
                                        '?'
                                    } else if ((s >> col) & 1) != 0 {
                                        '#'
                                    } else {
                                        '.'
                                    }
                                })
                                .collect::<String>()
                        })
                        .join(" ")
                })
                .join("\n")
        );
    }

    fn part_2(input: &str, iters: usize) -> usize {
        let mut state = {
            let mut out = VecDeque::<u32>::with_capacity(256);
            out.push_back(
                input
                    .trim()
                    .lines()
                    .flat_map(|line| line.as_bytes().iter())
                    .enumerate()
                    .fold(0u32, |state, (i, byte)| match byte {
                        b'.' => state,
                        b'#' => state | (1 << i),
                        _ => panic!("Unrecognized character"),
                    }),
            );
            ensure_padding(out)
        };
        const NBS: [(u32, u32, u32); 25] = [
            (0, 34, 2176),
            (0, 69, 128),
            (0, 138, 128),
            (0, 276, 128),
            (0, 520, 8320),
            (0, 1089, 2048),
            (0, 2210, 0),
            (31, 324, 0),
            (0, 8840, 0),
            (0, 16656, 8192),
            (0, 34848, 2048),
            (1082401, 66624, 0),
            (0, 0, 0),
            (17318416, 278784, 0),
            (0, 532992, 8192),
            (0, 1115136, 2048),
            (0, 2263040, 0),
            (32505856, 4521984, 0),
            (0, 9052160, 0),
            (0, 17055744, 8192),
            (0, 2129920, 133120),
            (0, 5308416, 131072),
            (0, 10616832, 131072),
            (0, 21233664, 131072),
            (0, 8912896, 139264),
        ];
        let mut next = VecDeque::<u32>::new();
        for _ in 0..iters {
            next.clear();
            next.extend(
                state
                    .iter()
                    .tuple_windows()
                    .map(|(lstate, mstate, rstate)| {
                        NBS.iter()
                            .enumerate()
                            .fold(0u32, |next, (i, (lnbs, mnbs, rnbs))| {
                                let nb_count = (lnbs & lstate).count_ones()
                                    + (mnbs & mstate).count_ones()
                                    + (rnbs & rstate).count_ones();
                                match (nb_count, (mstate >> i) & 1) {
                                    (1, _) | (2, 0) => next | (1 << i),
                                    _ => next & !(1 << i),
                                }
                            })
                    }),
            );
            next.push_front({
                let (mstate, rstate) = (state[0], state[1]);
                NBS.iter()
                    .enumerate()
                    .fold(0u32, |next, (i, (_, mnbs, rnbs))| {
                        let nb_count = (mnbs & mstate).count_ones() + (rnbs & rstate).count_ones();
                        match (nb_count, (mstate >> i) & 1) {
                            (1, _) | (2, 0) => next | (1 << i),
                            _ => next & !(1 << i),
                        }
                    })
            });
            next.push_back({
                let (lstate, mstate) = (state[state.len() - 2], state[state.len() - 1]);
                NBS.iter()
                    .enumerate()
                    .fold(0u32, |next, (i, (lnbs, mnbs, _))| {
                        let nb_count = (lnbs & lstate).count_ones() + (mnbs & mstate).count_ones();
                        match (nb_count, (mstate >> i) & 1) {
                            (1, _) | (2, 0) => next | (1 << i),
                            _ => next & !(1 << i),
                        }
                    })
            });
            next = ensure_padding(next);
            std::mem::swap(&mut state, &mut next);
        }
        state.iter().map(|s| s.count_ones() as usize).sum()
    }

    #[test]
    fn t_2019_day_24() {
        assert_eq!(part_1(EXAMPLE), 2129920);
        assert_eq!(part_1(INPUT), 25719471);
        assert_eq!(part_2(EXAMPLE, 10), 99);
        assert_eq!(part_2(INPUT, 200), 99);
    }

    const INPUT: &str = "
#.#..
.#.#.
#...#
.#..#
##.#.";

    const EXAMPLE: &str = "
....#
#..#.
#..##
..#..
#....";
}
