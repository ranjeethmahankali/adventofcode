use crate::Case;

mod day_1;
mod day_10;
mod day_11;
mod day_12;
mod day_13;
mod day_14;
mod day_15;
mod day_16;
mod day_17;
mod day_18;
mod day_19;
mod day_2;
mod day_20;
mod day_21;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;
mod day_8;
mod day_9;

pub const TESTS: &[Case] = concat_cases!(
    day_1::TESTS,
    day_2::TESTS,
    day_3::TESTS,
    day_4::TESTS,
    day_5::TESTS,
    day_6::TESTS,
    day_7::TESTS,
    day_8::TESTS,
    day_9::TESTS,
    day_10::TESTS,
    day_11::TESTS,
    day_12::TESTS,
    day_13::TESTS,
    day_14::TESTS,
    day_15::TESTS,
    day_16::TESTS,
    day_17::TESTS,
    day_18::TESTS,
    day_19::TESTS,
    day_20::TESTS,
    day_21::TESTS
);
pub const BENCHES: &[Case] = concat_cases!(
    day_1::BENCHES,
    day_2::BENCHES,
    day_3::BENCHES,
    day_4::BENCHES,
    day_5::BENCHES,
    day_6::BENCHES,
    day_7::BENCHES,
    day_8::BENCHES,
    day_9::BENCHES,
    day_10::BENCHES,
    day_11::BENCHES,
    day_12::BENCHES,
    day_13::BENCHES,
    day_14::BENCHES,
    day_15::BENCHES,
    day_16::BENCHES,
    day_17::BENCHES,
    day_18::BENCHES,
    day_19::BENCHES,
    day_20::BENCHES,
    day_21::BENCHES
);
