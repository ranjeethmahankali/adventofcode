// clang-format off
/**
--- Day 2: Bathroom Security ---

You arrive at Easter Bunny Headquarters under cover of darkness. However, you left in such a rush that you forgot to use the bathroom!
Fancy office buildings like this one usually have keypad locks on their bathrooms, so you search the front desk for the code.

"In order to improve security," the document you find says, "bathroom codes will no longer be written down. Instead, please memorize
and follow the procedure below to access the bathrooms."

The document goes on to explain that each button to be pressed can be found by starting on the previous button and moving to adjacent
buttons on the keypad: U moves up, D moves down, L moves left, and R moves right. Each line of instructions corresponds to one button,
starting at the previous button (or, for the first line, the "5" button); press whatever button you're on at the end of each line. If a move
doesn't lead to a button, ignore it.

You can't hold it much longer, so you decide to figure out the code as you walk to the bathroom. You picture a keypad like this:

1 2 3
4 5 6
7 8 9

Suppose your instructions are:

ULL
RRDDD
LURDL
UUUUD

* You start at "5" and move up (to "2"), left (to "1"), and left (you can't, and stay on "1"), so the first button is 1.
* Starting from the previous button ("1"), you move right twice (to "3") and then down three times (stopping at "9" after two moves and
 ignoring the third), ending up with 9.
* Continuing from "9", you move left, up, right, down, and left, ending with 8.
* Finally, you move up four times (stopping at "2"), then down once, ending with 5.

So, in this example, the bathroom code is 1985.

Your puzzle input is the instructions from the document you found at the front desk. What is the bathroom code?

--- Part Two ---

You finally arrive at the bathroom (it's a several minute walk from the lobby so visitors can behold the many fancy conference rooms and
water coolers on this floor) and go to punch in the code. Much to your bladder's dismay, the keypad is not at all like you imagined it.
Instead, you are confronted with the result of hundreds of man-hours of bathroom-keypad-design meetings:

    1
  2 3 4
5 6 7 8 9
  A B C
    D

You still start at "5" and stop when you're at an edge, but given the same instructions as above, the outcome is very different:

* You start at "5" and don't move at all (up and left are both edges), ending at 5.
* Continuing from "5", you move right twice and down three times (through "6", "7", "B", "D", "D"), ending at D.
* Then, from "D", you move five more times (through "D", "B", "C", "C", "B"), ending at B.
* Finally, after five more moves, you end at 3.

So, given the actual keypad layout, the code would be 5DB3.

Using the same instructions in your puzzle input, what is the correct bathroom code?
*/
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static uint32_t part_1_with_grid(char *input)
{
  uint32_t total = 0;
  uint8_t  x = 1, y = 1;
  bool     pressed = false;
  while (*input != '\0') {
    switch (*(input++)) {
    case 'U':
      if (y > 0) --y;
      pressed = false;
      break;
    case 'D':
      if (y < 2) ++y;
      pressed = false;
      break;
    case 'L':
      if (x > 0) --x;
      pressed = false;
      break;
    case 'R':
      if (x < 2) ++x;
      pressed = false;
      break;
    case '\n': {
      total   = total * 10 + (uint32_t)(y * 3 + x + 1);
      pressed = true;
      break;
    }
    default:
      goto end;
    }
  }
end:
  if (!pressed) total = total * 10 + (uint32_t)(y * 3 + x + 1);
  return total;
}

/*
  After staring at the ASCII representations of the characters U, D, L, and R for a
  while, and with a bit of trial and error, I found this hash function maps them to 0,
  1, 2, and 3 perfectly, and cheaply. This allows me to build a dense lookup table.

  hash(x) -> (x ^ (x >> 2)) & 3;

  |char| binary | hash |
  |----|--------|------|
  |   U| 1010101|     0|
  |   D| 1000100|     1|
  |   R| 1010010|     2|
  |   L| 1001100|     3|

  We will use this for below lookup table, to map the direction directly to the an index
  out of 4.

  Assuming the hash_dir function as the second index, we create the lookup table for the
  neighbor in that direction.

  1 2 3         0 1 2
  4 5 6   ===>  3 4 5    (we use 0 indexing)
  7 8 9         6 7 8
*/
static const uint64_t PART_1_LOOKUP[4] = {
  0ull | 1ull << 4 | 2ull << 8 | 0ull << 12 | 1ull << 16 | 2ull << 20 | 3ull << 24 |
    4ull << 28 | 5ull << 32,
  3ull | 4ull << 4 | 5ull << 8 | 6ull << 12 | 7ull << 16 | 8ull << 20 | 6ull << 24 |
    7ull << 28 | 8ull << 32,
  1ull | 2ull << 4 | 2ull << 8 | 4ull << 12 | 5ull << 16 | 5ull << 20 | 7ull << 24 |
    8ull << 28 | 8ull << 32,
  0ull | 0ull << 4 | 1ull << 8 | 3ull << 12 | 3ull << 16 | 4ull << 20 | 6ull << 24 |
    6ull << 28 | 7ull << 32,
};

static inline uint32_t hash_dir(char const dir)
{
  return (dir ^ (dir >> 2)) & 3;
}

static uint64_t PART_1_4_MOVE_LOOKUP[256] = {0};

static inline uint64_t fold_lookups_part_1(uint64_t const a, uint64_t const b)
{
  uint64_t out = 0;
  for (uint32_t i = 0; i < 9; ++i) {
    uint64_t pos = (a >> (i << 2)) & 0xf;
    pos          = (b >> (pos << 2)) & 0xf;
    out |= pos << (i << 2);
  }
  return out;
}

static inline uint64_t fold_lookups_part_2(uint64_t const a, uint64_t const b)
{
  uint64_t out = 0;
  for (uint32_t i = 0; i < 13; ++i) {
    uint64_t pos = (a >> (i << 2)) & 0xf;
    pos          = (b >> (pos << 2)) & 0xf;
    out |= pos << (i << 2);
  }
  return out;
}

static uint32_t part_1_forward_lookup(char *input)
{
  uint32_t total = 0;
  uint64_t digit = 4;  // Problem says 5 but we count from 0.
  for (char *c = input; *c != '\0'; ++c) {
    if (*c == '\n')
      total = total * 10 + (digit + 1);
    else
      // We use our hash function for lookup.
      digit = (PART_1_LOOKUP[hash_dir(*c)] >> (digit << 2)) & 0xf;
  }
  return total;
}

static uint32_t part_1_reverse_collapse(char *input_str)
{
  StrView  input = sv_trim(sv_from_str(input_str));
  uint32_t total = 0;
  uint32_t digit = 4;  // 5 - but we use 0 indexing.
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    // Initially assume the button can be anywhere.
    char    *c      = line.end - 1;
    uint64_t folded = PART_1_LOOKUP[hash_dir(*(c--))];
    while (c >= line.start) {
      // This table contains the subset of positions that the button can be present at,
      // after this movement. We fold this in. We use our hash function here.
      folded = fold_lookups_part_1(PART_1_LOOKUP[hash_dir(*(c--))], folded);
      // We want to check whether the same 4 bit pattern repeats 9 times. If it does, then
      // we collapsed to one answer, and can bail immediately. Earlier, I tried a single
      // one_hot bitmask to keep track of the `pos` we saw in above loop. That works fine,
      // but below trick shaved of another 50ns or so.
      //
      // Here's the construction of the rhs of the comparison below: If you take a 4 bit
      // number, and multipley it by 16, it is the same as left shifting it by 4 bits.
      // E.g. doubling a number is the same as left shifting by 1 bit. Now, if you
      // multiply the same 4 bit number with various powers of 16, then you're left
      // shifting that number by various multiples of 4 bits. If you add them all
      // together, you've effectively repeated the same 4 bit pattern. You can factore out
      // the 4 bit pattern out of the sum, and simply add up the powers of 16, then do one
      // multiplication at the end, and you get the same repeated bit pattern. Sum of
      // powers of 16 in hex looks like all ones. So the rhs below is just the lowest 4
      // bits of `folded` repeated 9 times. If that is equal to folded, we collapsed to
      // one answer.
      if (folded == (folded & 0xf) * 0x111111111) {
        digit = folded & 0xf;
        goto collapse;
      }
    }
    // The lookup table didn't collapse, so we lookup with the initial position.
    digit = (folded >> (digit << 2)) & 0xf;
  collapse:
    total = total * 10 + digit + 1;
  }
  return total;
}

static uint64_t part_1_strided_reverse_collapse(char *input_str)
{
  StrView  input = sv_trim(sv_from_str(input_str));
  uint32_t total = 0;
  uint32_t digit = 4;  // 5 - but we use 0 indexing.
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    // Initially assume the button can be anywhere.
    char    *c            = line.end - 1;
    uint64_t folded       = PART_1_LOOKUP[hash_dir(*(c--))];
    char    *start_plus_3 = line.start + 3;
    // This is the same as the previous method, except we use our 4 move precomputed
    // lookup table first to stride over the input 4 at a time in reverse, and do 1 move
    // at a time for the tail end.
    while (c > start_plus_3) {
      uint32_t mask = hash_dir(*(c--));
      mask |= hash_dir(*(c--)) << 2;
      mask |= hash_dir(*(c--)) << 4;
      mask |= hash_dir(*(c--)) << 6;
      folded = fold_lookups_part_1(PART_1_4_MOVE_LOOKUP[mask], folded);
      if (folded == (folded & 0xf) * 0x111111111) {
        digit = folded & 0xf;
        goto collapse;
      }
    }
    while (c >= line.start) {
      folded = fold_lookups_part_1(PART_1_LOOKUP[hash_dir(*(c--))], folded);
      if (folded == (folded & 0xf) * 0x111111111) {
        digit = folded & 0xf;
        goto collapse;
      }
    }
    // The lookup table didn't collapse, so we lookup with the initial position.
    digit = (folded >> (digit << 2)) & 0xf;
  collapse:
    total = total * 10 + digit + 1;
  }
  return total;
}

#define MAX_OUTPUT 8

static void part_2_with_grid(char *input, char output[MAX_OUTPUT])
{
  static char const KEYPAD[] =
    "__1__"
    "_234_"
    "56789"
    "_ABC_"
    "__D__";
  // If we place the origin of our coordinate system at the top left, and take right as
  // increasing x-axis, and down as y-axis, then then the starting position is (0, 2). The
  // boundary of valid keys is determined by the equaltion:
  //
  // abs(x - 2) + abs(y - 2) <= 2
  //
  // This is the implicit equation for the diamond shape of the keypad. Any movement that
  // pushes breaks the inequality pushes us out of the diamond, and hence is not a valid
  // movement.
  memset(output, 0, MAX_OUTPUT);
  int8_t  x = 0, y = 2;
  uint8_t write   = 0;
  bool    pressed = false;
  while (*input != '\0') {
    switch (*(input++)) {
    case 'U':
      if (abs(x - 2) + abs(--y - 2) > 2) ++y;
      pressed = false;
      break;
    case 'D':
      if (abs(x - 2) + abs(++y - 2) > 2) --y;
      pressed = false;
      break;
    case 'L':
      if (abs(--x - 2) + abs(y - 2) > 2) ++x;
      pressed = false;
      break;
    case 'R':
      if (abs(++x - 2) + abs(y - 2) > 2) --x;
      pressed = false;
      break;
    case '\n':
      output[write++] = KEYPAD[y * 5 + x];
      pressed         = true;
      break;
    default:
      return;
    }
  }
  if (!pressed) output[write++] = KEYPAD[y * 5 + x];
}

static const char PART_2_KEYPAD[] = "123456789ABCD";

/// Hand write the lookup with the same 4 bit packing, same zero indexing of part 1.
static const uint64_t PART_2_LOOKUP[4] = {
  0ull | 1ull << 4 | 0ull << 8 | 3ull << 12 | 4ull << 16 | 1ull << 20 | 2ull << 24 |
    3ull << 28 | 8ull << 32 | 5ull << 36 | 6ull << 40 | 7ull << 44 | 10ull << 48,
  2ull | 5ull << 4 | 6ull << 8 | 7ull << 12 | 4ull << 16 | 9ull << 20 | 10ull << 24 |
    11ull << 28 | 8ull << 32 | 9ull << 36 | 12ull << 40 | 11ull << 44 | 12ull << 48,
  0ull | 2ull << 4 | 3ull << 8 | 3ull << 12 | 5ull << 16 | 6ull << 20 | 7ull << 24 |
    8ull << 28 | 8ull << 32 | 10ull << 36 | 11ull << 40 | 11ull << 44 | 12ull << 48,
  0ull | 1ull << 4 | 1ull << 8 | 2ull << 12 | 4ull << 16 | 4ull << 20 | 5ull << 24 |
    6ull << 28 | 7ull << 32 | 9ull << 36 | 9ull << 40 | 10ull << 44 | 12ull << 48,
};

static uint64_t PART_2_4_MOVE_LOOKUP[256] = {0};

/**
For part_1, I went through multiple progressive iterations, of speed up as I built up my
understanding of the problem, and new ideas. For part_2, we go for the final boss
directly.
 */
static void part_2_strided_reverse_collapse(char *input_str, char output[MAX_OUTPUT])
{
  StrView input = sv_trim(sv_from_str(input_str));
  memset(output, 0, MAX_OUTPUT);
  uint32_t write = 0;
  uint32_t digit = 4;  // 5 - but we use 0 indexing.
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    // Initially assume the button can be anywhere.
    char    *c            = line.end - 1;
    uint64_t folded       = PART_2_LOOKUP[hash_dir(*(c--))];
    char    *start_plus_3 = line.start + 3;
    // This is the same as the previous method, except we use our 4 move precomputed
    // lookup table first to stride over the input 4 at a time in reverse, and do 1 move
    // at a time for the tail end.
    while (c > start_plus_3) {
      uint32_t mask = hash_dir(*(c--));
      mask |= hash_dir(*(c--)) << 2;
      mask |= hash_dir(*(c--)) << 4;
      mask |= hash_dir(*(c--)) << 6;
      folded = fold_lookups_part_2(PART_2_4_MOVE_LOOKUP[mask], folded);
      if (folded == (folded & 0xf) * 0x1111111111111) {
        digit = folded & 0xf;
        goto collapse;
      }
    }
    while (c >= line.start) {
      folded = fold_lookups_part_2(PART_2_LOOKUP[hash_dir(*(c--))], folded);
      if (folded == (folded & 0xf) * 0x1111111111111) {
        digit = folded & 0xf;
        goto collapse;
      }
    }
    // The lookup table didn't collapse, so we lookup with the initial position.
    digit = (folded >> (digit << 2)) & 0xf;
  collapse:
    output[write++] = PART_2_KEYPAD[digit];
  }
}

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2016/day_2.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_2.txt");
  // We build our look up tables for the reverse strided collapse thingy... I don't have a
  // good name for this idea.
  {
    // Part 1 tables: First we compute 2 move table (size 16), then use that to compute a
    // 4 move table. It is cheaper this way.
    uint64_t TWO_MOVE_LOOKUP[16] = {0};
    for (uint32_t i = 0; i < 16; ++i) {
      TWO_MOVE_LOOKUP[i] =
        fold_lookups_part_1(PART_1_LOOKUP[(i >> 2) & 3], PART_1_LOOKUP[i & 3]);
    }
    for (uint32_t i = 0; i < 256; ++i) {
      PART_1_4_MOVE_LOOKUP[i] =
        fold_lookups_part_1(TWO_MOVE_LOOKUP[(i >> 4) & 0xf], TWO_MOVE_LOOKUP[i & 0xf]);
    }
  }
  {
    // Part 2 tables. Same logic as part 1, just more buttons, i.e. bigger tables.
    uint64_t TWO_MOVE_LOOKUP[16] = {0};
    for (uint32_t i = 0; i < 16; ++i) {
      TWO_MOVE_LOOKUP[i] =
        fold_lookups_part_2(PART_2_LOOKUP[(i >> 2) & 3], PART_2_LOOKUP[i & 3]);
    }
    for (uint32_t i = 0; i < 256; ++i) {
      PART_2_4_MOVE_LOOKUP[i] =
        fold_lookups_part_2(TWO_MOVE_LOOKUP[(i >> 4) & 0xf], TWO_MOVE_LOOKUP[i & 0xf]);
    }
  }
}

static void teardown(void)
{
  str_free(INPUT);
}

static void t_check_hash()
{
  REQUIRE(hash_dir('L') == 0);
  REQUIRE(hash_dir('D') == 1);
  REQUIRE(hash_dir('R') == 2);
  REQUIRE(hash_dir('U') == 3);
}

static char EXAMPLE[] =
  "ULL\n"
  "RRDDD\n"
  "LURDL\n"
  "UUUUD\n";

static void t_part_1(void)
{
  REQUIRE(part_1_with_grid(EXAMPLE) == 1985);
  REQUIRE(part_1_with_grid(EXAMPLE) == 1985);
  REQUIRE(part_1_forward_lookup(INPUT) == 35749);
  REQUIRE(part_1_forward_lookup(INPUT) == 35749);
  REQUIRE(part_1_reverse_collapse(INPUT) == 35749);
  REQUIRE(part_1_reverse_collapse(INPUT) == 35749);
  REQUIRE(part_1_strided_reverse_collapse(INPUT) == 35749);
  REQUIRE(part_1_strided_reverse_collapse(INPUT) == 35749);
}

static void t_part_2(void)
{
  char output[8] = {0};
  part_2_with_grid(EXAMPLE, output);
  REQUIRE(strcmp(output, "5DB3") == 0);
  part_2_with_grid(INPUT, output);
  REQUIRE(strcmp(output, "9365C") == 0);
  part_2_strided_reverse_collapse(EXAMPLE, output);
  REQUIRE(strcmp(output, "5DB3") == 0);
  part_2_strided_reverse_collapse(INPUT, output);
  REQUIRE(strcmp(output, "9365C") == 0);
}

static void b_part_1(void)
{
  uint32_t const answer = part_1_strided_reverse_collapse(INPUT);
  black_box(&answer);
}

static void b_part_2(void)
{
  char output[8] = {0};
  part_2_strided_reverse_collapse(INPUT, output);
  black_box(output);
}

static Case const TESTS[] = {
  {"check_hash_function", t_check_hash},
  {"part_1", t_part_1},
  {"part_2", t_part_2},
};

static Case const BENCHES[] = {
  {"part_1", b_part_1},
  {"part_2", b_part_2},

};

Day const DAY_2016_2 = {
  .name      = "2016_day_2",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
