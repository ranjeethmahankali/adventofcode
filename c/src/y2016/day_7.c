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

typedef union
{
  uint32_t letters[26];
  uint64_t blocks[13];
} BitSet;

static inline void find_aba(StrView sv, BitSet *bset)
{
  char *end = sv.end - 2;
  for (char *c = sv.start; c < end; ++c) {
    if (c[0] == c[2] && c[0] != c[1]) bset->letters[c[0] - 'a'] |= 1u << (c[1] - 'a');
  }
}

static inline void find_bab(StrView sv, BitSet *bset)
{
  char *end = sv.end - 2;
  for (char *c = sv.start; c < end; ++c) {
    if (c[0] == c[2] && c[0] != c[1]) bset->letters[c[1] - 'a'] |= 1u << (c[0] - 'a');
  }
}

static struct Result
{
  uint32_t part_1;
  uint32_t part_2;
} solve(char *input_str)
{
  StrView       input  = sv_trim(sv_from_str(input_str));
  struct Result result = {0};
  while (!sv_is_empty(input)) {
    BitSet  aba_outside = {0}, bab_inside = {0};
    StrView line             = sv_split_line(&input);
    bool    has_abba_outside = false, has_abba_inside = false;
    while (!sv_is_empty(line)) {
      StrView outside = sv_split_at_delim(&line, '[');
      if (sv_is_empty(outside))
        continue;
      else {
        has_abba_outside |= has_abba(outside);
        find_aba(outside, &aba_outside);
      }
      StrView inside = sv_split_at_delim(&line, ']');
      if (sv_is_empty(inside))
        continue;
      else {
        has_abba_inside |= has_abba(inside);
        find_bab(inside, &bab_inside);
      }
    }
    if (has_abba_outside && !has_abba_inside) ++result.part_1;
    for (size_t i = 0; i < ARRAY_LEN(aba_outside.blocks); ++i) {
      if (aba_outside.blocks[i] & bab_inside.blocks[i]) {
        ++result.part_2;
        break;
      }
    }
  }
  return result;
}

static void t_solve(void)
{
  REQUIRE(1 == solve("abba[mnop]qrst").part_1);
  REQUIRE(0 == solve("abcd[bddb]xyyx").part_1);
  REQUIRE(0 == solve("aaaa[qwer]tyui").part_1);
  REQUIRE(1 == solve("ioxxoj[asdfgh]zxcvbn").part_1);
  REQUIRE(1 == solve("aba[bab]xyz").part_2);
  REQUIRE(0 == solve("xyx[xyx]xyx").part_2);
  REQUIRE(1 == solve("aaa[kek]eke").part_2);
  REQUIRE(1 == solve("zazbz[bzb]cdb").part_2);
  struct Result const result = solve(INPUT);
  REQUIRE(110 == result.part_1);
  REQUIRE(242 == result.part_2);
}

static void b_solve(void)
{
  struct Result const answer = solve(INPUT);
  black_box(&answer);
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
