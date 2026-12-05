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
 */

use std::{
    collections::{HashSet, VecDeque},
    fmt::{Debug, Display},
};

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1_and_2];
pub const BENCHES: &[Case] = cases![b_part_1];

#[derive(Debug, Copy, Eq, PartialEq, Clone, Hash)]
enum Button {
    Append(u8),
    Mul(u32),
    Div(u32),
    Replace(u8, u8),
    Oct,
    Bksp,
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct Number {
    digits: Vec<u8>,
}

impl Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.digits.is_empty() {
            write!(f, "0")?
        } else {
            for d in &self.digits {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
}

impl Debug for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(d) => write!(f, "[{d}]"),
            Button::Mul(rhs) => write!(f, "[*{rhs}]"),
            Button::Div(rhs) => write!(f, "[/{rhs}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Number {
    fn value(&self) -> u32 {
        self.digits
            .iter()
            .rev()
            .fold((0u32, 1u32), |(total, base), digit| {
                (total + (*digit as u32) * base, base * 10)
            })
            .0
    }

    fn with_button_press(mut self, button: &Button) -> Self {
        match button {
            Button::Append(d) => self.digits.push(*d),
            Button::Mul(rhs) => self.set_value(self.value() * rhs),
            Button::Div(rhs) => self.set_value(self.value() / rhs),
            Button::Replace(a, b) => self.digits.iter_mut().for_each(|d| {
                if *d == *a {
                    *d = *b;
                }
            }),
            Button::Oct => {
                let mut value = self.value();
                self.digits.clear();
                while value > 0 {
                    self.digits.push((value % 8) as u8);
                    value /= 8;
                }
                self.digits.reverse();
            }
            Button::Bksp => {
                self.digits.pop();
            }
        }
        self.reduce();
        self
    }

    fn from_value(value: u32) -> Self {
        let mut out = Self {
            digits: Default::default(),
        };
        out.set_value(value);
        out
    }

    fn set_value(&mut self, mut value: u32) {
        self.digits.clear();
        while value > 0 {
            self.digits.push((value % 10) as u8);
            value /= 10;
        }
        self.digits.reverse();
        if self.digits.is_empty() {
            self.digits.push(0);
        }
    }

    fn reduce(&mut self) {
        // Remove leading zeros.
        if let Some(pos) = self.digits.iter().position(|d| *d != 0)
            && pos > 0
        {
            let n = self.digits.len() - pos;
            self.digits.rotate_left(pos);
            self.digits.truncate(n);
        }
        if self.digits.is_empty() {
            self.digits.push(0);
        }
    }
}

fn solve(input: &str) -> (u32, u32) {
    let buttons = input
        .trim()
        .split_ascii_whitespace()
        .map(|word| match word.trim_matches(&['[', ']']) {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            bstr if let Some(num) = bstr.strip_prefix('*') => {
                Button::Mul(num.parse::<u32>().expect("Cannot parse digit"))
            }
            bstr if let Some(num) = bstr.strip_prefix('/') => {
                Button::Div(num.parse::<u32>().expect("Cannot parse digit"))
            }
            bstr if let Some((l, r)) = bstr.split_once("->") => Button::Replace(
                l.parse::<u8>().expect("Cannot parse button as digit"),
                r.parse::<u8>().expect("Cannot parse button as digit"),
            ),
            bstr => Button::Append(bstr.parse::<u8>().expect("Cannot parse button as digit")),
        })
        .collect::<Box<[_]>>();
    let mut numset = HashSet::<u32>::new();
    let mut queue = VecDeque::<(Number, u8)>::new();
    let result_1 = {
        queue.push_back((Number::from_value(0), 0));
        while let Some((num, depth)) = queue.pop_front() {
            if numset.insert(num.value()) && depth < 3 {
                queue.extend(
                    buttons
                        .iter()
                        .map(|button| (num.clone().with_button_press(button), depth + 1)),
                );
            }
        }
        numset.drain().sum()
    };
    let result_2 = {
        queue.push_back((Number::from_value(0), 0));
        while let Some((num, depth)) = queue.pop_front() {
            if numset.insert(num.value()) {
                queue.extend(buttons.iter().filter_map(|button| {
                    let n = num.clone().with_button_press(button);
                    if n.digits.len() > 4 {
                        None
                    } else {
                        Some((n, depth + 1))
                    }
                }));
            }
        }
        numset.drain().sum()
    };
    (result_1, result_2)
}

fn t_part_1_and_2() {
    assert_eq!(solve(EXAMPLE), (4268, 35332647));
    assert_eq!(solve(INPUT), (19953, 39567867));
}

fn b_part_1() {
    std::hint::black_box(solve(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
const INPUT: &str = include_str!("../../../inputs/2026/day_5.txt");
