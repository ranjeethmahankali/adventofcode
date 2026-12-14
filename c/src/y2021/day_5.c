// clang-format off
/**
--- Day 5: Hydrothermal Venture ---

You come across a field of hydrothermal vents on the ocean floor! These vents constantly produce large, opaque clouds, so it would be
best to avoid them if possible.

They tend to form in lines; the submarine helpfully produces a list of nearby lines of vents (your puzzle input) for you to review. For
example:

0,9 -> 5,9
8,0 -> 0,8
9,4 -> 3,4
2,2 -> 2,1
7,0 -> 7,4
6,4 -> 2,0
0,9 -> 2,9
3,4 -> 1,4
0,0 -> 8,8
5,5 -> 8,2

Each line of vents is given as a line segment in the format x1,y1 -> x2,y2 where x1,y1 are the coordinates of one end the line segment
and x2,y2 are the coordinates of the other end. These line segments include the points at both ends. In other words:

* An entry like 1,1 -> 1,3 covers points 1,1, 1,2, and 1,3.
* An entry like 9,7 -> 7,7 covers points 9,7, 8,7, and 7,7.

For now, only consider horizontal and vertical lines: lines where either x1 = x2 or y1 = y2.

So, the horizontal and vertical lines from the above list would produce the following diagram:

.......1..
..1....1..
..1....1..
.......1..
.112111211
..........
..........
..........
..........
222111....

In this diagram, the top left corner is 0,0 and the bottom right corner is 9,9. Each position is shown as the number of lines which cover that
point or . if no line covers that point. The top-left pair of 1s, for example, comes from 2,2 -> 2,1; the very bottom row is formed by the
overlapping lines 0,9 -> 5,9 and 0,9 -> 2,9.

To avoid the most dangerous areas, you need to determine the number of points where at least two lines overlap. In the above example, this
is anywhere in the diagram with a 2 or larger - a total of 5 points.

Consider only horizontal and vertical lines. At how many points do at least two lines overlap?

--- Part Two ---

Unfortunately, considering only horizontal and vertical lines doesn't give you the full picture; you need to also consider diagonal lines.

Because of the limits of the hydrothermal vent mapping system, the lines in your list will only ever be horizontal, vertical, or a diagonal line
at exactly 45 degrees. In other words:

* An entry like 1,1 -> 3,3 covers points 1,1, 2,2, and 3,3.
* An entry like 9,7 -> 7,9 covers points 9,7, 8,8, and 7,9.

Considering all lines from the above example would now produce the following diagram:

1.1....11.
.111...2..
..2.1.111.
...1.2.2..
.112313211
...1.2....
..1...1...
.1.....1..
1.......1.
222111....

You still need to determine the number of points where at least two lines overlap. In the above example, this is still anywhere in the diagram
with a 2 or larger - now a total of 12 points.

Consider all of the lines. At how many points do at least two lines overlap?
*/
// clang-format on

#include <harness.h>
#include <limits.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <util.h>

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  INPUT = read_file_as_string("inputs/2021/day_5.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2021/day_5.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static inline uint16_t parse_coord(StrView s)
{
  uint16_t out = 0;
  for (char *c = s.start; c < s.end; ++c) { out = 10 * out + (uint16_t)(*c - '0'); }
  return out;
}

static inline void swap_u16(uint16_t *a, uint16_t *b)
{
  uint16_t temp = *a;
  *a            = *b;
  *b            = temp;
}

#define MAX_COLS 1024
#define MAX_ROWS 1024
#define N_ROW_OCCUPANCY_BLOCKS (MAX_COLS / (CHAR_BIT * sizeof(uint64_t)))

static inline void draw_line(uint16_t x0,
                             uint16_t y0,
                             uint16_t x1,
                             uint16_t y1,
                             uint64_t occupancy_table[][N_ROW_OCCUPANCY_BLOCKS][2])
{
  if (y0 == y1) {
    uint64_t(*occupancy_row)[2] = occupancy_table[y0];
    uint64_t ibit               = (uint64_t)x0 % (CHAR_BIT * sizeof((*occupancy_row)[0]));
    size_t   imask              = x0 / (CHAR_BIT * sizeof((*occupancy_row)[0]));
    uint64_t ibit_last          = (uint64_t)x1 % (CHAR_BIT * sizeof((*occupancy_row)[0]));
    size_t   imask_last         = x1 / (CHAR_BIT * sizeof((*occupancy_row)[0]));
    if (imask_last > imask) {
      uint64_t mask = UINT64_MAX << ibit;  // Mask on the first block.
      occupancy_row[imask][1] |= occupancy_row[imask][0] & mask;
      occupancy_row[imask][0] |= mask;
      mask = UINT64_MAX;
      while (++imask < imask_last) {
        occupancy_row[imask][1] |= occupancy_row[imask][0] & mask;
        occupancy_row[imask][0] |= mask;
      }
      mask = ibit_last < 63 ? (((uint64_t)1 << (1 + ibit_last)) - 1) : UINT64_MAX;
      occupancy_row[imask_last][1] |= occupancy_row[imask_last][0] & mask;
      occupancy_row[imask_last][0] |= mask;
    }
    else {
      uint64_t n_bits = 1 + ibit_last - ibit;
      uint64_t mask = ((n_bits < 64 ? ((uint64_t)1 << n_bits) : UINT64_MAX) - 1) << ibit;
      occupancy_row[imask][1] |= occupancy_row[imask][0] & mask;
      occupancy_row[imask][0] |= mask;
    }
  }
  else if (x0 == x1) {
    uint64_t ibit  = (uint64_t)x0 % (CHAR_BIT * sizeof(occupancy_table[0][0][0]));
    size_t   imask = x0 / (CHAR_BIT * sizeof(occupancy_table[0][0][0]));
    uint64_t mask  = (uint64_t)1 << ibit;
    for (uint16_t y = y0; y <= y1; ++y) {
      uint64_t(*occupancy_row)[2] = occupancy_table[y];
      occupancy_row[imask][1] |= occupancy_row[imask][0] & mask;
      occupancy_row[imask][0] |= mask;
    }
  }
  else if (x0 < x1) {
    uint64_t ibit  = (uint64_t)x0 % (CHAR_BIT * sizeof(occupancy_table[0][0][0]));
    size_t   imask = x0 / (CHAR_BIT * sizeof(occupancy_table[0][0][0]));
    uint64_t mask  = (uint64_t)1 << ibit;
    for (uint16_t y = y0; y <= y1; ++y) {
      uint64_t(*occupancy_row)[2] = occupancy_table[y];
      occupancy_row[imask][1] |= occupancy_row[imask][0] & mask;
      occupancy_row[imask][0] |= mask;
      mask <<= 1;
      if (!mask) {
        mask = 1;
        ++imask;
      }
    }
  }
  else {
    uint64_t ibit  = (uint64_t)x0 % (CHAR_BIT * sizeof(occupancy_table[0][0][0]));
    size_t   imask = x0 / (CHAR_BIT * sizeof(occupancy_table[0][0][0]));
    uint64_t mask  = (uint64_t)1 << ibit;
    for (uint16_t y = y0; y <= y1; ++y) {
      uint64_t(*occupancy_row)[2] = occupancy_table[y];
      occupancy_row[imask][1] |= occupancy_row[imask][0] & mask;
      occupancy_row[imask][0] |= mask;
      mask >>= 1;
      if (!mask) {
        mask = (uint64_t)1 << 63;
        --imask;
      }
    }
  }
}

static inline uint32_t count_occupancy_bits(
  uint64_t occupied[][N_ROW_OCCUPANCY_BLOCKS][2])
{
  uint32_t total = 0;
  for (size_t j = 0; j < MAX_ROWS; ++j) {
    for (size_t i = 0; i < N_ROW_OCCUPANCY_BLOCKS; ++i) {
      if (occupied[j][i][1]) total += popcount64(occupied[j][i][1]);
    }
  }
  return total;
}

static uint32_t solve(char *input_str, bool const skip_diag_lines)
{
  StrView  input = sv_trim(sv_from_str(input_str));
  uint64_t occupied[MAX_ROWS][N_ROW_OCCUPANCY_BLOCKS][2] = {0};
  while (!sv_is_empty(input)) {
    StrView    line    = sv_split_line(&input);
    uint16_t   x0      = parse_coord(sv_split_at_delim(&line, ','));
    uint16_t   y0      = parse_coord(sv_split_at_delim(&line, ' '));
    bool const trimmed = sv_strip_prefix(&line, "-> ");
    REQUIRE_WITH_MSG(trimmed, "Parsing is broken");
    uint16_t x1 = parse_coord(sv_split_at_delim(&line, ','));
    uint16_t y1 = parse_coord(line);  // Only last coord remains.
    if (skip_diag_lines && x0 != x1 && y0 != y1) continue;
    if (y1 < y0) {
      swap_u16(&y0, &y1);
      swap_u16(&x0, &x1);
    }
    else if (y1 == y0 && x1 < x0) {
      swap_u16(&x0, &x1);
    }
    REQUIRE_WITH_MSG(x0 < MAX_COLS && x1 < MAX_COLS && y0 < MAX_ROWS && y1 < MAX_ROWS,
                     "Algo not written for input of this size");
    draw_line(x0, y0, x1, y1, occupied);
  }
  return count_occupancy_bits(occupied);
}

static void t_part_1(void)
{
  REQUIRE(5 == solve("0,9 -> 5,9\n"
                     "8,0 -> 0,8\n"
                     "9,4 -> 3,4\n"
                     "2,2 -> 2,1\n"
                     "7,0 -> 7,4\n"
                     "6,4 -> 2,0\n"
                     "0,9 -> 2,9\n"
                     "3,4 -> 1,4\n"
                     "0,0 -> 8,8\n"
                     "5,5 -> 8,2\n",
                     true));
  REQUIRE(5774 == solve(INPUT, true));
}

static void t_part_2(void)
{
  REQUIRE(12 == solve("0,9 -> 5,9\n"
                      "8,0 -> 0,8\n"
                      "9,4 -> 3,4\n"
                      "2,2 -> 2,1\n"
                      "7,0 -> 7,4\n"
                      "6,4 -> 2,0\n"
                      "0,9 -> 2,9\n"
                      "3,4 -> 1,4\n"
                      "0,0 -> 8,8\n"
                      "5,5 -> 8,2\n",
                      false));
  REQUIRE(18423 == solve(INPUT, false));
}

static void b_part_1(void)
{
  uint32_t answer = solve(INPUT, true);
  black_box(&answer);
}

static void b_part_2(void)
{
  uint32_t answer = solve(INPUT, false);
  black_box(&answer);
}

static Case const TESTS[] = {
  {"part_1", t_part_1},
  {"part_2", t_part_2},
};

static Case const BENCHES[] = {
  {"part_1", b_part_1},
  {"part_2", b_part_2},
};

Day const DAY_2021_5 = {
  .name      = "2021_day_5",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
