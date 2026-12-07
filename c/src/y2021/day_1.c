// clang-format off
/**
--- Day 1: Sonar Sweep ---

You're minding your own business on a ship at sea when the overboard alarm goes off! You rush to see if you can help. Apparently, one of
the Elves tripped and accidentally sent the sleigh keys flying into the ocean!

Before you know it, you're inside a submarine the Elves keep ready for situations like this. It's covered in Christmas lights (because of
course it is), and it even has an experimental antenna that should be able to track the keys if you can boost its signal strength high
enough; there's a little meter that indicates the antenna's signal strength by displaying 0-50 stars.

Your instincts tell you that in order to save Christmas, you'll need to get all fifty stars by December 25th.

Collect stars by solving puzzles. Two puzzles will be made available on each day in the Advent calendar; the second puzzle is unlocked when
you complete the first. Each puzzle grants one star. Good luck!

As the submarine drops below the surface of the ocean, it automatically performs a sonar sweep of the nearby sea floor. On a small
screen, the sonar sweep report (your puzzle input) appears: each line is a measurement of the sea floor depth as the sweep looks further
and further away from the submarine.

For example, suppose you had the following report:

199
200
208
210
200
207
240
269
260
263

This report indicates that, scanning outward from the submarine, the sonar sweep found depths of 199, 200, 208, 210, and so on.

The first order of business is to figure out how quickly the depth increases, just so you know what you're dealing with - you never know if
the keys will get carried into deeper water by an ocean current or a fish or something.

To do this, count the number of times a depth measurement increases from the previous measurement. (There is no measurement before
the first measurement.) In the example above, the changes are as follows:

199 (N/A - no previous measurement)
200 (increased)
208 (increased)
210 (increased)
200 (decreased)
207 (increased)
240 (increased)
269 (increased)
260 (decreased)
263 (increased)

In this example, there are 7 measurements that are larger than the previous measurement.

How many measurements are larger than the previous measurement?

--- Part Two ---

Considering every single measurement isn't as useful as you expected: there's just too much noise in the data.

Instead, consider sums of a three-measurement sliding window. Again considering the above example:

199  A
200  A B
208  A B C
210    B C D
200  E   C D
207  E F   D
240  E F G
269    F G H
260      G H
263        H

Start by comparing the first and second three-measurement windows. The measurements in the first window are marked A (199, 200, 208);
their sum is 199 + 200 + 208 = 607. The second window is marked B (200, 208, 210); its sum is 618. The sum of measurements in the
second window is larger than the sum of the first, so this first comparison increased.

Your goal now is to count the number of times the sum of measurements in this sliding window increases from the previous sum. So, compare
A with B, then compare B with C, then C with D, and so on. Stop when there aren't enough measurements left to create a new
three-measurement sum.

In the above example, the sum of each three-measurement window is as follows:

A: 607 (N/A - no previous sum)
B: 618 (increased)
C: 618 (no change)
D: 617 (decreased)
E: 647 (increased)
F: 716 (increased)
G: 769 (increased)
H: 792 (increased)

In this example, there are 5 sums that are larger than the previous sum.

Consider sums of a three-measurement sliding window. How many sums are larger than the previous sum?
*/
// clang-format on

#include <case.h>
#include <stdint.h>
#include <util.h>

static inline char const *read_input_once(void)
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2021/day_1.txt");
  }
  return INPUT;
}

static inline uint32_t parse_integer(StrView line)
{
  uint32_t n = 0;
  for (char *c = line.start; c < line.end; ++c) {
    n = n * 10 + (uint32_t)(*c - '0');
  }
  return n;
}

static uint32_t part_1(char const *input_str)
{
  StrView  input = sv_trim(sv_from_str((char *)input_str));
  StrView  line  = sv_split_line(&input);
  uint32_t value = parse_integer(line);
  uint32_t count = 0;
  while (!sv_is_empty(input)) {
    line          = sv_split_line(&input);
    uint32_t next = parse_integer(line);
    if (next > value) {
      ++count;
    }
    value = next;
  }
  return count;
}

typedef struct
{
  uint32_t numbers[3];
  uint8_t  pos;
} Ring;

static inline uint32_t ring_push(Ring *ring, uint32_t value)
{
  uint32_t old             = ring->numbers[ring->pos];
  ring->numbers[ring->pos] = value;
  ring->pos                = (ring->pos + 1) % 3;
  return old;
}

static uint32_t part_2(char const *input_str)
{
  StrView  input = sv_trim(sv_from_str((char *)input_str));
  StrView  line  = {0};
  Ring     ring  = {0};
  uint32_t sum   = 0;
  for (size_t i = 0; i < 3 && !sv_is_empty(input); ++i) {
    line = sv_split_line(&input);
    ring_push(&ring, parse_integer(line));
  }
  uint32_t counter = 0;
  while (!sv_is_empty(input)) {
    line              = sv_split_line(&input);
    uint32_t next     = parse_integer(line);
    uint32_t old      = ring_push(&ring, next);
    uint32_t next_sum = sum - old + next;
    if (next_sum > sum) {
      ++counter;
    }
    sum = next_sum;
  }
  return counter;
}

static void t_part_1(void)
{
  REQUIRE(7 == part_1("199\n"
                      "200\n"
                      "208\n"
                      "210\n"
                      "200\n"
                      "207\n"
                      "240\n"
                      "269\n"
                      "260\n"
                      "263\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(1529 == part_1(input));
}

static void t_part_2(void)
{
  REQUIRE(5 == part_2("199\n"
                      "200\n"
                      "208\n"
                      "210\n"
                      "200\n"
                      "207\n"
                      "240\n"
                      "269\n"
                      "260\n"
                      "263\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(1567 == part_2(input));
}

static void b_part_1(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t answer = part_1(input);
  black_box(&answer);
}

static void b_part_2(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t answer = part_2(input);
  black_box(&answer);
}

void register_2021_day_1(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2021_day_1_part_1", t_part_1})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2021_day_1_part_2", t_part_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2021_day_1_part_1", b_part_1})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2021_day_1_part_2", b_part_2})) == OK);
}
