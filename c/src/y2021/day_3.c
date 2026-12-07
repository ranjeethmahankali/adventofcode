// clang-format off
/**
--- Day 3: Binary Diagnostic ---

The submarine has been making some odd creaking noises, so you ask it to produce a diagnostic report just in case.

The diagnostic report (your puzzle input) consists of a list of binary numbers which, when decoded properly, can tell you many useful
things about the conditions of the submarine. The first parameter to check is the power consumption.

You need to use the binary numbers in the diagnostic report to generate two new binary numbers (called the gamma rate and the epsilon
rate). The power consumption can then be found by multiplying the gamma rate by the epsilon rate.

Each bit in the gamma rate can be determined by finding the most common bit in the corresponding position of all numbers in the diagnostic
report. For example, given the following diagnostic report:

00100
11110
10110
10111
10101
01111
00111
11100
10000
11001
00010
01010

Considering only the first bit of each number, there are five 0 bits and seven 1 bits. Since the most common bit is 1, the first bit of the
gamma rate is 1.

The most common second bit of the numbers in the diagnostic report is 0, so the second bit of the gamma rate is 0.

The most common value of the third, fourth, and fifth bits are 1, 1, and 0, respectively, and so the final three bits of the gamma rate are
110.

So, the gamma rate is the binary number 10110, or 22 in decimal.

The epsilon rate is calculated in a similar way; rather than use the most common bit, the least common bit from each position is used. So,
the epsilon rate is 01001, or 9 in decimal. Multiplying the gamma rate (22) by the epsilon rate (9) produces the power consumption, 198.

Use the binary numbers in your diagnostic report to calculate the gamma rate and epsilon rate, then multiply them together. What is the
power consumption of the submarine? (Be sure to represent your answer in decimal, not binary.)
*/
// clang-format on

#include <case.h>
#include <stdint.h>
#include <stdlib.h>
#include <util.h>

static inline char const *read_input_once(void)
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2021/day_3.txt");
  }
  return INPUT;
}

static uint32_t part_1(char const *input_str)
{
  StrView input   = sv_trim(sv_from_str((char *)input_str));
  char   *newline = sv_find(input, '\n');
  REQUIRE(newline != NULL);
  size_t const cols = (size_t)(newline - input.start);
  REQUIRE(cols < 16);
  uint32_t zero_counts[16] = {0}, one_counts[16] = {0};
  // Process the first line.
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    for (size_t i = 0; i < cols; ++i) {
      switch (line.start[i]) {
      case '0':
        ++zero_counts[i];
        break;
      case '1':
        ++one_counts[i];
        break;
      default:
        REQUIRE(false);  // Never happens.
      }
    }
  }
  uint32_t gamma = 0, epsilon = 0;
  for (size_t i = 0, r = cols - 1; i < cols; ++i, --r) {
    if (one_counts[r] > zero_counts[r]) {
      gamma |= (1 << i);
    }
    else {
      epsilon |= (1 << i);
    }
  }
  return gamma * epsilon;
}

static int cmp_u32(void const *a, void const *b)
{
  uint32_t x = *((uint32_t *)a);
  uint32_t y = *((uint32_t *)b);
  if (x < y) {
    return -1;
  }
  else if (x == y) {
    return 0;
  }
  else {
    return 1;
  }
}

static uint32_t part_2(char const *input_str)
{
  StrView input = sv_trim(sv_from_str((char *)input_str));
  size_t  cols  = 0;
  {
    char *newline = sv_find(input, '\n');
    REQUIRE(newline != NULL);
    cols = (size_t)(newline - input.start);
  }
  // Parse all numbers;
  uint32_t *candidates = NULL;
  while (!sv_is_empty(input)) {
    StrView  line = sv_split_line(&input);
    uint32_t cand = 0;
    for (size_t i = 0; i < cols; ++i) {
      cand <<= 1;
      if (line.start[i] == '1') {
        cand |= 1;
      }
    }
    arr_push(candidates, cand);
  }
  qsort(candidates, arr_len(candidates), sizeof(*candidates), cmp_u32);
  uint32_t oxygen = 0, co2 = 0;
  {
    // Reduce the range for oxygen values.
    uint32_t *begin = candidates, *end = arr_end(candidates);
    for (size_t col = cols - 1; col < cols && (end - begin) > 1; --col) {
      // TODO: Below search can go faster with a binary search.
      uint32_t *mid = end;
      for (uint32_t *c = begin; c < end; ++c) {
        if ((*c) & (1 << col)) {
          mid = c;
          break;
        }
      }
      if ((mid - begin) > (end - mid)) {  // Zeros won the vote this round.
        end = mid;
      }
      else {  // Ones won the vote this round.
        begin = mid;
      }
    }
    oxygen = *begin;
  }
  {
    // Reduce the range for co2 values.
    uint32_t *begin = candidates, *end = arr_end(candidates);
    for (size_t col = cols - 1; col < cols && (end - begin) > 1; --col) {
      // TODO: Below search can go faster with a binary search.
      uint32_t *mid = end;
      for (uint32_t *c = begin; c < end; ++c) {
        if ((*c) & (1 << col)) {
          mid = c;
          break;
        }
      }
      if ((mid - begin) > (end - mid)) {  // Zeros won the vote this round.
        begin = mid;
      }
      else {  // Ones won the vote this round.
        end = mid;
      }
    }
    co2 = *begin;
  }
  arr_free(candidates);
  return oxygen * co2;
}

static const char *EXAMPLE =
  "00100\n"
  "11110\n"
  "10110\n"
  "10111\n"
  "10101\n"
  "01111\n"
  "00111\n"
  "11100\n"
  "10000\n"
  "11001\n"
  "00010\n"
  "01010\n";

static void t_part_1(void)
{
  REQUIRE(198 == part_1(EXAMPLE));
  char const *input = read_input_once();
  REQUIRE(738234 == part_1(input));
}

static void t_part_2(void)
{
  REQUIRE(230 == part_2(EXAMPLE));
  char const *input = read_input_once();
  REQUIRE(3969126 == part_2(input));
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

void register_2021_day_3(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2021_day_3_part_1", t_part_1})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2021_day_3_part_2", t_part_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2021_day_3_part_1", b_part_1})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2021_day_3_part_2", b_part_2})) == OK);
}
