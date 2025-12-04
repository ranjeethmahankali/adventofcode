#[cfg(test)]
mod test {

    fn run_prog(mut prog: Box<[usize]>, args: Option<(usize, usize)>) -> usize {
        // Make the specified adjustments.
        if let Some((a, b)) = args {
            prog[1] = a;
            prog[2] = b;
        }
        let mut ip = 0usize;
        while ip < prog.len() {
            match prog[ip] {
                99 => break,
                1 => prog[prog[ip + 3]] = prog[prog[ip + 1]] + prog[prog[ip + 2]],
                2 => prog[prog[ip + 3]] = prog[prog[ip + 1]] * prog[prog[ip + 2]],
                _ => panic!("Invalid op code"),
            };
            ip += 4;
        }
        prog[0]
    }

    fn part_1(input: &str, adjust: Option<(usize, usize)>) -> usize {
        run_prog(
            input
                .trim()
                .split(',')
                .map(|nstr| nstr.trim().parse::<usize>().expect("Cannot parse integer"))
                .collect(),
            adjust,
        )
    }

    fn part_2(input: &str) -> usize {
        let prog: Box<[usize]> = input
            .trim()
            .split(',')
            .map(|nstr| nstr.trim().parse::<usize>().expect("Cannot parse integer"))
            .collect();
        for a in 0..=99 {
            for b in 0..=99 {
                if 19690720 == run_prog(prog.clone(), Some((a, b))) {
                    return a * 100 + b;
                }
            }
        }
        panic!("Can't find a solution")
    }

    #[test]
    fn t_part_1() {
        assert_eq!(part_1(EXAMPLE, None), 3500);
        assert_eq!(part_1("1,0,0,0,99", None), 2);
        assert_eq!(part_1("2,3,0,3,99", None), 2);
        assert_eq!(part_1("2,4,4,5,99,0", None), 2);
        assert_eq!(part_1("1,1,1,4,99,5,6,0,99", None), 30);
        assert_eq!(part_1(INPUT, Some((12, 2))), 2842648);
    }

    #[test]
    fn t_perf() {
        assert_eq!(part_2(INPUT), 9074);
    }

    const EXAMPLE: &str = "1,9,10,3,2,3,11,0,99,30,40,50";
    const INPUT: &str = "1,0,0,3,1,1,2,3,1,3,4,3,1,5,0,3,2,10,1,19,1,19,6,23,2,13,23,27,1,27,13,31,1,9,31,35,1,35,9,39,1,39,5,43,2,6,43,47,1,47,6,51,2,51,9,55,2,55,13,59,1,59,6,63,1,10,63,67,2,67,9,71,2,6,71,75,1,75,5,79,2,79,10,83,1,5,83,87,2,9,87,91,1,5,91,95,2,13,95,99,1,99,10,103,1,103,2,107,1,107,6,0,99,2,14,0,0";
}
