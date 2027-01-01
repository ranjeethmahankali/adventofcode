// clang-format off
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static inline bool has_abba(StrView sv)
{
  char *end = sv.end - 3;
  for (char *c = sv.start; c < end;) {
    uint32_t block;
    memcpy(&block, c, sizeof(block));
    block ^= (block >> 8) | (block << 24);
    // Adding this sets the top bit of each byte to 1, only if that byte is nonzero. Same
    // as how adding 99 to a number only makes the hundreds digit non zero, only if the
    // number smaller than 99 is non-zero.
    block += 0x7f7f7f7f;
    block &= 0x80808080;  // Just keep the top bit of each byte.
    block >>= 7;
    switch (block) {
    case 0x00010001:  // abba
      return true;
    case 0x01000100:  // aabb
    case 0x00000101:  // abaa
    case 0x01000101:  // abcc
      ++c;
      break;
    case 0x00000000:  // aaaa
    case 0x01000001:  // abbb
      c += 3;
      break;
    default:
      c += 2;
      break;
    }
  }
  return false;
}

static uint32_t part_1(char *input_str)
{
  StrView  input = sv_trim(sv_from_str(input_str));
  uint32_t count = 0;
  while (!sv_is_empty(input)) {
    StrView line        = sv_split_line(&input);
    bool    has_outside = false, has_inside = false;
    while (!sv_is_empty(line)) {
      StrView outside = sv_split_at_delim(&line, '[');
      if (sv_is_empty(outside))
        continue;
      else
        has_outside |= has_abba(outside);
      StrView inside = sv_split_at_delim(&line, ']');
      if (sv_is_empty(inside))
        continue;
      else
        has_inside |= has_abba(inside);
    }
    if (has_outside && !has_inside) ++count;
  }
  return count;
}

/* static inline uint16_t find_aba(StrView sv) { */

/* } */

/* static uint32_t part_2(char *input_str) */
/* { */
/*   uint32_t inside[26] = {0}, outside[26] = {0}; */
/* } */

static void t_part_1(void)
{
  REQUIRE(1 == part_1("abba[mnop]qrst"));
  REQUIRE(0 == part_1("abcd[bddb]xyyx"));
  REQUIRE(0 == part_1("aaaa[qwer]tyui"));
  REQUIRE(1 == part_1("ioxxoj[asdfgh]zxcvbn"));
  REQUIRE(110 == part_1(INPUT));
}

static void b_part_1(void)
{
  uint32_t const answer = part_1(INPUT);
  black_box(&answer);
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
  INPUT = read_file_as_string("inputs/2016/day_7.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_7.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

Day const DAY_2016_7 = {
  .name      = "2016_day_7",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
