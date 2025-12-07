/*!
--- Day 4: Secure Container ---

You arrive at the Venus fuel depot only to discover it's protected by a password. The Elves had written the
password on a sticky note, but someone threw it out.

However, they do remember a few key facts about the password:

* It is a six-digit number.
* The value is within the range given in your puzzle input.
* Two adjacent digits are the same (like 22 in 122345).
* Going from left to right, the digits never decrease; they only ever increase or stay the same (like 111123 or
 135679).

Other than the range rule, the following are true:

* 111111 meets these criteria (double 11, never decreases).
* 223450 does not meet these criteria (decreasing pair of digits 50).
* 123789 does not meet these criteria (no double).

How many different passwords within the range given in your puzzle input meet these criteria?

--- Part Two ---

An Elf just remembered one more important detail: the two adjacent matching digits are not part of a larger
group of matching digits.

Given this additional criterion, but still ignoring the range rule, the following are now true:

* 112233 meets these criteria because the digits never decrease and all repeated digits are exactly two digits
 long.
* 123444 no longer meets the criteria (the repeated 44 is part of a larger group of 444).
* 111122 meets the criteria (even though 1 is repeated more than twice, it still contains a double 22).

How many different passwords within the range given in your puzzle input meet all of the criteria?
 */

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

    #[derive(Debug)]
    enum Criteria {
        One, // From part 1 of the puzzle.
        Two, // From part 2.
    }

    fn check(num: &[u8; 6]) -> Option<Criteria> {
        num.windows(2)
            .enumerate()
            .fold(None, |criteria, (i, pair)| match criteria {
                Some(criteria) => match criteria {
                    Criteria::One => {
                        if pair[0] == pair[1]
                            && (i == 0 || num[i - 1] != num[i])
                            && (i == (num.len() - 2) || num[i + 2] != num[i + 1])
                        {
                            Some(Criteria::Two)
                        } else {
                            Some(Criteria::One)
                        }
                    }
                    Criteria::Two => Some(Criteria::Two),
                },
                None => {
                    if pair[0] == pair[1] {
                        if (i == 0 || num[i - 1] != num[i])
                            && (i == (num.len() - 2) || num[i + 2] != num[i + 1])
                        {
                            Some(Criteria::Two)
                        } else {
                            Some(Criteria::One)
                        }
                    } else {
                        None
                    }
                }
            })
    }

    fn next(mut num: [u8; 6]) -> Option<([u8; 6], Criteria)> {
        loop {
            // Increment.
            if num.iter_mut().rev().fold(true, |carry, digit| {
                if carry {
                    *digit += 1;
                    if *digit < 10u8 {
                        false
                    } else {
                        *digit %= 10;
                        true
                    }
                } else {
                    false
                }
            }) {
                break None;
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
            if let Some(criteria) = check(&num) {
                break Some((num, criteria));
            }
        }
    }

    fn solve(input: &str) -> (usize, usize) {
        let (lo, hi) = {
            let (lstr, rstr) = input.trim().split_once("-").expect("Cannot parse input");
            (
                digits(lstr.parse::<usize>().expect("Cannot parse integer")),
                digits(rstr.parse::<usize>().expect("Cannot parse integer")),
            )
        };
        let mut num = lo.clone();
        let (mut part_1, mut part_2) = if let Some(criteria) = check(&num)
            && num.windows(2).all(|pair| pair[1] >= pair[0])
        {
            match criteria {
                Criteria::One => (1usize, 0usize),
                Criteria::Two => (1usize, 1usize),
            }
        } else {
            (0usize, 0usize)
        };
        while let Some((next, criteria)) = next(num)
            && next < hi
        {
            (part_1, part_2) = match criteria {
                Criteria::One => (part_1 + 1, part_2),
                Criteria::Two => (part_1 + 1, part_2 + 1),
            };
            num = next;
        }
        (part_1, part_2)
    }

    #[test]
    fn t_2019_day_4() {
        let before = std::time::Instant::now();
        assert_eq!(solve(INPUT), (925, 607));
        println!(
            "Elapsed {} us",
            (std::time::Instant::now() - before).as_micros()
        );
    }

    const INPUT: &str = "271973-785961";
}
