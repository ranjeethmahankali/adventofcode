#[cfg(test)]
mod test {
    fn solve(input: &str) -> usize {
        input
            .trim()
            .lines()
            .map(|line| -> usize {
                todo!();
            })
            .sum()
    }

    #[test]
    fn t_2025_day_10() {
        let mut test: usize = 0b_01100010110;
        let mut mask: usize = 0b_01110001110;
        //....................0b_00010011000;
        test ^= mask;
        println!("0b_{:011b}", test);
        mask = 0;
        assert_eq!(mask, 1);
    }
}
