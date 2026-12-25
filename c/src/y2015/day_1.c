// clang-format off
/**
--- Day 1: Not Quite Lisp ---

Santa was hoping for a white Christmas, but his weather machine's "snow" function is powered by stars, and he's fresh out! To save
Christmas, he needs you to collect fifty stars by December 25th.

Collect stars by helping Santa solve puzzles. Two puzzles will be made available on each day in the Advent calendar; the second puzzle is
unlocked when you complete the first. Each puzzle grants one star. Good luck!

Here's an easy puzzle to warm you up.

Santa is trying to deliver presents in a large apartment building, but he can't find the right floor - the directions he got are a little
confusing. He starts on the ground floor (floor 0) and then follows the instructions one character at a time.

An opening parenthesis, (, means he should go up one floor, and a closing parenthesis, ), means he should go down one floor.

The apartment building is very tall, and the basement is very deep; he will never find the top or bottom floors.

For example:

* (()) and ()() both result in floor 0.
* ((( and (()(()( both result in floor 3.
* ))((((( also results in floor 3.
* ()) and ))( both result in floor -1 (the first basement level).
* ))) and )())()) both result in floor -3.

To what floor do the instructions take Santa?

--- Part Two ---

Now, given the same instructions, find the position of the first character that causes him to enter the basement (floor -1). The first
character in the instructions has position 1, the second character has position 2, and so on.

For example:

* ) causes him to enter the basement at character position 1.
* ()()) causes him to enter the basement at character position 5.

What is the position of the character that causes Santa to first enter the basement?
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
  INPUT = read_file_as_string("inputs/2015/day_1.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2015/day_1.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static void solve(char *input_str, int32_t solution[2])
{
  /*The chars '(' and ')' are 0x28 and 0x29. Which means, if we assume the input only has
   * these characters, counting the lowest bit of each byte gives us teh count of closing
   * parens. The rest are opening parens. We do this in increasing strides, to cover many
   * bytes at a time. We use the bit pattern of the length of the input, to decide our
   * strides. The idea is a bit similar to exponentiation by squaring.
   */
  StrView      input = sv_trim(sv_from_str(input_str));
  size_t const len   = sv_len(input);

  {  // Part 1.
    solution[0]            = INT32_MAX;
    char    *c             = input.start;
    size_t   n             = len;
    uint32_t low_bit_count = 0;
    if (n & 1) low_bit_count += (*(c++)) & 1;
    n >>= 1;
    if (n & 1) {
      uint16_t i;
      memcpy(&i, c, 2);
      c += 2;
      low_bit_count += popcount32(i & 0x0101);
    }
    n >>= 1;
    if (n & 1) {
      uint32_t i;
      memcpy(&i, c, 4);
      c += 4;
      low_bit_count += popcount32(i & 0x01010101);
    }
    n >>= 1;
    for (size_t i = 0; i < n; ++i, c += 8) {
      uint64_t stride = 0;
      memcpy(&stride, c, 8);
      low_bit_count += popcount64(stride & 0x0101010101010101);
    }
    solution[0] = (int32_t)len - (int32_t)(2 * low_bit_count);
  }
  {  // Part 2
    solution[1]            = INT32_MAX;
    int32_t      floor     = 0;
    size_t const n_strides = len / 8;
    char        *c         = input.start;
    for (size_t stride = 0; stride < n_strides; ++stride) {
      if (floor < 8) {  // It is possible to reach -1 in this stride.
        for (uint8_t i = 0; i < 8 && c < input.end; ++i, ++c) {
          // This trick avoids branching in the generated code.
          floor += (*c == '(') - (*c == ')');
          if (floor == -1) {
            solution[1] = (uint32_t)(c - input.start) + 1;
            return;
          }
        }
      }
      else {  // We cannot reach -1 in this stride, so we just get the total.
        uint64_t w;
        memcpy(&w, c, 8);
        floor += (int32_t)8 - (int32_t)(2 * popcount64(w & 0x0101010101010101));
        c += 8;
      }
    }
    // Process the tail.
    for (; c < input.end; ++c) {
      // This trick avoids branching in the generated code.
      floor += (*c == '(') - (*c == ')');
      if (floor == -1) {
        solution[1] = (uint32_t)(c - input.start) + 1;
        return;
      }
    }
  }
}

static void t_solve(void)
{
  //  also results in floor 3.
  //  both result in floor -1 (the first basement level).
  //  and  both result in floor -3.
  int32_t solution[2] = {INT32_MAX, INT32_MAX};
  solve("(())", solution);  // Example 1
  REQUIRE(solution[0] == 0);
  solve("()()", solution);  // Example 2
  REQUIRE(solution[0] == 0);
  solve("(((", solution);  // Example 3
  REQUIRE(solution[0] == 3);
  solve("(()(()(", solution);  // Example 4;
  REQUIRE(solution[0] == 3);
  solve("))(((((", solution);  // Example 5;
  REQUIRE(solution[0] == 3);
  solve("())", solution);  // Example 6
  REQUIRE(solution[0] == -1);
  solve("))(", solution);  // Example 7
  REQUIRE(solution[0] == -1);
  solve("))(", solution);  // Example 8
  REQUIRE(solution[0] == -1);
  solve(")))", solution);  // Example 9
  REQUIRE(solution[0] == -3);
  solve(")())())", solution);  // Example 10
  REQUIRE(solution[0] == -3);
  solve(")", solution);  // Example 11
  REQUIRE(solution[1] == 1);
  solve("()())", solution);  // Example 12
  REQUIRE(solution[1] == 5);
  solve(INPUT, solution);  // Puzzle input.
  REQUIRE(solution[0] == 74);
  REQUIRE(solution[1] == 1795);
}

static void b_solve(void)
{
  int32_t solutions[2] = {INT32_MAX, INT32_MAX};
  solve(INPUT, solutions);
  black_box(solutions);
}

static Case const TESTS[] = {
  {"solution", t_solve},
};

static Case const BENCHES[] = {
  {"solution", b_solve},

};

Day const DAY_2015_1 = {
  .name      = "2015_day_1",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
