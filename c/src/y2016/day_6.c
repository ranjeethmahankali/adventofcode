// clang-format off
/**
--- Day 6: Signals and Noise ---

Something is jamming your communications with Santa. Fortunately, your signal is only partially jammed, and protocol in situations like
this is to switch to a simple repetition code to get the message through.

In this model, the same message is sent repeatedly. You've recorded the repeating message signal (your puzzle input), but the data seems
quite corrupted - almost too badly to recover. Almost.

All you need to do is figure out which character is most frequent for each position. For example, suppose you had recorded the following
messages:

eedadn
drvtee
eandsr
raavrd
atevrs
tsrnev
sdttsa
rasrtv
nssdts
ntnada
svetve
tesnvt
vntsnd
vrdear
dvrsen
enarar

The most common character in the first column is e; in the second, a; in the third, s, and so on. Combining these characters returns the
error-corrected message, easter.

Given the recording in your puzzle input, what is the error-corrected version of the message being sent?

--- Part Two ---

Of course, that would be the message - if you hadn't agreed to use a modified repetition code instead.

In this modified code, the sender instead transmits what looks like random data, but for each character, the character they actually want
to send is slightly less likely than the others. Even after signal-jamming noise, you can look at the letter distributions in each column and
choose the least common letter to reconstruct the original message.

In the above example, the least common character in the first column is a; in the second, d, and so on. Repeating this process for the
remaining characters produces the original message, advent.

Given the recording in your puzzle input and this new decoding methodology, what is the original message that Santa is trying to send?
*/
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

#define MAX_OUTPUT 8

static void solve(char *input,
                  char  hi_output[MAX_OUTPUT + 1],
                  char  lo_output[MAX_OUTPUT + 1])
{
  memset(hi_output, 0, MAX_OUTPUT);
  memset(lo_output, 0, MAX_OUTPUT);
  size_t pass_len = 0, total_len = strlen(input), n_lines = 0;
  {
    char *line_end = memchr(input, '\n', 2 * MAX_OUTPUT);
    REQUIRE(line_end != NULL);
    pass_len = (size_t)(line_end - input);
    REQUIRE((total_len % (pass_len + 1)) == 0);
    REQUIRE(pass_len <= MAX_OUTPUT);
    n_lines = total_len / (pass_len + 1);
  }
  uint64_t const mask                   = 0xffffffffffffffff >> (64 - pass_len * 8);
  uint32_t       counts[26][MAX_OUTPUT] = {0};
  for (size_t i = 0; i < n_lines; ++i, input += pass_len + 1) {
    uint64_t block = 0;
    memcpy(&block, input, MAX_OUTPUT);
    block -= ((uint64_t)'a' * 0x0101010101010101) & mask;
    for (size_t j = 0; j < pass_len; ++j) ++counts[(block >> (j * 8)) & 0xff][j];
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
  char hi_output[MAX_OUTPUT + 1] = {0}, lo_output[MAX_OUTPUT + 1] = {0};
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
  char high_output[MAX_OUTPUT + 1] = {0}, low_output[MAX_OUTPUT + 1] = {0};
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
