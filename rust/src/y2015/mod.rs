use crate::Case;

mod day_1;
mod day_2;

pub const TESTS: &[Case] = concat_cases!(day_1::TESTS, day_2::TESTS);
pub const BENCHES: &[Case] = concat_cases!(day_1::BENCHES, day_2::BENCHES);
