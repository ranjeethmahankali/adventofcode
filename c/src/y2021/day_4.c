// clang-format off
/**
--- Day 4: Giant Squid ---

You're already almost 1.5km (almost a mile) below the surface of the ocean, already so deep that you can't see any sunlight. What you can
see, however, is a giant squid that has attached itself to the outside of your submarine.

Maybe it wants to play bingo?

Bingo is played on a set of boards each consisting of a 5x5 grid of numbers. Numbers are chosen at random, and the chosen number is
marked on all boards on which it appears. (Numbers may not appear on all boards.) If all numbers in any row or any column of a board are
marked, that board wins. (Diagonals don't count.)

The submarine has a bingo subsystem to help passengers (currently, you and the giant squid) pass the time. It automatically generates a
random order in which to draw numbers and a random set of boards (your puzzle input). For example:

7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1

22 13 17 11  0
 8  2 23  4 24
21  9 14 16  7
 6 10  3 18  5
 1 12 20 15 19

 3 15  0  2 22
 9 18 13 17  5
19  8  7 25 23
20 11 10 24  4
14 21 16 12  6

14 21 17 24  4
10 16 15  9 19
18  8 23 26 20
22 11 13  6  5
 2  0 12  3  7

After the first five numbers are drawn (7, 4, 9, 5, and 11), there are no winners, but the boards are marked as follows (shown here adjacent
to each other to save space):

22 13 17 11  0         3 15  0  2 22        14 21 17 24  4
 8  2 23  4 24         9 18 13 17  5        10 16 15  9 19
21  9 14 16  7        19  8  7 25 23        18  8 23 26 20
 6 10  3 18  5        20 11 10 24  4        22 11 13  6  5
 1 12 20 15 19        14 21 16 12  6         2  0 12  3  7

After the next six numbers are drawn (17, 23, 2, 0, 14, and 21), there are still no winners:

22 13 17 11  0         3 15  0  2 22        14 21 17 24  4
 8  2 23  4 24         9 18 13 17  5        10 16 15  9 19
21  9 14 16  7        19  8  7 25 23        18  8 23 26 20
 6 10  3 18  5        20 11 10 24  4        22 11 13  6  5
 1 12 20 15 19        14 21 16 12  6         2  0 12  3  7

Finally, 24 is drawn:

22 13 17 11  0         3 15  0  2 22        14 21 17 24  4
 8  2 23  4 24         9 18 13 17  5        10 16 15  9 19
21  9 14 16  7        19  8  7 25 23        18  8 23 26 20
 6 10  3 18  5        20 11 10 24  4        22 11 13  6  5
 1 12 20 15 19        14 21 16 12  6         2  0 12  3  7

At this point, the third board wins because it has at least one complete row or column of marked numbers (in this case, the entire top row
is marked: 14 21 17 24 4).

The score of the winning board can now be calculated. Start by finding the sum of all unmarked numbers on that board; in this case, the sum
is 188. Then, multiply that sum by the number that was just called when the board won, 24, to get the final score, 188 * 24 = 4512.

To guarantee victory against the giant squid, figure out which board will win first. What will your final score be if you choose that board?

--- Part Two ---

On the other hand, it might be wise to try a different strategy: let the giant squid win.

You aren't sure how many bingo boards a giant squid could play at once, so rather than waste time counting its arms, the safe thing to do
is to figure out which board will win last and choose that one. That way, no matter which boards it picks, it will win for sure.

In the above example, the second board is the last to win, which happens after 13 is eventually called and its middle column is completely
marked. If you were to keep playing until this point, the second board would have a sum of unmarked numbers equal to 148 for a final
score of 148 * 13 = 1924.

Figure out which board will win last. Once it wins, what would its final score be?
*/
// clang-format on

#include <assert.h>
#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2021/day_4.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2021/day_4.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static inline uint8_t parse_two_digits(char *ptr)
{
  char a = *(ptr++);
  char b = *ptr;
  return (a == ' ' ? 0 : (a - '0')) * 10 + (b - '0');
}

static inline uint32_t calc_result(uint8_t all_turns[],
                                   uint8_t drawn_numbers[],
                                   uint8_t winning_turn)
{
  uint32_t total = 0;
  for (size_t i = 0; i < 25; ++i) {
    uint8_t const turn = all_turns[i];
    if (turn != 255 && turn > winning_turn) {
      total += drawn_numbers[turn];
    }
  }
  return total * drawn_numbers[winning_turn];
}

static void solve(char *input_str, uint32_t *result_1, uint32_t *result_2)
{
  StrView input             = sv_trim(sv_from_str(input_str));
  StrView drawn_numbers_str = sv_split_line(&input);
  uint8_t draw_order[100], drawn_numbers[100];
  {  // Record the draw order of the numbers.
    memset(draw_order, UINT8_MAX, sizeof(draw_order));
    uint8_t drawn   = 0;
    uint8_t counter = 0;
    for (char *c = drawn_numbers_str.start; c < drawn_numbers_str.end; ++c) {
      if (*c == ',') {
        drawn_numbers[counter] = drawn;
        draw_order[drawn]      = counter++;
        drawn                  = 0;
      }
      else {
        drawn = drawn * 10 + (*c - '0');
      }
    }
    drawn_numbers[counter] = drawn;
    draw_order[drawn]      = counter++;
  }
  *result_1 = 0;
  *result_2 = 0;
  // Now parse the boards, and determine when each will win. We can decide that
  // immediately based on the draw order.
  sv_split_line(&input);  // Split the extra line.
  char   *src                = input.start;
  uint8_t first_winning_turn = UINT8_MAX, last_winning_turn = 0;
  while (src < input.end) {
    uint8_t winning_turn  = UINT8_MAX;
    uint8_t col_max[5]    = {0};
    uint8_t all_turns[25] = {0};
    for (size_t row = 0; row < 5; ++row) {
      uint8_t row_max = 0;
      for (size_t col = 0, i = row * 5; col < 5; ++col, ++i) {
        uint8_t const turn = draw_order[parse_two_digits(src)];
        all_turns[i]       = turn;
        if (turn > row_max) {
          row_max = turn;
        }
        if (turn > col_max[col]) {
          col_max[col] = turn;
        }
        src += 3;
      }
      if (row_max < winning_turn) {
        winning_turn = row_max;
      }
    }
    for (uint8_t i = 0; i < 5; ++i) {
      if (col_max[i] < winning_turn) {
        winning_turn = col_max[i];
      }
    }
    REQUIRE(*src == '\n' || src >= input.end);
    ++src;
    // Record the results.
    if (winning_turn < first_winning_turn) {
      first_winning_turn = winning_turn;
      *result_1          = calc_result(all_turns, drawn_numbers, winning_turn);
    }
    if (winning_turn > last_winning_turn) {
      last_winning_turn = winning_turn;  // TODO.
      *result_2         = calc_result(all_turns, drawn_numbers, winning_turn);
    }
  }
}

static void t_solve(void)
{
  uint32_t result_1 = 0, result_2 = 0;
  solve(
    "7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1\n"
    "\n"
    "22 13 17 11  0\n"
    " 8  2 23  4 24\n"
    "21  9 14 16  7\n"
    " 6 10  3 18  5\n"
    " 1 12 20 15 19\n"
    "\n"
    " 3 15  0  2 22\n"
    " 9 18 13 17  5\n"
    "19  8  7 25 23\n"
    "20 11 10 24  4\n"
    "14 21 16 12  6\n"
    "\n"
    "14 21 17 24  4\n"
    "10 16 15  9 19\n"
    "18  8 23 26 20\n"
    "22 11 13  6  5\n"
    " 2  0 12  3  7\n",
    &result_1,
    &result_2);
  REQUIRE(4512 == result_1);
  REQUIRE(1924 == result_2);
  solve(INPUT, &result_1, &result_2);
  REQUIRE(46920 == result_1);
  REQUIRE(12635 == result_2);
}

static void b_solve(void)
{
  uint32_t result_1 = 0, result_2 = 0;
  solve(INPUT, &result_1, &result_2);
  black_box(&result_1);
  black_box(&result_2);
}

static Case const TESTS[] = {
  {"solution", t_solve},
};

static Case const BENCHES[] = {
  {"solution", b_solve},
};

Day const DAY_2021_4 = {
  .name      = "2021_day_4",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
