// clang-format off
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <util.h>

static uint32_t part_1(char *input)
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

static uint32_t part_2(char *input)
{
  uint32_t total = 0;
  for (char *c = input; *c != '\0';) {
    uint32_t sides[3][3];
    for (uint32_t row = 0; row < 3; ++row) {
      for (uint32_t col = 0; col < 3; ++col) {
        uint32_t side       = 0;
        char    *end        = c + 5;
        uint32_t multiplier = 1;
        for (char *read = end - 1; read >= c && *read != ' '; --read) {
          side += multiplier * (*read - '0');
          multiplier *= 10;
        }
        c               = end;
        sides[col][row] = side;
      }
      while (*c == '\n') ++c;  // Skip the new line.
    }
    for (uint32_t col = 0; col < 3; ++col) {
      if (sides[col][0] + sides[col][1] > sides[col][2] &&
          sides[col][1] + sides[col][2] > sides[col][0] &&
          sides[col][2] + sides[col][0] > sides[col][1]) {
        ++total;
      }
    }
  }
  return total;
}

static char *INPUT = NULL;  // Read by setup, freed by teardown.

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

static void t_part_1(void)
{
  REQUIRE(part_1("    5   10   25") == 0);
  REQUIRE(part_1(INPUT) == 982);
}

static void t_part_2(void)
{
  REQUIRE(part_2(INPUT) == 1826);
}

static void b_part_1(void)
{
  uint32_t const answer = part_1(INPUT);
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

Day const DAY_2016_3 = {
  .name      = "2016_day_3",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
