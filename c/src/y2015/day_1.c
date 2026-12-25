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

static void solve(char *input, int32_t solutions[2])
{
  solutions[1] = INT32_MAX;
  solutions[0] = 0;
  for (int32_t i = 0; *input != '\0'; ++i, ++input) {
    switch (*input) {
    case '(':
      ++solutions[0];
      if (solutions[0] == -1 && solutions[1] == INT32_MAX) solutions[1] = i + 1;
      break;
    case ')':
      --solutions[0];
      if (solutions[0] == -1 && solutions[1] == INT32_MAX) solutions[1] = i + 1;
      break;
    default:
      break;
    }
  }
}

static void t_solution(void)
{
  //  also results in floor 3.
  //  both result in floor -1 (the first basement level).
  //  and  both result in floor -3.
  int32_t solutions[2] = {INT32_MAX, INT32_MAX};
  // Example 1
  solve("(())", solutions);
  REQUIRE(solutions[0] == 0);
  // Example 2
  solutions[0] = INT32_MAX;
  solve("()()", solutions);
  REQUIRE(solutions[0] == 0);
  // Example 3
  solutions[0] = INT32_MAX;
  solve("(((", solutions);
  REQUIRE(solutions[0] == 3);
  // Example 4
  solutions[0] = INT32_MAX;
  solve("(()(()(", solutions);
  REQUIRE(solutions[0] == 3);
  // Example 5
  solutions[0] = INT32_MAX;
  solve("))(((((", solutions);
  REQUIRE(solutions[0] == 3);
  // Example 6
  solutions[0] = INT32_MAX;
  solve("())", solutions);
  REQUIRE(solutions[0] == -1);
  // Example 7
  solutions[0] = INT32_MAX;
  solve("))(", solutions);
  REQUIRE(solutions[0] == -1);
  // Example 8
  solutions[0] = INT32_MAX;
  solve("))(", solutions);
  REQUIRE(solutions[0] == -1);
  // Example 9
  solutions[0] = INT32_MAX;
  solve(")))", solutions);
  REQUIRE(solutions[0] == -3);
  // Example 10
  solutions[0] = INT32_MAX;
  solve(")())())", solutions);
  REQUIRE(solutions[0] == -3);
  // Example 11
  solutions[0] = INT32_MAX;
  solve(")", solutions);
  REQUIRE(solutions[1] == 1);
  // Example 12
  solutions[0] = INT32_MAX;
  solve("()())", solutions);
  REQUIRE(solutions[1] == 5);
  // Puzzle input.
  solutions[0] = INT32_MAX;
  solutions[1] = INT32_MAX;
  solve(INPUT, solutions);
  REQUIRE(solutions[0] == 74);
  REQUIRE(solutions[1] == 1795);
}

static void b_solution(void)
{
  int32_t solutions[2] = {INT32_MAX, INT32_MAX};
  solve(INPUT, solutions);
  black_box(solutions);
}

static Case const TESTS[] = {
  {"solution", t_solution},
};

static Case const BENCHES[] = {
  {"solution", b_solution},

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
