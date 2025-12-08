/*!
--- Day 6: Trash Compactor ---

After helping the Elves in the kitchen, you were taking a break and helping them re-enact a movie scene when
you over-enthusiastically jumped into the garbage chute!

A brief fall later, you find yourself in a garbage smasher. Unfortunately, the door's been magnetically sealed.

As you try to find a way out, you are approached by a family of cephalopods! They're pretty sure they can get
the door open, but it will take some time. While you wait, they're curious if you can help the youngest
cephalopod with her math homework.

Cephalopod math doesn't look that different from normal math. The math worksheet (your puzzle input) consists
of a list of problems; each problem has a group of numbers that need to be either added (+) or multiplied (*)
together.

However, the problems are arranged a little strangely; they seem to be presented next to each other in a very
long horizontal list. For example:

123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +

Each problem's numbers are arranged vertically; at the bottom of the problem is the symbol for the operation
that needs to be performed. Problems are separated by a full column of only spaces. The left/right alignment of
numbers within each problem can be ignored.

So, this worksheet contains four problems:

* 123 * 45 * 6 = 33210
* 328 + 64 + 98 = 490
* 51 * 387 * 215 = 4243455
* 64 + 23 + 314 = 401

To check their work, cephalopod students are given the grand total of adding together all of the answers to the
individual problems. In this worksheet, the grand total is 33210 + 490 + 4243455 + 401 = 4277556.

Of course, the actual worksheet is much wider. You'll need to make sure to unroll it completely so that you can
read the problems clearly.

Solve the problems on the math worksheet. What is the grand total found by adding together all of the answers
to the individual problems?

--- Part Two ---

The big cephalopods come back to check on how things are going. When they see that your grand total doesn't
match the one expected by the worksheet, they realize they forgot to explain how to read cephalopod math.

Cephalopod math is written right-to-left in columns. Each number is given in its own column, with the most
significant digit at the top and the least significant digit at the bottom. (Problems are still separated with a
column consisting only of spaces, and the symbol at the bottom of the problem is still the operator to use.)

Here's the example worksheet again:

123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +

Reading the problems right-to-left one column at a time, the problems are now quite different:

* The rightmost problem is 4 + 431 + 623 = 1058
* The second problem from the right is 175 * 581 * 32 = 3253600
* The third problem from the right is 8 + 248 + 369 = 625
* Finally, the leftmost problem is 356 * 24 * 1 = 8544

Now, the grand total is 1058 + 3253600 + 625 + 8544 = 3263827.

Solve the problems on the math worksheet again. What is the grand total found by adding together all of the
answers to the individual problems?
*/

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
        let mut line_iters = nums_str
            .trim()
            .lines()
            .map(|line| line.as_bytes().iter())
            .collect::<Box<[_]>>();
        ops_str
            .trim()
            .split_ascii_whitespace()
            .map(|op| match op.trim() {
                "*" => Op::Multiply,
                "+" => Op::Add,
                _ => panic!("Unrecognized op"),
            })
            .fold(0usize, |total, op| {
                let mut out = match op {
                    Op::Add => 0usize,
                    Op::Multiply => 1usize,
                };
                while let Some(num) = line_iters
                    .iter_mut()
                    .map(|liter| liter.next().copied().unwrap_or(b' '))
                    .fold(None, |num_opt: Option<usize>, digit| match digit {
                        b' ' => num_opt,
                        digit => match num_opt {
                            Some(n) => Some(n * 10 + (digit - b'0') as usize),
                            None => Some((digit - b'0') as usize),
                        },
                    })
                {
                    match op {
                        Op::Add => out += num,
                        Op::Multiply => out *= num,
                    }
                }
                total + out
            })
    }

    #[test]
    fn t_2025_day_6() {
        let before = std::time::Instant::now();
        assert_eq!(part_1(EXAMPLE), 4277556);
        assert_eq!(part_1(INPUT), 4771265398012);
        assert_eq!(part_2(EXAMPLE), 3263827);
        assert_eq!(part_2(INPUT), 10695785245101);
        println!(
            "Elapsed {} µs",
            (std::time::Instant::now() - before).as_micros()
        );
    }

    const EXAMPLE: &str = "
123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +";

    const INPUT: &str = include_str!("day_6_input.txt");
}
