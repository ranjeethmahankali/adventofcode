// clang-format off
/**
--- Day 1: No Time for a Taxicab ---

Santa's sleigh uses a very high-precision clock to guide its movements, and the clock's oscillator is regulated by stars. Unfortunately, the
stars have been stolen... by the Easter Bunny. To save Christmas, Santa needs you to retrieve all fifty stars by December 25th.

Collect stars by solving puzzles. Two puzzles will be made available on each day in the Advent calendar; the second puzzle is unlocked when
you complete the first. Each puzzle grants one star. Good luck!

You're airdropped near Easter Bunny Headquarters in a city somewhere. "Near", unfortunately, is as close as you can get - the instructions
on the Easter Bunny Recruiting Document the Elves intercepted start here, and nobody had time to work them out further.

The Document indicates that you should start at the given coordinates (where you just landed) and face North. Then, follow the provided
sequence: either turn left (L) or right (R) 90 degrees, then walk forward the given number of blocks, ending at a new intersection.

There's no time to follow such ridiculous instructions on foot, though, so you take a moment and work out the destination. Given that you
can only walk on the street grid of the city, how far is the shortest path to the destination?

For example:

* Following R2, L3 leaves you 2 blocks East and 3 blocks North, or 5 blocks away.
* R2, R2, R2 leaves you 2 blocks due South of your starting position, which is 2 blocks away.
* R5, L5, R5, R3 leaves you 12 blocks away.

How many blocks away is Easter Bunny HQ?
*/
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <stdlib.h>
#include <util.h>

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2016/day_1.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_1.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static uint32_t part_1(char *input)
{
  int32_t x = 0, y = 0;
  enum
  {
    NORTH,
    EAST,
    SOUTH,
    WEST
  } dir = NORTH;
  do {
    switch (*(input++)) {
    case 'R': {
      uint32_t dist = (uint32_t)((*(input++)) - '0');
      uint32_t next = (uint32_t)((*(input++)) - '0');
      while (next < 10) {
        dist = dist * 10 + next;
        next = (uint32_t)((*(input++)) - '0');
      }
      switch (dir) {
      case NORTH:
        dir = EAST;
        x += dist;
        break;
      case EAST:
        dir = SOUTH;
        y -= dist;
        break;
      case SOUTH:
        dir = WEST;
        x -= dist;
        break;
      case WEST:
        dir = NORTH;
        y += dist;
        break;
      }
    } break;
    case 'L': {
      uint32_t dist = (uint32_t)((*(input++)) - '0');
      uint32_t next = (uint32_t)((*(input++)) - '0');
      while (next < 10) {
        dist = dist * 10 + next;
        next = (uint32_t)((*(input++)) - '0');
      }
      switch (dir) {
      case NORTH:
        dir = WEST;
        x -= dist;
        break;
      case EAST:
        dir = NORTH;
        y += dist;
        break;
      case SOUTH:
        dir = EAST;
        x += dist;
        break;
      case WEST:
        dir = SOUTH;
        y -= dist;
        break;
      }
      break;
    }
    default:
      goto end;
    }
    if (*input == ',') ++input;
    if (*input == ' ') ++input;
  } while (*input != '\0');
end:
  return (uint32_t)(abs(x) + abs(y));
}

static void t_part_1(void)
{
  REQUIRE(part_1("R2, L3") == 5);
  REQUIRE(part_1("R2, R2, R2") == 2);
  REQUIRE(part_1("R5, L5, R5, R3") == 12);
  REQUIRE(part_1(INPUT) == 279);  // 23 was not the right answer.
}

static void t_part_2(void)
{
  /* REQUIRE(part_2(")") == 1); */
  /* REQUIRE(part_2("()())") == 5); */
  /* REQUIRE(part_2(INPUT) == 1795); */
}

static void b_part_1(void)
{
  int32_t const answer = part_1(INPUT);
  black_box(&answer);
}

static void b_part_2(void)
{
  /* uint32_t const answer = part_2(INPUT); */
  /* black_box(&answer); */
}

static Case const TESTS[] = {
  {"part_1", t_part_1},
  {"part_2", t_part_2},
};

static Case const BENCHES[] = {
  {"part_1", b_part_1},
  {"part_2", b_part_2},

};

Day const DAY_2016_1 = {
  .name      = "2016_day_1",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
