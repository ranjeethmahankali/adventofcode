// clang-format off
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

#define MAX_OUTPUT 16

static void part_1(char *input, char output[MAX_OUTPUT])
{
  memset(output, 0, MAX_OUTPUT);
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
  uint32_t best_counts[MAX_OUTPUT] = {0};
  memset(output, 'a', pass_len);
  memcpy(best_counts, counts[0], 26);
  for (size_t i = 1; i < 26; ++i) {
    for (size_t j = 0; j < pass_len; ++j) {
      if (counts[i][j] > best_counts[j]) {
        best_counts[j] = counts[i][j];
        output[j]      = 'a' + (uint8_t)i;
      }
    }
  }
}

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void t_part_1(void)
{
  char output[MAX_OUTPUT] = {0};
  part_1(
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
    output);
  REQUIRE(strcmp(output, "easter") == 0);
  part_1(INPUT, output);
  REQUIRE(strcmp(output, "easter") == 0);
}

static void b_part_1(void)
{
  char output[MAX_OUTPUT] = {0};
  part_1(INPUT, output);
  black_box(output);
}

static Case const TESTS[] = {
  {"part_1", t_part_1},
};

static Case const BENCHES[] = {
  {"part_1", b_part_1},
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
