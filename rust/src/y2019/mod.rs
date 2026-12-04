use crate::Case;

mod day_1;
mod day_2;
mod day_24;
mod day_3;
mod day_4;
mod day_8;

pub const TESTS: &[Case] = concat_cases!(
    day_1::TESTS,
    day_2::TESTS,
    day_3::TESTS,
    day_4::TESTS,
    day_8::TESTS,
    day_24::TESTS
);
pub const BENCHES: &[Case] = concat_cases!(
    day_1::BENCHES,
    day_2::BENCHES,
    day_3::BENCHES,
    day_4::BENCHES,
    day_8::BENCHES,
    day_24::BENCHES
);
