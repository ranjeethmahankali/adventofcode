#[cfg(test)]
mod test {
    use itertools::Itertools;

    fn part_1(input: &str) -> usize {
        input
            .trim()
            .split(',')
            .flat_map(|range| {
                let range = range.trim();
                let mut nums = range
                    .split('-')
                    .map(|nstr| nstr.trim().parse::<usize>().expect("Cannot parse integer"));
                let lo = nums.next().expect("Cannot parse range");
                let hi = nums.next().expect("Cannot parse range");
                assert_eq!(nums.next(), None, "Expecting exactly two integers");
                let ndhi = ((hi as f64).log10() + 1.).floor() as usize;
                let period = ndhi / 2;
                let pattern = 10usize.pow(period as u32) + 1;
                let dmin = ((lo / pattern) + if lo % pattern == 0 { 0 } else { 1 })
                    .max(10usize.pow(period as u32 - 1));
                let dmax = (hi / pattern).min(10usize.pow(period as u32) - 1);
                (dmin..=dmax).map(move |d| d * pattern)
            })
            .sum()
    }

    fn part_2(input: &str) -> usize {
        input
            .trim()
            .split(',')
            .flat_map(|range| {
                let range = range.trim();
                let mut nums = range
                    .split('-')
                    .map(|nstr| nstr.trim().parse::<usize>().expect("Cannot parse integer"));
                let lo = nums.next().expect("Cannot parse range");
                let hi = nums.next().expect("Cannot parse range");
                assert_eq!(nums.next(), None, "Expecting exactly two integers");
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
            .unique()
            .sum()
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
