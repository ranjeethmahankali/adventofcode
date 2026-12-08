/*!
--- Day 8: Word Pass ---

This mountain pass is the only entrance to a large underground neutrino collector, and so the Elves made sure to put a dedicated train
station here for easy neutrino transportation.

To access the facility, you need to know a special word which acts as the password for the pass. The pass password word used to be too
easy to guess, so now the Elves instead generate it anticryptographically from a seed and some parameters (your puzzle input). Once
generated, you can pass the pass password word challenge by passing the pass password word to the pass facility warden.

The seed is a small string of letters that act as the starting point for the string extension algorithm. The algorithm lets you generate a
much longer string of letters from the seed. The parameters tell you which letters in the much longer string are the actual password.

The algorithm extends the seed into a much longer string over a series of steps. Each step takes the string from the previous step as input
and produces a new, longer string. (On step 1, there is no previous step, and so its input is the seed.)

On each step N (starting with N=1), find the N letters that start from the Nth letter in the string, and copy those letters in the reverse order
to the end of the string. So, step 1 would use just the first letter of the string, step 2 would use the 2 letters starting with the 2nd letter in
the string, step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.

For example, suppose you had the following situation:

Seed: abcde
Password start: 60
Password length: 8

First, use the algorithm to extend the seed until it is long enough to contain the password. In this diagram, ^ points at the letters that are
about to be copied, and v points at where those letters ended up (in reverse order) after that step completed:

Step 1:
abcde
^    v
abcdea

Step 2:
abcdea
 ^^   vv
abcdeacb

Step 3:
abcdeacb
  ^^^   vvv
abcdeacbedc

Step 4:
abcdeacbedc
   ^^^^    vvvv
abcdeacbedccaed

Step 5:
abcdeacbedccaed
    ^^^^^      vvvvv
abcdeacbedccaedebcae

Step 6:
abcdeacbedccaedebcae
     ^^^^^^         vvvvvv
abcdeacbedccaedebcaecdebca

Step 7:
abcdeacbedccaedebcaecdebca
      ^^^^^^^             vvvvvvv
abcdeacbedccaedebcaecdebcaaccdebc

Step 8:
abcdeacbedccaedebcaecdebcaaccdebc
       ^^^^^^^^                  vvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb

Step 9:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
        ^^^^^^^^^                        vvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde

Step 10:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
         ^^^^^^^^^^                               vvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd

Step 11:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
          ^^^^^^^^^^^                                       vvvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc

Once the string is long enough to contain the password, it can be read from the string based on the "Password start" and "Password
length" parameters:

Password starting at 60th letter, 8 letters long:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
                                                           ^^^^^^^^

So, in this example, the password is dceacbed.

Using the seed, password start, and password length given to you by the Elves, what is the password?

--- Part Two ---

The pass facility warden says the pass password word does not pass. The Elves look worried for a moment, but then realize they forgot to
tell you about a recent change to the security protocol:

You need to add 100000000000000 to the "Password start" value.

So, using the same example as before:

Seed: abcde
Password start: 60
Password length: 8

The actual password start value you would need to use in this example is 100000000000060. After running the string extension algorithm a
bit longer, you can find the correct password in the extended string by looking at the 8 letters starting with the 100000000000060th letter:
edebcaac.

Add 100000000000000 to your password start. What is the new password?
*/

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

fn solve(input: &str, password_start: usize) -> String {
    let mut words = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1);
    let seed = words.next().unwrap();
    let [start, pass_len] = [0, 1].map(|_| words.next().unwrap().parse::<usize>().unwrap());
    let start = start + password_start;
    (start..(start + pass_len))
        .map(|mut i| {
            while i > seed.len() {
                // Find the n for which the sum of n natural numbers contains (i - seed_len).
                // That tells us which 'run' this index falls in.
                // (n(n + 1) / 2) + s = i; => n^2 + n + 2s = 2i => (sqrt(1 + 8(i - s)) - 1) / 2
                let sqrval = 1 + 8 * (i - seed.len());
                let sqrtval = usize::isqrt(sqrval);
                let run = ((sqrtval - 1) / 2) + if sqrtval * sqrtval == sqrval { 0 } else { 1 };
                let upper = (run * run + run) / 2; // End of this run.
                i = run + upper + seed.len() - i;
            }
            &seed[(i - 1)..i]
        })
        .collect::<String>()
}

fn t_part_1() {
    assert_eq!("dceacbed", solve(EXAMPLE, 0));
    assert_eq!("qrchgnvjnqjhgnqr", solve(INPUT, 0));
}

fn t_part_2() {
    assert_eq!("edebcaac", solve(EXAMPLE, 100000000000000));
    assert_eq!("hgqnvjrchhjqrchg", solve(INPUT, 100000000000000));
}

fn b_part_1() {
    solve(std::hint::black_box(INPUT), 0);
}

fn b_part_2() {
    solve(std::hint::black_box(INPUT), 100000000000000);
}

const EXAMPLE: &str = "
Seed: abcde
Password start: 60
Password length: 8";

const INPUT: &str = include_str!("../../../inputs/2026/day_8.txt");
