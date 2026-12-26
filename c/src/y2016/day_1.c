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

--- Part Two ---

Then, you notice the instructions continue on the back of the Recruiting Document. Easter Bunny HQ is actually at the first location you
visit twice.

For example, if your instructions are R8, R4, R4, R8, the first location you visit twice is 4 blocks away, due East.

How many blocks away is the first location you visit twice?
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

static inline char *parse_distance(char *input, uint32_t *dist)
{
  *dist         = (uint32_t)((*(input++)) - '0');
  uint32_t next = (uint32_t)(*input - '0');
  while (next < 10) {
    *dist = *dist * 10 + next;
    next  = (uint32_t)(*(++input) - '0');
  }
  return *input == '\0' ? input : input + 1;  // Don't step past the end of the string.
}

typedef enum
{
  NORTH,
  EAST,
  SOUTH,
  WEST
} Dir;

static inline void turn_right_and_walk(Dir *dir, int32_t *x, int32_t *y, uint32_t dist)
{
  switch (*dir) {
  case NORTH:
    *dir = EAST;
    *x += (int32_t)dist;
    break;
  case EAST:
    *dir = SOUTH;
    *y -= (int32_t)dist;
    break;
  case SOUTH:
    *dir = WEST;
    *x -= (int32_t)dist;
    break;
  case WEST:
    *dir = NORTH;
    *y += (int32_t)dist;
    break;
  }
}

static inline void turn_left_and_walk(Dir *dir, int32_t *x, int32_t *y, uint32_t dist)
{
  switch (*dir) {
  case NORTH:
    *dir = WEST;
    *x -= (int32_t)dist;
    break;
  case EAST:
    *dir = NORTH;
    *y += (int32_t)dist;
    break;
  case SOUTH:
    *dir = EAST;
    *x += (int32_t)dist;
    break;
  case WEST:
    *dir = SOUTH;
    *y -= (int32_t)dist;
    break;
  }
}

static uint32_t part_1(char *input)
{
  int32_t x = 0, y = 0;
  Dir     dir = NORTH;
  do {
    switch (*(input++)) {
    case 'R': {
      uint32_t dist = 0;
      input         = parse_distance(input, &dist);
      turn_right_and_walk(&dir, &x, &y, dist);
    } break;
    case 'L': {
      uint32_t dist = 0;
      input         = parse_distance(input, &dist);
      turn_left_and_walk(&dir, &x, &y, dist);
      break;
    }
    default:
      goto end;
    }
    if (*input == ' ') ++input;
  } while (*input != '\0');
end:
  return (uint32_t)(abs(x) + abs(y));
}

typedef struct
{
  int32_t x;
  int32_t y;
  int32_t span;
  enum
  {
    VERT,
    HORZ
  } orientation;
} Line;

// Finds the first point of 'a' that is reached when walking along 'b' from its start.
static inline bool check_intersection(Line *a, Line *b, int32_t *ix, int32_t *iy)
{
  if (a->orientation == b->orientation) {
    bool    check = false;
    int32_t a_start, a_end, b_start, b_end;
    switch (a->orientation) {
    case VERT:
      check   = a->x == b->x;
      a_start = a->y;
      a_end   = a_start + a->span;
      b_start = b->y;
      b_end   = b_start + b->span;
      break;
    case HORZ:
      check   = a->y == b->y;
      a_start = a->x;
      a_end   = a_start + a->span;
      b_start = b->x;
      b_end   = b_start + b->span;
      break;
    }
    if (check) {
      if (a_start > a_end) {  // Make 'a' canonical. Leave 'b' as is.
        int32_t temp = a_end;
        a_end        = a_start;
        a_start      = temp;
      }
      if (b_start <= a_end && b_start >= a_start) {
        *ix = b->x;
        *iy = b->y;
        return true;
      }
      // 'b' starts outside 'a', so it can only enter through the end of 'a' it faces.
      int32_t entry;
      if (b_start < a_start && b_end >= a_start) { entry = a_start; }
      else if (b_start > a_end && b_end <= a_end) {
        entry = a_end;
      }
      else {
        return false;
      }
      *ix = a->orientation == HORZ ? entry : a->x;
      *iy = a->orientation == VERT ? entry : a->y;
      return true;
    }
    return false;
  }
  else {
    switch (a->orientation) {
    case VERT: {  // b->orientation is HORZ
      int32_t y0 = a->y, y1 = a->y + a->span;
      if (y0 > y1) {  // Canonicalize
        int32_t temp = y0;
        y0           = y1;
        y1           = temp;
      }
      int32_t x0 = b->x, x1 = b->x + b->span;
      if (x0 > x1) {  // Canonicalize
        int32_t temp = x0;
        x0           = x1;
        x1           = temp;
      }
      if (b->y >= y0 && b->y <= y1 && a->x >= x0 && a->x <= x1) {
        *ix = a->x;
        *iy = b->y;
        return true;
      }
      else {
        return false;
      }
      break;
    }
    case HORZ: {
      int32_t x0 = a->x, x1 = a->x + a->span;
      if (x0 > x1) {  // Canonicalize
        int32_t temp = x0;
        x0           = x1;
        x1           = temp;
      }
      int32_t y0 = b->y, y1 = b->y + b->span;
      if (y0 > y1) {  // Canonicalize
        int32_t temp = y0;
        y0           = y1;
        y1           = temp;
      }
      if (b->x >= x0 && b->x <= x1 && a->y >= y0 && a->y <= y1) {
        *ix = b->x;
        *iy = a->y;
        return true;
      }
      else {
        return false;
      }
      break;
    }
    }
  }
  return false;
}

static inline void assing_dir_span(Dir dir, uint32_t span, Line *dst)
{
  switch (dir) {
  case NORTH:
    dst->orientation = VERT;
    dst->span        = (int32_t)span;
    break;
  case EAST:
    dst->orientation = HORZ;
    dst->span        = (int32_t)span;
    break;
  case SOUTH:
    dst->orientation = VERT;
    dst->span        = -(int32_t)span;
    break;
  case WEST:
    dst->orientation = HORZ;
    dst->span        = -(int32_t)span;
    break;
  }
}

// Finds the first already visited location when walking along 'line'. The last of the
// 'lines' is skipped, because it always shares a corner with 'line'.
static inline bool find_first_visited(Line *lines, Line *line, int32_t *ix, int32_t *iy)
{
  if (arr_is_empty(lines)) return false;
  int32_t     nearest  = INT32_MAX;
  Line const *line_end = arr_end(lines) - 1;
  for (Line *l = lines; l < line_end; ++l) {
    int32_t cx, cy;
    if (check_intersection(l, line, &cx, &cy)) {
      int32_t const walked = abs(cx - line->x) + abs(cy - line->y);
      if (walked < nearest) {
        nearest = walked;
        *ix     = cx;
        *iy     = cy;
      }
    }
  }
  return nearest != INT32_MAX;
}

static uint32_t part_2(char *input)
{
  int32_t x = 0, y = 0;
  Dir     dir   = NORTH;
  Line   *lines = NULL;
  int32_t ix = 0, iy = 0;
  do {
    switch (*(input++)) {
    case 'R': {
      uint32_t dist = 0;
      input         = parse_distance(input, &dist);
      Line line     = {.x = x, .y = y};
      turn_right_and_walk(&dir, &x, &y, dist);
      assing_dir_span(dir, dist, &line);
      if (find_first_visited(lines, &line, &ix, &iy)) goto end;
      arr_push(lines, line);
    } break;
    case 'L': {
      uint32_t dist = 0;
      input         = parse_distance(input, &dist);
      Line line     = {.x = x, .y = y};
      turn_left_and_walk(&dir, &x, &y, dist);
      assing_dir_span(dir, dist, &line);
      if (find_first_visited(lines, &line, &ix, &iy)) goto end;
      arr_push(lines, line);
      break;
    }
    default:
      goto end;
    }
    if (*input == ' ') ++input;
  } while (*input != '\0');
end:
  arr_free(lines);
  return (uint32_t)(abs(ix) + abs(iy));
}

static void t_part_1(void)
{
  REQUIRE(part_1("R2, L3") == 5);
  REQUIRE(part_1("R2, R2, R2") == 2);
  REQUIRE(part_1("R5, L5, R5, R3") == 12);
  REQUIRE(part_1("R2, L13") == 15);  // Ends with a multi-digit number.
  REQUIRE(part_1(INPUT) == 279);
}

static void t_part_2(void)
{
  REQUIRE(part_2("R8, R4, R4, R8") == 4);
  // The last line crosses two others, the more recent one first.
  REQUIRE(part_2("R10, L10, L10, L8, L6, L4, L3, L10") == 5);
  // The last line overlaps the first one, which has a negative span.
  REQUIRE(part_2("L5, R2, L3, L2, L5") == 5);
  // The last line completely covers the first one.
  REQUIRE(part_2("L5, R2, R8, R2, R10") == 0);
  REQUIRE(part_2(INPUT) == 163);
}

static void b_part_1(void)
{
  uint32_t const answer = part_1(INPUT);
  black_box(&answer);
}

static void b_part_2(void)
{
  uint32_t const answer = part_2(INPUT);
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

Day const DAY_2016_1 = {
  .name      = "2016_day_1",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
