/*!
--- Day 19: Aplenty ---

The Elves of Gear Island are thankful for your help and send you on your way. They even have a hang glider that
someone stole from Desert Island; since you're already going that direction, it would help them a lot if you
would use it to get down there and return it to them.

As you reach the bottom of the relentless avalanche of machine parts, you discover that they're already forming
a formidable heap. Don't worry, though - a group of Elves is already here organizing the parts, and they have a
system.

To start, each part is rated in each of four categories:

* x: Extremely cool looking
* m: Musical (it makes a noise when you hit it)
* a: Aerodynamic
* s: Shiny

Then, each part is sent through a series of workflows that will ultimately accept or reject the part. Each workflow
has a name and contains a list of rules; each rule specifies a condition and where to send the part if the
condition is true. The first rule that matches the part being considered is applied immediately, and the part
moves on to the destination described by the rule. (The last rule in each workflow has no condition and always
applies if reached.)

Consider the workflow ex{x>10:one,m<20:two,a>30:R,A}. This workflow is named ex and contains four rules. If
workflow ex were considering a specific part, it would perform the following steps in order:

* Rule "x>10:one": If the part's x is more than 10, send the part to the workflow named one.
* Rule "m<20:two": Otherwise, if the part's m is less than 20, send the part to the workflow named two.
* Rule "a>30:R": Otherwise, if the part's a is more than 30, the part is immediately rejected (R).
* Rule "A": Otherwise, because no other rules matched the part, the part is immediately accepted (A).

If a part is sent to another workflow, it immediately switches to the start of that workflow instead and never
returns. If a part is accepted (sent to A) or rejected (sent to R), the part immediately stops any further
processing.

The system works, but it's not keeping up with the torrent of weird metal shapes. The Elves ask if you can help
sort a few parts and give you the list of workflows and some part ratings (your puzzle input). For example:

px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}

The workflows are listed first, followed by a blank line, then the ratings of the parts the Elves would like you to
sort. All parts begin in the workflow named in. In this example, the five listed parts go through the following
workflows:

* {x=787,m=2655,a=1222,s=2876}: in -> qqz -> qs -> lnx -> A
* {x=1679,m=44,a=2067,s=496}: in -> px -> rfg -> gd -> R
* {x=2036,m=264,a=79,s=2244}: in -> qqz -> hdj -> pv -> A
* {x=2461,m=1339,a=466,s=291}: in -> px -> qkq -> crn -> R
* {x=2127,m=1623,a=2188,s=1013}: in -> px -> rfg -> A

Ultimately, three parts are accepted. Adding up the x, m, a, and s rating for each of the accepted parts gives 7540
for the part with x=787, 4623 for the part with x=2036, and 6951 for the part with x=2127. Adding all of the ratings for
all of the accepted parts gives the sum total of 19114.

Sort through all of the parts you've been given; what do you get if you add together all of the rating numbers
for all of the parts that ultimately get accepted?

--- Part Two ---

Even with your help, the sorting process still isn't fast enough.

One of the Elves comes up with a new plan: rather than sort parts individually through all of these workflows,
maybe you can figure out in advance which combinations of ratings will be accepted or rejected.

Each of the four ratings (x, m, a, s) can have an integer value ranging from a minimum of 1 to a maximum of 4000.
Of all possible distinct combinations of ratings, your job is to figure out which ones will be accepted.

In the above example, there are 167409079868000 distinct combinations of ratings that will be accepted.

Consider only your list of workflows; the list of part ratings that the Elves wanted you to sort is no longer
relevant. How many distinct combinations of ratings will be accepted by the Elves' workflows?

 */

use itertools::Itertools;
use std::collections::HashMap;

use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

enum Target {
    Workflow(usize),
    Accept,
    Reject,
}

enum Op {
    Lesser,
    Greater,
}

enum Rule {
    Condition(Op, usize, usize, Target),
    Default(Target),
}

fn attr_index(input: &str) -> usize {
    match input {
        "x" => 0,
        "m" => 1,
        "a" => 2,
        "s" => 3,
        _ => panic!("Uncrecognized attribute"),
    }
}

fn parse_target(targetstr: &str, indexmap: &HashMap<&str, usize>) -> Target {
    if targetstr == "A" {
        Target::Accept
    } else if targetstr == "R" {
        Target::Reject
    } else {
        Target::Workflow(*indexmap.get(targetstr).expect("Unknown target"))
    }
}

fn parse_input(input: &str) -> (Vec<Rule>, usize, &str) {
    let (wstr, pstr) = input.trim().split_once("\n\n").unwrap();
    let (indexmap, nrules) = wstr.lines().fold(
        (HashMap::<&str, usize>::new(), 0usize),
        |(mut indexmap, start), line| {
            let (name, rulestr) = line.strip_suffix('}').unwrap().split_once('{').unwrap();
            indexmap.insert(name, start);
            (indexmap, start + rulestr.split(',').count())
        },
    );
    let rules = wstr
        .lines()
        .flat_map(|line| {
            let (_name, rulestr) = line.trim_end_matches('}').split_once('{').unwrap();
            rulestr.split(',').map(|rule| match rule.split_once(':') {
                Some((condstr, targetstr)) => Rule::Condition(
                    match &condstr[1..2] {
                        ">" => Op::Greater,
                        "<" => Op::Lesser,
                        _ => panic!("Invalid comparison operator"),
                    },
                    attr_index(&condstr[..1]),
                    condstr[2..]
                        .parse::<usize>()
                        .expect("Cannot parse rhs of comparison"),
                    parse_target(targetstr, &indexmap),
                ),
                None => Rule::Default(parse_target(rule, &indexmap)),
            })
        })
        .collect_vec();
    assert_eq!(rules.len(), nrules);
    (rules, indexmap["in"], pstr)
}

fn part_1(input: &str) -> usize {
    let (rules, start_rule, propstr) = parse_input(input);
    propstr
        .lines()
        .map(|line| {
            let props = {
                let mut props = [0usize; 4];
                for prop in line
                    .trim_end_matches('}')
                    .trim_start_matches('{')
                    .split(',')
                {
                    let (attr, val) = prop.split_once('=').expect("Cannot parse property string");
                    props[attr_index(attr)] =
                        val.parse::<usize>().expect("Cannot parse property value");
                }
                props
            };
            let mut ri = start_rule;
            loop {
                match match &rules[ri] {
                    Rule::Condition(op, lhs, rhs, target) => {
                        if match op {
                            Op::Lesser => props[*lhs] < *rhs,
                            Op::Greater => props[*lhs] > *rhs,
                        } {
                            target
                        } else {
                            ri += 1;
                            continue;
                        }
                    }
                    Rule::Default(target) => target,
                } {
                    Target::Workflow(r) => ri = *r,
                    Target::Accept => {
                        return props.iter().sum();
                    }
                    Target::Reject => {
                        return 0usize;
                    }
                }
            }
        })
        .sum()
}

fn part_2(input: &str) -> usize {
    let (rules, start_rule, _) = parse_input(input);
    let mut stack = vec![([(1, 4001); 4], start_rule)];
    let mut combinations = 0usize;
    while let Some((mut props, ri)) = stack.pop() {
        if props.iter().any(|(min, max)| min >= max) {
            // Empty range.
            continue;
        }
        let (props, target) = match &rules[ri] {
            Rule::Condition(op, lhs, rhs, target) => {
                let (min, max) = props[*lhs];
                let (passed, failed) = match op {
                    Op::Lesser => {
                        let newmax = usize::min(max, *rhs);
                        let mut failed = props;
                        props[*lhs] = (min, newmax);
                        failed[*lhs] = (newmax, max);
                        (props, failed)
                    }
                    Op::Greater => {
                        let newmin = usize::max(min, *rhs + 1);
                        let mut failed = props;
                        failed[*lhs] = (min, newmin);
                        props[*lhs] = (newmin, max);
                        (props, failed)
                    }
                };
                // Failed cases move on to the next rule.
                stack.push((failed, ri + 1));
                (passed, target)
            }
            Rule::Default(target) => (props, target),
        };
        match target {
            Target::Workflow(r) => stack.push((props, *r)),
            Target::Accept => {
                combinations += props.iter().map(|(min, max)| max - min).product::<usize>()
            }
            Target::Reject => {}
        }
    }
    combinations
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 19114);
    assert_eq!(part_1(INPUT), 368523);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 167409079868000);
    assert_eq!(part_2(INPUT), 124167549767307);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}
";

const INPUT: &str = include_str!("../../../inputs/2023/day_19.txt");
