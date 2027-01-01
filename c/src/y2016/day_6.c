// clang-format off
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

#define MAX_OUTPUT 16

static void solve(char *input, char hi_output[MAX_OUTPUT], char lo_output[MAX_OUTPUT])
{
  memset(hi_output, 0, MAX_OUTPUT);
  memset(lo_output, 0, MAX_OUTPUT);
  size_t pass_len = 0, total_len = strlen(input), n_lines = 0;
  {
    char *line_end = memchr(input, '\n', 2 * MAX_OUTPUT);
    REQUIRE(line_end != NULL);
    pass_len = (size_t)(line_end - input);
    REQUIRE((total_len % (pass_len + 1)) == 0);
    n_lines = total_len / (pass_len + 1);
  }
  uint32_t counts[26][MAX_OUTPUT] = {0};
  for (size_t i = 0; i < n_lines; ++i) {
    char  *end = input + pass_len;
    size_t pos = 0;
    while (input != end) {
      char const c = *(input++);
      ++counts[(c - 'a')][pos++];
    }
    ++input;  // Skip the new line.
  }
  uint32_t high_counts[MAX_OUTPUT] = {0}, low_counts[MAX_OUTPUT] = {0};
  memset(hi_output, 0xff, pass_len);
  memset(lo_output, 0xff, pass_len);
  memset(low_counts, 0xff, sizeof(low_counts));
  memset(high_counts, 0, sizeof(high_counts));
  for (size_t i = 0; i < 26; ++i) {
    for (size_t j = 0; j < pass_len; ++j) {
      uint32_t const count = counts[i][j];
      if (count > high_counts[j]) {
        high_counts[j] = count;
        hi_output[j]   = 'a' + (uint8_t)i;
      }
      if (count < low_counts[j] && count > 0) {
        low_counts[j] = count;
        lo_output[j]  = 'a' + (uint8_t)i;
      }
    }
  }
}

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void t_solve(void)
{
  char hi_output[MAX_OUTPUT] = {0}, lo_output[MAX_OUTPUT] = {0};
  solve(
    "eedadn\n"
    "drvtee\n"
    "eandsr\n"
    "raavrd\n"
    "atevrs\n"
    "tsrnev\n"
    "sdttsa\n"
    "rasrtv\n"
    "nssdts\n"
    "ntnada\n"
    "svetve\n"
    "tesnvt\n"
    "vntsnd\n"
    "vrdear\n"
    "dvrsen\n"
    "enarar\n",
    hi_output,
    lo_output);
  REQUIRE(strcmp(hi_output, "easter") == 0);
  REQUIRE(strcmp(lo_output, "advent") == 0);
  solve(INPUT, hi_output, lo_output);
  REQUIRE(strcmp(hi_output, "bjosfbce") == 0);
  REQUIRE(strcmp(lo_output, "veqfxzfx") == 0);
}

static void b_solve(void)
{
  char high_output[MAX_OUTPUT] = {0}, low_output[MAX_OUTPUT] = {0};
  solve(INPUT, high_output, low_output);
  black_box(high_output);
  black_box(low_output);
}

static Case const TESTS[] = {
  {"solve", t_solve},
};

static Case const BENCHES[] = {
  {"solve", b_solve},
};

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2016/day_6.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_6.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

Day const DAY_2016_6 = {
  .name      = "2016_day_6",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
