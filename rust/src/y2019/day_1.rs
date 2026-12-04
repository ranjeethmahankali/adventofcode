/*!
--- Day 1: The Tyranny of the Rocket Equation ---

Santa has become stranded at the edge of the Solar System while delivering presents to other planets! To accurately calculate his position in
space, safely align his warp drive, and return to Earth in time to save Christmas, he needs you to bring him measurements from fifty stars.

Collect stars by solving puzzles. Two puzzles will be made available on each day in the Advent calendar; the second puzzle is unlocked when
you complete the first. Each puzzle grants one star. Good luck!

The Elves quickly load you into a spacecraft and prepare to launch.

At the first Go / No Go poll, every Elf is Go until the Fuel Counter-Upper. They haven't determined the amount of fuel required yet.

Fuel required to launch a given module is based on its mass. Specifically, to find the fuel required for a module, take its mass, divide by three,
round down, and subtract 2.

For example:

* For a mass of 12, divide by 3 and round down to get 4, then subtract 2 to get 2.
* For a mass of 14, dividing by 3 and rounding down still yields 4, so the fuel required is also 2.
* For a mass of 1969, the fuel required is 654.
* For a mass of 100756, the fuel required is 33583.

The Fuel Counter-Upper needs to know the total fuel requirement. To find it, individually calculate the fuel needed for the mass of each module
(your puzzle input), then add together all the fuel values.

What is the sum of the fuel requirements for all of the modules on your spacecraft?

--- Part Two ---

During the second Go / No Go poll, the Elf in charge of the Rocket Equation Double-Checker stops the launch sequence. Apparently, you forgot
to include additional fuel for the fuel you just added.

Fuel itself requires fuel just like a module - take its mass, divide by three, round down, and subtract 2. However, that fuel also requires fuel, and
that fuel requires fuel, and so on. Any mass that would require negative fuel should instead be treated as if it requires zero fuel; the remaining
mass, if any, is instead handled by wishing really hard, which has no mass and is outside the scope of this calculation.

So, for each module mass, calculate its fuel and add it to the total. Then, treat the fuel amount you just calculated as the input mass and repeat
the process, continuing until a fuel requirement is zero or negative. For example:

* A module of mass 14 requires 2 fuel. This fuel requires no further fuel (2 divided by 3 and rounded down is 0, which would call for a negative
 fuel), so the total fuel required is still just 2.
* At first, a module of mass 1969 requires 654 fuel. Then, this fuel requires 216 more fuel (654 / 3 - 2). 216 then requires 70 more fuel, which
 requires 21 fuel, which requires 5 fuel, which requires no further fuel. So, the total fuel required for a module of mass 1969 is 654 + 216 + 70
 + 21 + 5 = 966.
* The fuel required by a module of mass 100756 and its fuel is: 33583 + 11192 + 3728 + 1240 + 411 + 135 + 43 + 12 + 2 = 50346.

What is the sum of the fuel requirements for all of the modules on your spacecraft when also taking into account the mass of the added fuel?
(Calculate the fuel requirements for each module separately, then add them all up at the end.)
*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn part_1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|mass_str| {
            ((mass_str.parse::<f64>().expect("Cannot parse mass") / 3.0).floor() - 2.0) as usize
        })
        .sum()
}

fn part_2(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|mass_str| {
            let mut mass = mass_str.parse::<f64>().expect("Cannot parse mass");
            let mut total = 0usize;
            while mass > 0. {
                let fuel = (mass / 3.0).floor() - 2.0;
                total += fuel as usize;
                mass = fuel;
            }
            total
        })
        .sum()
}

fn t_part_1() {
    assert_eq!(part_1("12"), 2);
    assert_eq!(part_1(INPUT), 3427947);
}

fn t_part_2() {
    assert_eq!(part_2("14"), 2);
    assert_eq!(part_2("1969"), 966);
    assert_eq!(part_2("100756"), 50346);
    assert_eq!(part_2(INPUT), 5139037);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const INPUT: &str = "
125860
66059
147392
64447
72807
136018
144626
68233
130576
92645
52805
79642
74361
98270
110796
62578
58421
125079
52683
144885
148484
113638
125026
112534
125479
51539
122007
60048
67923
76115
144822
115991
133505
85249
142441
90211
87022
68196
117577
58112
116865
108253
127674
93302
58817
126794
89824
134386
99700
125855
119753
64456
68167
88047
127864
146890
71912
128375
134365
91544
104179
84700
95937
78409
94604
130423
98348
87489
105103
94794
123723
134298
88283
59543
53645
89325
109301
143668
96250
130371
140436
95857
98543
91372
137056
142578
116185
96588
93025
122275
99201
110492
109700
106755
120979
60957
134983
130840
132329
65057";
