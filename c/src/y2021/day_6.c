// clang-format off
/**
--- Day 6: Lanternfish ---

The sea floor is getting steeper. Maybe the sleigh keys got carried this way?

A massive school of glowing lanternfish swims past. They must spawn quickly to reach such large numbers - maybe exponentially quickly?
You should model their growth rate to be sure.

Although you know nothing about this specific species of lanternfish, you make some guesses about their attributes. Surely, each
lanternfish creates a new lanternfish once every 7 days.

However, this process isn't necessarily synchronized between every lanternfish - one lanternfish might have 2 days left until it creates
another lanternfish, while another might have 4. So, you can model each fish as a single number that represents the number of days until it
creates a new lanternfish.

Furthermore, you reason, a new lanternfish would surely need slightly longer before it's capable of producing more lanternfish: two more
days for its first cycle.

So, suppose you have a lanternfish with an internal timer value of 3:

* After one day, its internal timer would become 2.
* After another day, its internal timer would become 1.
* After another day, its internal timer would become 0.
* After another day, its internal timer would reset to 6, and it would create a new lanternfish with an internal timer of 8.
* After another day, the first lanternfish would have an internal timer of 5, and the second lanternfish would have an internal timer of 7.

A lanternfish that creates a new fish resets its timer to 6, not 7 (because 0 is included as a valid timer value). The new lanternfish starts with
an internal timer of 8 and does not start counting down until the next day.

Realizing what you're trying to do, the submarine automatically produces a list of the ages of several hundred nearby lanternfish (your
puzzle input). For example, suppose you were given the following list:

3,4,3,1,2

This list means that the first fish has an internal timer of 3, the second fish has an internal timer of 4, and so on until the fifth fish, which
has an internal timer of 2. Simulating these fish over several days would proceed as follows:

Initial state: 3,4,3,1,2
After  1 day:  2,3,2,0,1
After  2 days: 1,2,1,6,0,8
After  3 days: 0,1,0,5,6,7,8
After  4 days: 6,0,6,4,5,6,7,8,8
After  5 days: 5,6,5,3,4,5,6,7,7,8
After  6 days: 4,5,4,2,3,4,5,6,6,7
After  7 days: 3,4,3,1,2,3,4,5,5,6
After  8 days: 2,3,2,0,1,2,3,4,4,5
After  9 days: 1,2,1,6,0,1,2,3,3,4,8
After 10 days: 0,1,0,5,6,0,1,2,2,3,7,8
After 11 days: 6,0,6,4,5,6,0,1,1,2,6,7,8,8,8
After 12 days: 5,6,5,3,4,5,6,0,0,1,5,6,7,7,7,8,8
After 13 days: 4,5,4,2,3,4,5,6,6,0,4,5,6,6,6,7,7,8,8
After 14 days: 3,4,3,1,2,3,4,5,5,6,3,4,5,5,5,6,6,7,7,8
After 15 days: 2,3,2,0,1,2,3,4,4,5,2,3,4,4,4,5,5,6,6,7
After 16 days: 1,2,1,6,0,1,2,3,3,4,1,2,3,3,3,4,4,5,5,6,8
After 17 days: 0,1,0,5,6,0,1,2,2,3,0,1,2,2,2,3,3,4,4,5,7,8
After 18 days: 6,0,6,4,5,6,0,1,1,2,6,0,1,1,1,2,2,3,3,4,6,7,8,8,8,8

Each day, a 0 becomes a 6 and adds a new 8 to the end of the list, while each other number decreases by 1 if it was present at the start of
the day.

In this example, after 18 days, there are a total of 26 fish. After 80 days, there would be a total of 5934.

Find a way to simulate lanternfish. How many lanternfish would there be after 80 days?

--- Part Two ---

Suppose the lanternfish live forever and have unlimited food and space. Would they take over the entire ocean?

After 256 days in the example above, there would be a total of 26984457539 lanternfish!

How many lanternfish would there be after 256 days?
*/
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  INPUT = read_file_as_string("inputs/2021/day_6.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2021/day_6.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static inline void swap_u32(uint64_t *a, uint64_t *b)
{
  uint64_t temp = *a;
  *a            = *b;
  *b            = temp;
}

static uint64_t solve_iterative(char *input, uint32_t days)
{
  uint64_t population[9] = {0};
  {
    // Parsing turned out to be the big bottleneck, so we now parse in strides of 8 bytes,
    // reading 4 fish at a time (without commas). Accumulating the data in 4 histograms
    // then combining them later lets the compiler vectorize both loops.
    size_t   len     = strlen(input);
    size_t   n_fish  = (len + 1) / 2;  // "d,d,...,d" with or without a trailing '\n'.
    uint64_t h[4][9] = {{0}};
    size_t   i       = 0;
    for (; i + 4 <= n_fish; i += 4) {
      ++h[0][input[2 * i + 0] - '0'];
      ++h[1][input[2 * i + 2] - '0'];
      ++h[2][input[2 * i + 4] - '0'];
      ++h[3][input[2 * i + 6] - '0'];
    }
    for (; i < n_fish; ++i) ++h[0][input[2 * i] - '0'];  // Last remaining fish.
    for (size_t v = 0; v < 9; ++v) population[v] = h[0][v] + h[1][v] + h[2][v] + h[3][v];
  }
  // Advance the population for the `days`.
  for (size_t d = 0; d < days; ++d) {
    uint64_t n_new_children = population[0];
    {  // Rotate from 0 to 6.
      uint64_t temp = population[0];
      for (size_t i = 6; i > 0; --i) swap_u32(&temp, &population[i]);
      population[0] = temp;
    }
    population[6] += population[7];
    population[7] = population[8];
    population[8] = n_new_children;
  }
  // Add up and return.
  uint64_t total = 0;
  for (size_t i = 0; i < 9; ++i) total += population[i];
  return total;
}

static inline void matmul(uint64_t a[9][9], uint64_t b[9][9], uint64_t dst[9][9])
{
  for (size_t i = 0; i < 9; ++i) {
    for (size_t j = 0; j < 9; ++j) {
      uint64_t sum = 0;
      for (size_t k = 0; k < 9; ++k) sum += a[i][k] * b[k][j];
      dst[i][j] = sum;
    }
  }
}

static inline void matrix_vec_mul(uint64_t mat[9][9], uint64_t v[9], uint64_t dst[9])
{
  for (size_t i = 0; i < 9; ++i) {
    uint64_t sum = 0;
    for (size_t j = 0; j < 9; ++j) sum += mat[i][j] * v[j];
    dst[i] = sum;
  }
}

static inline void swap_matrices(uint64_t (**a)[9], uint64_t (**b)[9])
{
  uint64_t(*temp)[9] = *a;
  *a                 = *b;
  *b                 = temp;
}

/**
 * This variant is interesting, and expresses the closed form mathematical form of the
 * problem. At the scale of the puzzle, it is actually slower than the iterative method,
 * so this is not used in the benchmark. But it is still good to keep it and test it. It
 * will scale much better than the iterative method for larger problem size.
 */
static uint64_t solve_with_matrix(char *input, uint32_t days)
{
  // We initialize this matrix based on how the problem describes the fish reproduce.
  uint64_t mat_buf[9][9] = {
    //     0, 1, 2, 3, 4, 5, 6, 7, 8
    /*0*/ {0, 1, 0, 0, 0, 0, 0, 0, 0},
    /*1*/ {0, 0, 1, 0, 0, 0, 0, 0, 0},
    /*2*/ {0, 0, 0, 1, 0, 0, 0, 0, 0},
    /*3*/ {0, 0, 0, 0, 1, 0, 0, 0, 0},
    /*4*/ {0, 0, 0, 0, 0, 1, 0, 0, 0},
    /*5*/ {0, 0, 0, 0, 0, 0, 1, 0, 0},
    /*6*/ {1, 0, 0, 0, 0, 0, 0, 1, 0},
    /*7*/ {0, 0, 0, 0, 0, 0, 0, 0, 1},
    /*8*/ {1, 0, 0, 0, 0, 0, 0, 0, 0},
  };
  uint64_t growth_buf[9][9] = {
    {1, 0, 0, 0, 0, 0, 0, 0, 0},
    {0, 1, 0, 0, 0, 0, 0, 0, 0},
    {0, 0, 1, 0, 0, 0, 0, 0, 0},
    {0, 0, 0, 1, 0, 0, 0, 0, 0},
    {0, 0, 0, 0, 1, 0, 0, 0, 0},
    {0, 0, 0, 0, 0, 1, 0, 0, 0},
    {0, 0, 0, 0, 0, 0, 1, 0, 0},
    {0, 0, 0, 0, 0, 0, 0, 1, 0},
    {0, 0, 0, 0, 0, 0, 0, 0, 1},
  };
  uint64_t intermediate_buf[9][9];  // To hold intermeidate results.
  uint64_t(*mat)[9]          = mat_buf;
  uint64_t(*growth)[9]       = growth_buf;
  uint64_t(*intermediate)[9] = intermediate_buf;
  while (days) {
    if (days & 1) {
      matmul(mat, growth, intermediate);
      swap_matrices(&growth, &intermediate);
    }
    days >>= 1;
    if (days) {
      matmul(mat, mat, intermediate);
      swap_matrices(&mat, &intermediate);
    }
  }
  // Get the initial population from the data.
  uint64_t population[9] = {0};
  {
    char *end = input + strlen(input);
    for (char *c = input; c < end; c += 2) {
      uint8_t days_left = (uint8_t)(*c - '0');
      ++population[days_left];
    }
  }
  uint64_t final[9];
  matrix_vec_mul(growth, population, final);
  // Add up and return.
  uint64_t total = 0;
  for (size_t i = 0; i < 9; ++i) total += final[i];
  return total;
}

static char *EXAMPLE = "3,4,3,1,2";

static void t_part_1(void)
{
  REQUIRE(26 == solve_iterative(EXAMPLE, 18));
  REQUIRE(5934 == solve_iterative(EXAMPLE, 80));
  REQUIRE(390011 == solve_iterative(INPUT, 80));
  // Matrix method.
  REQUIRE(26 == solve_with_matrix(EXAMPLE, 18));
  REQUIRE(5934 == solve_with_matrix(EXAMPLE, 80));
  REQUIRE(390011 == solve_with_matrix(INPUT, 80));
}

static void t_part_2(void)
{
  REQUIRE(26984457539 == solve_iterative(EXAMPLE, 256));
  REQUIRE(1746710169834 == solve_iterative(INPUT, 256));
  // Matrix method.
  REQUIRE(26984457539 == solve_with_matrix(EXAMPLE, 256));
  REQUIRE(1746710169834 == solve_with_matrix(INPUT, 256));
}

static void b_part_1(void)
{
  uint64_t answer = solve_iterative(INPUT, 80);
  black_box(&answer);
}

static void b_part_2(void)
{
  uint64_t answer = solve_iterative(INPUT, 256);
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

Day const DAY_2021_6 = {
  .name      = "2021_day_6",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
