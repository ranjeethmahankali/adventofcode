#[cfg(test)]
mod test {

    enum Op {
        Add,
        Multiply,
    }

    fn part_1(input: &str) -> usize {
        let (nums_str, ops_str) = input
            .trim()
            .rsplit_once("\n")
            .expect("Cannot split the last line");
        let ops = ops_str
            .trim()
            .split_ascii_whitespace()
            .map(|op| match op.trim() {
                "*" => Op::Multiply,
                "+" => Op::Add,
                _ => panic!("Unrecognized op"),
            })
            .collect::<Box<[Op]>>();
        nums_str
            .trim()
            .lines()
            .fold(
                ops.iter()
                    .map(|op| match op {
                        Op::Add => 0usize,
                        Op::Multiply => 1usize,
                    })
                    .collect::<Box<[usize]>>(),
                move |mut acc, line| {
                    for ((dst, num_str), op) in acc
                        .iter_mut()
                        .zip(line.split_ascii_whitespace())
                        .zip(ops.iter())
                    {
                        let num = num_str.parse::<usize>().expect("Cannot parse integer");
                        *dst = match op {
                            Op::Add => *dst + num,
                            Op::Multiply => *dst * num,
                        };
                    }
                    acc
                },
            )
            .iter()
            .sum()
    }

    fn part_2(input: &str) -> usize {
        let (nums_str, ops_str) = input
            .trim()
            .rsplit_once("\n")
            .expect("Cannot split the last line");
        let mut ops = ops_str
            .trim()
            .split_ascii_whitespace()
            .map(|op| match op.trim() {
                "*" => Op::Multiply,
                "+" => Op::Add,
                _ => panic!("Unrecognized op"),
            });
        // let mut line_iters = nums_str
        //     .trim()
        //     .lines()
        //     .map(|line| line.as_bytes().iter())
        //     .collect::<Vec<_>>();
        // ops.fold(0usize, |total, op| {

        // });
        let lines = nums_str
            .trim()
            .lines()
            .map(|line| line.as_bytes())
            .collect::<Vec<&[u8]>>();
        let cols = lines
            .iter()
            .map(|line| line.len())
            .max()
            .expect("Cannto compute the number of columns");
        let mut nums: Vec<usize> = Vec::new();
        let mut total = 0usize;
        for col in 0..cols {
            if let Some(num) = lines
                .iter()
                .map(|line| line.get(col).copied().unwrap_or(b' '))
                .fold(None, |num_opt: Option<usize>, digit| match digit {
                    b' ' => num_opt,
                    digit => match num_opt {
                        Some(n) => Some(n * 10 + (digit - b'0') as usize),
                        None => Some((digit - b'0') as usize),
                    },
                })
            {
                nums.push(num);
            } else {
                total += match ops.next() {
                    Some(op) => match op {
                        Op::Add => nums.drain(..).reduce(|a, b| a + b),
                        Op::Multiply => nums.drain(..).reduce(|a, b| a * b),
                    },
                    None => panic!("Operation expected, not found"),
                }
                .expect("Unable to compute the result");
            }
        }
        if !nums.is_empty() {
            total += match ops.next() {
                Some(op) => match op {
                    Op::Add => nums.drain(..).reduce(|a, b| a + b),
                    Op::Multiply => nums.drain(..).reduce(|a, b| a * b),
                },
                None => panic!("Operation expected, not found"),
            }
            .expect("Unable to compute the result");
        }
        total
    }

    #[test]
    fn t_part_1() {
        assert_eq!(part_1(EXAMPLE), 4277556);
        assert_eq!(part_1(INPUT), 4771265398012);
    }

    #[test]
    fn t_part_2() {
        assert_eq!(part_2(EXAMPLE), 3263827);
        assert_eq!(part_2(INPUT), 10695785245101);
    }

    const EXAMPLE: &str = "
123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +";

    const INPUT: &str = include_str!("day_6_input.txt");
}
