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
        const NBS: [u32; 25] = {
            // At compile time.
            let mut out = [0u32; 25];
            let mut i = 0usize;
            while i < out.len() {
                out[i] = {
                    let nbs = [
                        (i.wrapping_sub(5), i / 5 > 0),
                        (i.wrapping_sub(1), i % 5 > 0),
                        (i.wrapping_add(1), i % 5 < 4),
                        (i.wrapping_add(5), i / 5 < 4),
                    ];
                    let mut ni = 0usize;
                    let mut mask = 0u32;
                    while ni < nbs.len() {
                        let (i, flag) = nbs[ni];
                        if flag {
                            mask |= 1 << i;
                        }
                        ni += 1;
                    }
                    mask
                };
                i += 1;
            }
            out
        };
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
            Some(0u32) => {}
            _ => state.push_front(0u32),
        }
        match state.back().copied() {
            Some(0u32) => {}
            _ => state.push_back(0u32),
        }
        state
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
        const NBS: [(u32, u32, u32); 25] = {
            // Done at compile time.
            let mut out = [(0u32, 0u32, 0u32); 25];
            let mut i = 0usize;
            while i < out.len() {
                out[i] = {
                    let middle = if i == 12 {
                        0u32
                    } else {
                        let nbs = [
                            (i.wrapping_sub(5), i / 5 > 0),
                            (i.wrapping_sub(1), i % 5 > 0),
                            (i.wrapping_add(1), i % 5 < 4),
                            (i.wrapping_add(5), i / 5 < 4),
                        ];
                        let mut ni = 0usize;
                        let mut mask = 0u32;
                        while ni < nbs.len() {
                            let (i, flag) = nbs[ni];
                            if flag {
                                mask |= 1 << i;
                            }
                            ni += 1;
                        }
                        mask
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
                };
                i += 1;
            }
            out
        };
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
        let before = std::time::Instant::now();
        assert_eq!(part_1(EXAMPLE), 2129920);
        assert_eq!(part_1(INPUT), 25719471);
        assert_eq!(part_2(EXAMPLE, 10), 99);
        assert_eq!(part_2(INPUT, 200), 1916);
        println!(
            "Elapsed: {} µs",
            (std::time::Instant::now() - before).as_micros()
        );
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
