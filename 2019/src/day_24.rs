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
        loop {
            state = {
                let mut next = 0u32;
                for i in 0u32..25 {
                    let (row, col) = (i / 5, i % 5);
                    let nbs = [
                        (i.wrapping_sub(5), row > 0),
                        (i.wrapping_sub(1), col > 0),
                        (i.wrapping_add(1), col < 4),
                        (i.wrapping_add(5), row < 4),
                    ]
                    .iter()
                    .filter_map(|(i, flag)| if *flag { Some(*i) } else { None })
                    .fold(0u32, |mask, i| mask | (1 << i));
                    match ((nbs & state).count_ones(), (state >> i) & 1) {
                        (1, _) | (2, 0) => next |= 1 << i,
                        _ => next &= !(1 << i),
                    }
                }
                next
            };
            if !set.insert(state) {
                break state;
            }
        }
    }

    #[test]
    fn t_2019_day_24() {
        assert_eq!(solve(EXAMPLE), 2129920);
        assert_eq!(solve(INPUT), 2129920);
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
