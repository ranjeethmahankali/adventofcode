#[cfg(test)]
mod test {
    use std::collections::HashSet;

    fn solve(input: &str) -> u32 {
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

    #[test]
    fn t_2019_day_24() {
        assert_eq!(solve(EXAMPLE), 2129920);
        assert_eq!(solve(INPUT), 25719471);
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
