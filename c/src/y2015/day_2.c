// clang-format off
/**
The elves are running low on wrapping paper, and so they need to submit an order for more. They have a list of the dimensions (length l,
width w, and height h) of each present, and only want to order exactly as much as they need.

Fortunately, every present is a box (a perfect right rectangular prism), which makes calculating the required wrapping paper for each gift a
little easier: find the surface area of the box, which is 2*l*w + 2*w*h + 2*h*l. The elves also need a little extra paper for each present: the
area of the smallest side.

For example:

* A present with dimensions 2x3x4 requires 2*6 + 2*12 + 2*8 = 52 square feet of wrapping paper plus 6 square feet of slack, for a total
 of 58 square feet.
* A present with dimensions 1x1x10 requires 2*1 + 2*10 + 2*10 = 42 square feet of wrapping paper plus 1 square foot of slack, for a
 total of 43 square feet.

All numbers in the elves' list are in feet. How many total square feet of wrapping paper should they order?

--- Part Two ---

The elves are also running low on ribbon. Ribbon is all the same width, so they only have to worry about the length they need to order,
which they would again like to be exact.

The ribbon required to wrap a present is the shortest distance around its sides, or the smallest perimeter of any one face. Each present also
requires a bow made out of ribbon as well; the feet of ribbon required for the perfect bow is equal to the cubic feet of volume of the
present. Don't ask how they tie the bow, though; they'll never tell.

For example:

* A present with dimensions 2x3x4 requires 2+2+3+3 = 10 feet of ribbon to wrap the present plus 2*3*4 = 24 feet of ribbon for the bow,
 for a total of 34 feet.
* A present with dimensions 1x1x10 requires 1+1+1+1 = 4 feet of ribbon to wrap the present plus 1*1*10 = 10 feet of ribbon for the bow,
 for a total of 14 feet.

How many total feet of ribbon should they order?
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
  INPUT = read_file_as_string("inputs/2015/day_2.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2015/day_2.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static void solve(char *input, uint32_t solution[2])
{
  solution[0]      = 0;
  solution[1]      = 0;
  uint32_t dims[3] = {0};
  uint8_t  idim    = 0;
  uint32_t current = 0;
  while (*input != '\0') {
    switch (*input) {
    case 'x':
      dims[idim++] = current;
      current      = 0;
      break;
    case '\n': {
      dims[idim++] = current;
      current      = 0;
      for (uint8_t i = 1; i < 3; ++i) {
        if (dims[i] < dims[i - 1]) {  // Bubble up the largest dimension to the end.
          uint32_t temp = dims[i];
          dims[i]       = dims[i - 1];
          dims[i - 1]   = temp;
        }
      }
      solution[0] += 2 * (dims[0] * dims[1] + dims[1] * dims[2] + dims[2] * dims[0]) +
                     dims[0] * dims[1];
      solution[1] += 2 * (dims[0] + dims[1]) + dims[0] * dims[1] * dims[2];
      idim = 0;
      memset(dims, 0, sizeof(dims));
      current = 0;
      break;
    }
    default:
      current = current * 10 + (*input - '0');
      break;
    }
    ++input;
  }
  if (idim == 2 && current != 0) {
    dims[idim++] = current;
    current      = 0;
    for (uint8_t i = 1; i < 3; ++i) {
      if (dims[i] < dims[i - 1]) {  // Bubble up the largest dimension to the end.
        uint32_t temp = dims[i];
        dims[i]       = dims[i - 1];
        dims[i - 1]   = temp;
      }
    }
    solution[0] +=
      2 * (dims[0] * dims[1] + dims[1] * dims[2] + dims[2] * dims[0]) + dims[0] * dims[1];
    solution[1] += 2 * (dims[0] + dims[1]) + dims[0] * dims[1] * dims[2];
    idim = 0;
    memset(dims, 0, sizeof(dims));
    current = 0;
  }
}

static void t_solve(void)
{
  uint32_t solution[2] = {UINT32_MAX, UINT32_MAX};
  solve("2x3x4", solution);  // Example 1
  REQUIRE(solution[0] == 58);
  solution[0] = UINT32_MAX;  // Example 2
  solve("1x1x10", solution);
  REQUIRE(solution[0] == 43);
  solution[1] = UINT32_MAX;  // Example 3
  solve("2x3x4", solution);
  REQUIRE(solution[1] == 34);
  solution[1] = UINT32_MAX;  // Example 4
  solve("1x1x10", solution);
  REQUIRE(solution[1] == 14);
  solution[0] = UINT32_MAX;
  solution[1] = UINT32_MAX;
  solve(INPUT, solution);  // Puzzle input
  REQUIRE(solution[0] == 1598415);
  REQUIRE(solution[1] == 3812909);
}

static void b_solve(void)
{
  uint32_t solutions[2] = {UINT32_MAX, UINT32_MAX};
  solve(INPUT, solutions);
  black_box(solutions);
}

static Case const TESTS[] = {
  {"solve", t_solve},
};

static Case const BENCHES[] = {
  {"solve", b_solve},

};

Day const DAY_2015_2 = {
  .name      = "2015_day_2",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
