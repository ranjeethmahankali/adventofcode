/*!
--- Day 13: Distress Signal ---

You climb the hill and again try contacting the Elves. However, you instead receive a signal you weren't
expecting: a distress signal.

Your handheld device must still not be working properly; the packets from the distress signal got decoded out
of order. You'll need to re-order the list of received packets (your puzzle input) to decode the message.

Your list consists of pairs of packets; pairs are separated by a blank line. You need to identify how many pairs of
packets are in the right order.

For example:

[1,1,3,1,1]
[1,1,5,1,1]

[[1],[2,3,4]]
[[1],4]

[9]
[[8,7,6]]

[[4,4],4,4]
[[4,4],4,4,4]

[7,7,7,7]
[7,7,7]

[]
[3]

[[[]]]
[[]]

[1,[2,[3,[4,[5,6,7]]]],8,9]
[1,[2,[3,[4,[5,6,0]]]],8,9]

Packet data consists of lists and integers. Each list starts with [, ends with ], and contains zero or more
comma-separated values (either integers or other lists). Each packet is always a list and appears on its own line.

When comparing two values, the first value is called left and the second value is called right. Then:

* If both values are integers, the lower integer should come first. If the left integer is lower than the right
 integer, the inputs are in the right order. If the left integer is higher than the right integer, the inputs are not
 in the right order. Otherwise, the inputs are the same integer; continue checking the next part of the input.
* If both values are lists, compare the first value of each list, then the second value, and so on. If the left list
 runs out of items first, the inputs are in the right order. If the right list runs out of items first, the inputs are
 not in the right order. If the lists are the same length and no comparison makes a decision about the order,
 continue checking the next part of the input.
* If exactly one value is an integer, convert the integer to a list which contains that integer as its only value,
 then retry the comparison. For example, if comparing [0,0,0] and 2, convert the right value to [2] (a list
 containing 2); the result is then found by instead comparing [0,0,0] and [2].

Using these rules, you can determine which of the pairs in the example are in the right order:

== Pair 1 ==
- Compare [1,1,3,1,1] vs [1,1,5,1,1]
  - Compare 1 vs 1
  - Compare 1 vs 1
  - Compare 3 vs 5
    - Left side is smaller, so inputs are in the right order

== Pair 2 ==
- Compare [[1],[2,3,4]] vs [[1],4]
  - Compare [1] vs [1]
    - Compare 1 vs 1
  - Compare [2,3,4] vs 4
    - Mixed types; convert right to [4] and retry comparison
    - Compare [2,3,4] vs [4]
      - Compare 2 vs 4
        - Left side is smaller, so inputs are in the right order

== Pair 3 ==
- Compare [9] vs [[8,7,6]]
  - Compare 9 vs [8,7,6]
    - Mixed types; convert left to [9] and retry comparison
    - Compare [9] vs [8,7,6]
      - Compare 9 vs 8
        - Right side is smaller, so inputs are not in the right order

== Pair 4 ==
- Compare [[4,4],4,4] vs [[4,4],4,4,4]
  - Compare [4,4] vs [4,4]
    - Compare 4 vs 4
    - Compare 4 vs 4
  - Compare 4 vs 4
  - Compare 4 vs 4
  - Left side ran out of items, so inputs are in the right order

== Pair 5 ==
- Compare [7,7,7,7] vs [7,7,7]
  - Compare 7 vs 7
  - Compare 7 vs 7
  - Compare 7 vs 7
  - Right side ran out of items, so inputs are not in the right order

== Pair 6 ==
- Compare [] vs [3]
  - Left side ran out of items, so inputs are in the right order

== Pair 7 ==
- Compare [[[]]] vs [[]]
  - Compare [[]] vs []
    - Right side ran out of items, so inputs are not in the right order

== Pair 8 ==
- Compare [1,[2,[3,[4,[5,6,7]]]],8,9] vs [1,[2,[3,[4,[5,6,0]]]],8,9]
  - Compare 1 vs 1
  - Compare [2,[3,[4,[5,6,7]]]] vs [2,[3,[4,[5,6,0]]]]
    - Compare 2 vs 2
    - Compare [3,[4,[5,6,7]]] vs [3,[4,[5,6,0]]]
      - Compare 3 vs 3
      - Compare [4,[5,6,7]] vs [4,[5,6,0]]
        - Compare 4 vs 4
        - Compare [5,6,7] vs [5,6,0]
          - Compare 5 vs 5
          - Compare 6 vs 6
          - Compare 7 vs 0
            - Right side is smaller, so inputs are not in the right order

What are the indices of the pairs that are already in the right order? (The first pair has index 1, the second pair
has index 2, and so on.) In the above example, the pairs in the right order are 1, 2, 4, and 6; the sum of these
indices is 13.

Determine which pairs of packets are already in the right order. What is the sum of the indices of those pairs?

--- Part Two ---

Now, you just need to put all of the packets in the right order. Disregard the blank lines in your list of received
packets.

The distress signal protocol also requires that you include two additional divider packets:

[[2]]
[[6]]

Using the same rules as before, organize all packets - the ones in your list of received packets as well as the two
divider packets - into the correct order.

For the example above, the result of putting the packets in the correct order is:

[]
[[]]
[[[]]]
[1,1,3,1,1]
[1,1,5,1,1]
[[1],[2,3,4]]
[1,[2,[3,[4,[5,6,0]]]],8,9]
[1,[2,[3,[4,[5,6,7]]]],8,9]
[[1],4]
[[2]]
[3]
[[4,4],4,4]
[[4,4],4,4,4]
[[6]]
[7,7,7]
[7,7,7,7]
[[8,7,6]]
[9]

Afterward, locate the divider packets. To find the decoder key for this distress signal, you need to determine the
indices of the two divider packets and multiply them together. (The first packet is at index 1, the second packet
is at index 2, and so on.) In this example, the divider packets are 10th and 14th, and so the decoder key is 140.

Organize all of the packets into the correct order. What is the decoder key for the distress signal?

 */

use std::cmp::Ordering::{self, *};

use itertools::Itertools;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

#[derive(PartialEq, Eq, Debug)]
enum Packet {
    Value(usize),
    List(Vec<Packet>),
}

#[derive(PartialEq, Eq)]
enum Token {
    Open,
    Packet(Packet),
}

impl PartialOrd for Packet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(other));
    }
}

impl Ord for Packet {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Packet::Value(l), Packet::Value(r)) => l.cmp(&r),
            (Packet::Value(_), Packet::List(r)) => {
                if r.is_empty() {
                    Greater
                } else {
                    match self.cmp(&r[0]) {
                        Less => Less,
                        Greater => Greater,
                        Equal if r.len() > 1 => Less,
                        _ => Equal,
                    }
                }
            }
            (Packet::List(_), Packet::Value(_)) => match other.cmp(self) {
                Less => Greater,
                Greater => Less,
                Equal => Equal,
            },
            (Packet::List(l), Packet::List(r)) => {
                use itertools::EitherOrBoth::*;
                l.iter()
                    .zip_longest(r.iter())
                    .find_map(|pair| {
                        match match pair {
                            Both(l, r) => l.cmp(&r),
                            Left(_) => Greater,
                            Right(_) => Less,
                        } {
                            Less => Some(Less),
                            Greater => Some(Greater),
                            Equal => None,
                        }
                    })
                    .unwrap_or(Equal)
            }
        }
    }
}

impl Packet {
    fn parse(line: &str) -> Packet {
        let mut tokens: Vec<Token> = Vec::new();
        let mut line = line.trim();
        const SEP: [char; 3] = ['[', ']', ','];
        while let Some(pos) = line.find(SEP) {
            let word = &line[..pos];
            let rest = &line[pos..];
            if rest.starts_with("[") {
                tokens.push(Token::Open);
            } else if rest.starts_with(",") && !word.is_empty() {
                tokens.push(Token::Packet(Packet::Value(word.parse::<usize>().unwrap())));
            } else if rest.starts_with("]") {
                if !word.is_empty() {
                    tokens.push(Token::Packet(Packet::Value(word.parse::<usize>().unwrap())));
                }
                let mut packets = Vec::new();
                while let Some(t) = tokens.pop() {
                    match t {
                        Token::Open => break,
                        Token::Packet(p) => packets.push(p),
                    }
                }
                packets.reverse();
                tokens.push(Token::Packet(Packet::List(packets)));
            }
            line = &rest[1..];
        }
        if !line.is_empty() {
            tokens.push(Token::Packet(Packet::Value(line.parse::<usize>().unwrap())));
        }
        assert_eq!(tokens.len(), 1);
        match tokens.pop() {
            Some(tk) => match tk {
                Token::Open => panic!("Invalid token"),
                Token::Packet(p) => p,
            },
            None => panic!("Empty list of tokens"),
        }
    }
}

fn part_1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            } else {
                return Some(Packet::parse(line));
            }
        })
        .fold(
            (1usize, 0usize, None),
            |(index, total, prev): (usize, usize, Option<Packet>), current: Packet| match prev {
                Some(prev) => (
                    index + 1,
                    total
                        + match prev.cmp(&current) {
                            Less => index,
                            Greater => 0,
                            Equal => panic!("Indeterminate comparison"),
                        },
                    None,
                ),
                None => (index, total, Some(current)),
            },
        )
        .1
}

fn part_2(input: &str) -> usize {
    let mut packets = input
        .trim()
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                None
            } else {
                Some(Packet::parse(line))
            }
        })
        .collect_vec();
    packets.push(Packet::parse("[[2]]"));
    packets.push(Packet::parse("[[6]]"));
    packets.sort();
    (packets
        .iter()
        .position(|pt| *pt == Packet::parse("[[2]]"))
        .unwrap()
        + 1)
        * (packets
            .iter()
            .position(|pt| *pt == Packet::parse("[[6]]"))
            .unwrap()
            + 1)
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 13);
    assert_eq!(part_1(INPUT), 6076);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 140);
    assert_eq!(part_2(INPUT), 24805);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
[1,1,3,1,1]
[1,1,5,1,1]

[[1],[2,3,4]]
[[1],4]

[9]
[[8,7,6]]

[[4,4],4,4]
[[4,4],4,4,4]

[7,7,7,7]
[7,7,7]

[]
[3]

[[[]]]
[[]]

[1,[2,[3,[4,[5,6,7]]]],8,9]
[1,[2,[3,[4,[5,6,0]]]],8,9]
";

const INPUT: &str = include_str!("../../../inputs/2022/day_13.txt");
