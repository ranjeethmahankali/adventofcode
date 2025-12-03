#[cfg(test)]
mod test {
    fn part_1(input: &str) -> usize {
        /*!
        For a number to have twice repeated string of digits when written in
        base 10, it should have the form: n = k * (1 + pow(10, d_k)); where k is
        another integer usually smaller than n, and d_k s the number of digits
        in k. Also the number of digits in k is half that of the number of
        digits in n.

        Using this, given 'n' we can compute approximate k and vice versa.
        */

        fn calc_k(n: usize, is_lo: bool) -> usize {
            let x = n as f64;
            let n_digits = (x.log10() + 1.).floor();
            if is_lo {
                (x / (1.0 + 10.0f64.powf((n_digits / 2.0).ceil()))).floor() as usize
            } else {
                (x / (1.0 + 10.0f64.powf((n_digits / 2.0).floor()))).ceil() as usize
            }
        }

        fn calc_n(k: usize) -> usize {
            k * (1 + 10usize.pow(((k as f64).log10() + 1.).floor() as u32))
        }

        input
            .trim()
            .split(',')
            .map(|range| {
                let range = range.trim();
                let mut nums = range
                    .split('-')
                    .map(|nstr| nstr.trim().parse::<usize>().expect("Cannot parse integer"));
                let nlo = nums.next().expect("Cannot parse range");
                let nhi = nums.next().expect("Cannot parse range");
                assert_eq!(nums.next(), None, "Expecting exactly two integers");
                let klo = calc_k(nlo, true);
                let khi = calc_k(nhi, false);
                (klo..=khi)
                    .map(|k| calc_n(k))
                    .filter(|n| *n >= nlo && *n <= nhi)
                    .sum::<usize>()
            })
            .sum()
    }

    fn part_2(input: &str) -> usize {
        let mut vals: Vec<usize> = input
            .trim()
            .split(',')
            .map(|range| range.trim())
            .flat_map(|range| {
                let mut nums = range
                    .split('-')
                    .map(|nstr| nstr.trim().parse::<usize>().expect("Cannot parse integer"));
                let lo = nums.next().expect("Cannot parse range");
                let hi = nums.next().expect("Cannot parse range");
                let ndhi = ((hi as f64).log10() + 1.).floor() as usize;
                let period_max = ndhi / 2;
                (1..=period_max).flat_map(move |period| {
                    let repeat_max = ndhi / period;
                    (2..=repeat_max).flat_map(move |n_periods| {
                        let pattern = (1..n_periods)
                            .fold(1usize, |acc, _| acc * 10usize.pow(period as u32) + 1);
                        let dmin = ((lo / pattern) + if lo % pattern == 0 { 0 } else { 1 })
                            .max(10usize.pow(period as u32 - 1));
                        let dmax = (hi / pattern).min(10usize.pow(period as u32) - 1);
                        (dmin..=dmax).map(move |d| d * pattern)
                    })
                })
            })
            .collect();
        vals.sort();
        vals.dedup();
        vals.iter().sum()
    }

    #[test]
    fn t_part_1() {
        assert_eq!(part_1(EXAMPLE), 1227775554);
        assert_eq!(part_1(INPUT), 32976912643);
    }

    #[test]
    fn t_part_2() {
        assert_eq!(part_2(EXAMPLE), 4174379265);
        assert_eq!(part_2(INPUT), 54446379122);
    }

    const INPUT: &str = "269351-363914,180-254,79-106,771-1061,4780775-4976839,7568-10237,33329-46781,127083410-127183480,19624-26384,9393862801-9393974421,2144-3002,922397-1093053,39-55,2173488366-2173540399,879765-909760,85099621-85259580,2-16,796214-878478,163241-234234,93853262-94049189,416472-519164,77197-98043,17-27,88534636-88694588,57-76,193139610-193243344,53458904-53583295,4674629752-4674660925,4423378-4482184,570401-735018,280-392,4545446473-4545461510,462-664,5092-7032,26156828-26366132,10296-12941,61640-74898,7171671518-7171766360,3433355031-3433496616";

    const EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124
";
}
