// clang-format off
/**
--- Day 3: Squares With Three Sides ---

Now that you can think clearly, you move deeper into the labyrinth of hallways and office furniture that makes up this part of Easter
Bunny HQ. This must be a graphic design department; the walls are covered in specifications for triangles.

Or are they?

The design document gives the side lengths of each triangle it describes, but... 5 10 25? Some of these aren't triangles. You can't help but
mark the impossible ones.

In a valid triangle, the sum of any two sides must be larger than the remaining side. For example, the "triangle" given above is impossible,
because 5 + 10 is not larger than 25.

In your puzzle input, how many of the listed triangles are possible?

--- Part Two ---

Now that you've helpfully marked up their design documents, it occurs to you that triangles are specified in groups of three vertically. Each
set of three numbers in a column specifies a triangle. Rows are unrelated.

For example, given the following specification, numbers with the same hundreds digit would be part of the same triangle:

101 301 501
102 302 502
103 303 503
201 401 601
202 402 602
203 403 603

In your puzzle input, and instead reading by columns, how many of the listed triangles are possible?
*/
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static uint32_t part_1_naive_approach(char *input)
{
  uint32_t total = 0;
  for (char *c = input; *c != '\0';) {
    uint32_t sides[3];
    for (uint32_t i = 0; i < 3; ++i) {
      uint32_t side       = 0;
      char    *end        = c + 5;
      uint32_t multiplier = 1;
      for (char *read = end - 1; read >= c && *read != ' '; --read) {
        side += multiplier * (*read - '0');
        multiplier *= 10;
      }
      c        = end;
      sides[i] = side;
    }
    while (*c == '\n') ++c;  // Skip the new line.
    if (sides[0] + sides[1] > sides[2] && sides[1] + sides[2] > sides[0] &&
        sides[2] + sides[0] > sides[1]) {
      ++total;
    }
  }
  return total;
}

static inline uint16_t parse_three_digits(char *c)
{
  return (*c & 0xf) * 100 + (*(c + 1) & 0xf) * 10 + (*(c + 2) & 0xf);
}

static uint32_t part_1_specialized_parsing(char *input)
{
  size_t const count = strlen(input);
  REQUIRE_WITH_MSG(
    count % 16 == 0,
    "Our specialized parsing a multiple of 3 lines, with each line at 16 bytes.");
  size_t const rows  = count / 16;
  uint32_t     total = 0;
  for (size_t row = 0; row < rows; ++row, input += 16) {
    uint16_t sides[3] = {parse_three_digits(input + 2),
                         parse_three_digits(input + 7),
                         parse_three_digits(input + 12)};
    if (sides[0] + sides[1] > sides[2] && sides[1] + sides[2] > sides[0] &&
        sides[2] + sides[0] > sides[1]) {
      ++total;
    }
  }
  return total;
}

static uint32_t part_2(char *input)
{
  size_t const count = strlen(input);
  REQUIRE_WITH_MSG(
    count % 16 == 0,
    "Our specialized parsing a multiple of 3 lines, with each line at 16 bytes.");
  size_t const rows  = count / 16;
  uint32_t     total = 0;
  for (size_t row = 0; row < rows;) {
    uint16_t sides[3][3] = {0};
    for (size_t i = 0; i < 3; ++i, ++row, input += 16) {
      sides[i][0] = parse_three_digits(input + 2);
      sides[i][1] = parse_three_digits(input + 7);
      sides[i][2] = parse_three_digits(input + 12);
    }
    for (size_t col = 0; col < 3; ++col) {
      if (sides[0][col] + sides[1][col] > sides[2][col] &&
          sides[1][col] + sides[2][col] > sides[0][col] &&
          sides[2][col] + sides[0][col] > sides[1][col]) {
        ++total;
      }
    }
  }
  return total;
}

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void t_part_1(void)
{
  REQUIRE(part_1_naive_approach("    5   10   25\n") == 0);
  REQUIRE(part_1_naive_approach(INPUT) == 982);
  REQUIRE(part_1_specialized_parsing("    5   10   25\n") == 0);
  REQUIRE(part_1_specialized_parsing(INPUT) == 982);
}

static void t_part_2(void)
{
  REQUIRE(part_2(INPUT) == 1826);
}

static void b_part_1(void)
{
  uint32_t const answer = part_1_specialized_parsing(INPUT);
  black_box(&answer);
}

static void b_part_2(void)
{
  uint32_t const answer = part_2(INPUT);
  black_box(&answer);
}

static Case const TESTS[] = {
  {"part_1", t_part_1},
  {"part_2", t_part_2},
};

static Case const BENCHES[] = {
  {"part_1", b_part_1},
  {"part_2", b_part_2},

};

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2016/day_3.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_3.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

Day const DAY_2016_3 = {
  .name      = "2016_day_3",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
