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

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2016/day_2.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_2.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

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

static uint32_t part_1_forward_lookup(char *input)
{
  /*
    After staring at the ASCII representations of the characters U, D, L, and R for a
    while, and with a bit of trial and error, I found this hash function maps them to 0,
    1, 2, and 3 perfectly, and cheaply. This allows me to build a dense lookup table.

    hash(x) -> (x ^ x >> 2) & 3;

    |char| binary | hash |
    |----|--------|------|
    |   U| 1010101|     0|
    |   D| 1000100|     1|
    |   R| 1010010|     2|
    |   L| 1001100|     3|

    We will use this for below lookup table, to map the direction directly to the an index
    out of 4.

    Assuming the hash_dir function above as the second index, we create the lookup table
    for the neighbor in that direction.

    1 2 3
    4 5 6
    7 8 9
 */
  static const uint64_t LOOKUP[4] = {
    1ull << 4 | 2ull << 8 | 3ull << 12 | 1ull << 16 | 2ull << 20 | 3ull << 24 |
      4ull << 28 | 5ull << 32 | 6ull << 36,
    4ull << 4 | 5ull << 8 | 6ull << 12 | 7ull << 16 | 8ull << 20 | 9ull << 24 |
      7ull << 28 | 8ull << 32 | 9ull << 36,
    2ull << 4 | 3ull << 8 | 3ull << 12 | 5ull << 16 | 6ull << 20 | 6ull << 24 |
      8ull << 28 | 9ull << 32 | 9ull << 36,
    1ull << 4 | 1ull << 8 | 2ull << 12 | 4ull << 16 | 4ull << 20 | 5ull << 24 |
      7ull << 28 | 7ull << 32 | 8ull << 36,
  };
  uint32_t total = 0;
  uint64_t digit = 5;
  for (char *c = input; *c != '\0'; ++c) {
    if (*c == '\n')
      total = total * 10 + digit;
    else
      // We use our hash function for lookup.
      digit = (LOOKUP[(*c ^ (*c >> 2)) & 3] >> (digit << 2)) & 0xf;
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
}

static void t_part_2(void)
{
  char output[8] = {0};
  part_2_with_grid(EXAMPLE, output);
  REQUIRE(strcmp(output, "5DB3") == 0);
  part_2_with_grid(INPUT, output);
  REQUIRE(strcmp(output, "9365C") == 0);
}

static void b_part_1(void)
{
  uint32_t const answer = part_1_forward_lookup(INPUT);
  black_box(&answer);
}

static void b_part_2(void)
{
  char output[8] = {0};
  part_2_with_grid(INPUT, output);
  black_box(output);
}

static Case const TESTS[] = {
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
