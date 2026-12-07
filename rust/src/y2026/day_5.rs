/*!
--- Day 5: Rhythmic Factory ---

You exit the mountain pass and turn the corner to arrive at some kind of large manufacturing facility. Although the facility produces a vast
assortment of useful components, what you're here for today is multiple large tanks of magic smoke.

The Elves don't need any help loading the magic smoke onto the train, so you spend a few minutes exploring the interesting machines in
the facility. In one room, a group of Elves is struggling to operate what appears to be a normal microwave.

As you approach, you discover that the Elves are just trying to figure out how to input the appropriate cook time for their lunch. Once
you're close enough to read the button labels, you immediately realize the problem: this isn't actually a normal microwave at all. It's a
fancy microwave.

Fancy microwaves are similar to normal microwaves. They have a screen which can display digits, and they have buttons that let you input
the cook time. However, one important difference is that fancy microwaves have unusual buttons (for optimized product experience
ergonomics, apparently).

The screen initially displays the value 0. The available buttons (your puzzle input) might be any of the following, where A and B are
placeholders for numbers:

* [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen
  currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
* [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0;
  if the screen currently shows 123, pushing [*11] would change the value to 1353.
* [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the
  value to 16; pushing [/7] again would change the value to 2.
* [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would
  change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
* [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing
  [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
* [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes
  0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change
  the value to 0, and pushing [bksp] again would leave the value as 0.

Rather than call you every time they want to cook something in the microwave, the Elves would like to know every number that they can
reach with at most three button presses (starting from the screen displaying 0).

For example, suppose the fancy microwave had these buttons:

[9] [*9] [/2] [1->9] [oct] [bksp]

Starting from 0, you could obtain the following numbers with at most three button presses (where each number is followed by an example
method to obtain it):

0: (no buttons pushed)
1: [9][oct][bksp]
2: [9][/2][/2]
4: [9][/2]
5: [9][oct][/2]
8: [9][*9][bksp]
9: [9]
11: [9][oct]
13: [9][oct][oct]
36: [9][/2][*9]
40: [9][*9][/2]
49: [9][9][/2]
81: [9][*9]
89: [9][*9][1->9]
99: [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]

The sum of all of these numbers (counting each distinct number only once) is 4268.

Considering just the buttons on the Elves' fancy microwave, what is the sum of every number reachable in at most three button presses?

--- Part Two ---

Sometimes, when their code is compiling, the Elves have time for more than three button presses. They'd like to know every number they
can make using the buttons on the fancy microwave.

Of course, even fancy microwaves have limits, regardless of what the fancy salespeople want you to believe. In this case, the fancy
microwave's screen can only display at most four digits. As a safety feature, if a button would cause the value displayed by the screen to
exceed four digits, that button instead does nothing.

So, if the displayed value were 4096, pushing [*2] would change the value to 8192. However, pushing [*2] while the screen shows 8192
would have no effect, leaving the displayed value as 8192.

Consider the above example again. Starting from 0, you could obtain many different numbers with any number of button presses. The sum
of every distinct number you could obtain is 35332647.

What is the sum of every number reachable in any number of button presses?
 */

use std::collections::VecDeque;

use crate::Case;

pub const TESTS: &[Case] = cases![t_edge_cases, t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1_and_2];

#[derive(Copy, Clone)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}
use Button::*;

fn to_digits<const BASE: u32>(mut value: u32) -> impl Iterator<Item = u32> {
    std::iter::from_fn(move || {
        if value == 0 {
            None
        } else {
            let d = value % BASE;
            value /= BASE;
            Some(d)
        }
    })
}

fn from_digits<const BASE: u32>(ds: impl Iterator<Item = u32>) -> u32 {
    ds.fold((0u32, 1u32), |(total, base), d| {
        (total + base * d, base * BASE)
    })
    .0
}

fn button_press(value: u32, btn: Button) -> u32 {
    match btn {
        Append(d) => value * 10 + d,
        Mul(rhs) => value * rhs,
        Div(rhs) => value / rhs,
        Replace(a, b) if value == 0 && a == 0 => b,
        Replace(a, b) => {
            from_digits::<10>(to_digits::<10>(value).map(|d| if d == a { b } else { d }))
        }
        Oct => from_digits::<10>(to_digits::<8>(value)),
        Bksp => value / 10,
    }
}

fn t_edge_cases() {
    // These are all the edge cases listed in the problem.
    for (value, btn, result) in [
        (0, Append(3), 3),
        (3, Append(3), 33),
        (0, Mul(11), 0),
        (123, Mul(11), 1353),
        (118, Div(7), 16),
        (16, Div(7), 2),
        (101, Replace(1, 8), 808),
        (0, Replace(0, 8), 8),
        (123, Oct, 173),
        (173, Oct, 255),
        (26, Bksp, 2),
        (2, Bksp, 0),
    ] {
        assert_eq!(button_press(value, btn), result);
    }
}

fn solve(input: &str) -> (u32, u32) {
    let buttons = input
        .trim()
        .split_ascii_whitespace()
        .map(|word| match word.trim_matches(['[', ']']) {
            "oct" => Oct,
            "bksp" => Bksp,
            bstr if let Some(num) = bstr.strip_prefix('*') => {
                Mul(num.parse().expect("Cannot parse digit"))
            }
            bstr if let Some(num) = bstr.strip_prefix('/') => {
                Div(num.parse().expect("Cannot parse digit"))
            }
            bstr if let Some((l, r)) = bstr.split_once("->") => Replace(
                l.parse().expect("Cannot parse button as digit"),
                r.parse().expect("Cannot parse button as digit"),
            ),
            bstr => Append(bstr.parse().expect("Cannot parse button as digit")),
        })
        .collect::<Box<[_]>>();
    let result_1 = {
        let mut num_seen = [false; 10000];
        let mut total = 0u32;
        let mut queue = VecDeque::<(u32, u32)>::new();
        queue.push_back((0u32, 0));
        while let Some((num, depth)) = queue.pop_front() {
            if !std::mem::replace(&mut num_seen[num as usize], true) {
                total += num;
                if depth < 3 {
                    queue.extend(
                        buttons
                            .iter()
                            .map(|button| (button_press(num, *button), depth + 1)),
                    );
                }
            }
        }
        total
    };
    let result_2 = {
        let mut num_seen = [false; 10000];
        let mut queue = VecDeque::<u32>::new();
        let mut total = 0u32;
        queue.push_back(0);
        while let Some(num) = queue.pop_front() {
            if !std::mem::replace(&mut num_seen[num as usize], true) {
                total += num;
                queue.extend(buttons.iter().filter_map(|button| {
                    let n = button_press(num, *button);
                    if n < 10000 { Some(n) } else { None }
                }));
            }
        }
        total
    };
    (result_1, result_2)
}

fn t_part_1_and_2() {
    assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]"), (4268, 35332647));
    assert_eq!(solve(INPUT), (19953, 39567867));
}

fn b_part_1_and_2() {
    std::hint::black_box(solve(std::hint::black_box(INPUT)));
}

const INPUT: &str = include_str!("../../../inputs/2026/day_5.txt");
