#[cfg(test)]
mod test {
    fn digits(mut num: usize) -> [u8; 6] {
        let mut out = [0u8; 6];
        for dst in out.iter_mut() {
            *dst = (num % 10) as u8;
            num /= 10;
        }
        out.reverse();
        out
    }

    fn part_1(input: &str) -> usize {
        fn next(mut num: [u8; 6]) -> [u8; 6] {
            loop {
                // Increment.
                for digit in num.iter_mut().rev() {
                    *digit += 1;
                    if *digit < 10u8 {
                        break;
                    }
                    *digit %= 10;
                }
                // Ensure digits not decreasing.
                if let Some(pos) = num
                    .windows(2)
                    .enumerate()
                    .find_map(|(i, pair)| if pair[1] < pair[0] { Some(i) } else { None })
                {
                    let val = num[pos];
                    num[(pos + 1)..].fill(val);
                }
                if num.windows(2).any(|pair| pair[0] == pair[1]) {
                    break num;
                }
            }
        }

        let (lo, hi) = {
            let (lstr, rstr) = input.trim().split_once("-").expect("Cannot parse input");
            (
                digits(lstr.parse::<usize>().expect("Cannot parse integer")),
                digits(rstr.parse::<usize>().expect("Cannot parse integer")),
            )
        };
        let mut num = lo.clone();
        let mut count = if num.windows(2).all(|pair| pair[1] >= pair[0])
            && num.windows(2).any(|pair| pair[0] == pair[1])
        {
            1usize
        } else {
            0usize
        };
        num = next(num);
        while num < hi && num > lo {
            count += 1;
            num = next(num);
        }
        count
    }

    fn part_2(input: &str) -> usize {
        fn next(mut num: [u8; 6]) -> [u8; 6] {
            loop {
                // Increment.
                for digit in num.iter_mut().rev() {
                    *digit += 1;
                    if *digit < 10u8 {
                        break;
                    }
                    *digit %= 10;
                }
                // Ensure digits not decreasing.
                if let Some(pos) = num
                    .windows(2)
                    .enumerate()
                    .find_map(|(i, pair)| if pair[1] < pair[0] { Some(i) } else { None })
                {
                    let val = num[pos];
                    num[(pos + 1)..].fill(val);
                }
                if num.windows(2).enumerate().any(|(i, pair)| {
                    pair[0] == pair[1]
                        && (i == 0 || num[i - 1] != num[i])
                        && (i == (num.len() - 2) || num[i + 2] != num[i + 1])
                }) {
                    break num;
                }
            }
        }

        let (lo, hi) = {
            let (lstr, rstr) = input.trim().split_once("-").expect("Cannot parse input");
            (
                digits(lstr.parse::<usize>().expect("Cannot parse integer")),
                digits(rstr.parse::<usize>().expect("Cannot parse integer")),
            )
        };
        let mut num = lo.clone();
        let mut count = if num.windows(2).all(|pair| pair[1] >= pair[0])
            && num.windows(2).any(|pair| pair[0] == pair[1])
        {
            1usize
        } else {
            0usize
        };
        num = next(num);
        while num < hi && num > lo {
            count += 1;
            num = next(num);
        }
        count
    }

    #[test]
    fn t_2019_day_4() {
        let before = std::time::Instant::now();
        assert_eq!(part_1(INPUT), 925);
        assert_eq!(part_2(INPUT), 607);
        println!(
            "Elapsed {} us",
            (std::time::Instant::now() - before).as_micros()
        );
    }

    const INPUT: &str = "271973-785961";
}
