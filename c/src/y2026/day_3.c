// clang-format off
/**
--- Day 3: Foggy Forest ---

The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest quality petrichor possible. The
best petrichor comes from natural forests, but the Elves are having trouble remembering whether this part of the forest is natural or
artificial.

The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them to sometimes appear in
predictable arrangements. Even if the forest has been left unattended for a while, these predictable arrangements can sometimes still be
detected.

That's where you come in. The Elves hand you a map of all of the trees in the area (your puzzle input).

The map is a grid where each position either contains a tree (#) or just ground (.). Your job is to count the number of times that four trees
occur exactly at the four corners of a grid-aligned square.

For example, each of these small maps contains one square:

#...#
.....
.....
.....
#...#

.#..#
.....
.....
.#..#

.....
.....
.....
.##..
.##..
.....

#.###
.##.#
##.##
.#.#.
.##.#

These maps each contain two squares:

#..#
.##.
.##.
#..#

#...#
.....
..#.#
.....
#.#.#

#...#..
.......
..#...#
.......
#...#..
.......
..#...#

.##..
.##.#
.....
#.##.
..##.

This map contains 5 squares (four small and one large):

#.#.#
.....
#.#.#
.....
#.#.#

This map contains 30 squares:

#####
#####
#####
#####
#####

Analyze your map of all the trees in the area. How many squares does the map contain?

--- Part Two ---

As you're finishing your analysis, one of the Elves points out that the local afforestation protocols don't actually require that the trees be
planted in a grid-aligned way. The resulting squares might be rotated!

Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, these maps each contain one
square:

#...#
.....
.....
.....
#...#

.#...
....#
.....
#....
...#.

..#..
.....
#...#
.....
..#..

....#..
.......
#......
.......
......#
.......
..#....

These maps each contain 6 squares (four small squares, a medium square, and a large square):

#..#..#
.......
.......
#..#..#
.......
.......
#..#..#

..#....
....#..
.#....#
...#...
#....#.
..#....
....#..

This map contains 5 squares:

#.###
.##.#
##.##
.#.#.
.##.#

This map contains 196 squares:

#######
#######
#######
#######
#######
#######
#######

Analyze your map again. Allowing for rotated squares, how many squares does the map contain?

 */
// clang-format on

#include <case.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <util.h>

static inline char const *read_input_once(void)
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2026/day_3.txt");
  }
  return INPUT;
}

typedef struct
{
  uint32_t x;
  uint32_t y;
} Point;

typedef struct
{
  Point      *trees;
  char const *map;
  uint32_t    cols;
  uint32_t    rows;
} Forest;

static Forest forest_parse(char const *input_str)
{
  StrView        input = sv_trim(sv_from_str((char *)input_str));
  size_t const   len   = sv_len(input);
  char const    *end   = input.start + len;
  char          *found = (char *)memchr(input.start, '\n', len);
  uint32_t const cols  = (uint32_t)(found - input.start);
  Point         *trees = NULL;
  uint32_t       rows  = 0;
  for (char const *row_start = input.start; row_start < end;
       row_start += (cols + 1), ++rows) {
    char const *row_end = row_start + cols;
    if (row_end < end) {
      REQUIRE_WITH_MSG(*row_end == '\n', "End of this row is not a new line");
    }
    uint32_t col = 0;
    for (char const *c = row_start; c < row_end; ++c, ++col) {
      if (*c == '#') {
        Point p = (Point) {.x = col, .y = rows};
        arr_push(trees, p);
      }
      REQUIRE_WITH_MSG(*c != '\n', "New line found in the middle of the row");
    }
  }
  return (Forest) {.cols = cols, .rows = rows, .trees = trees, .map = input.start};
}

static bool forest_has_tree_at(Forest *f, uint32_t const x, uint32_t const y)
{
  return x < f->cols && y < f->rows && f->map[(f->cols + 1) * y + x] == '#';
}

static void forest_free(Forest *f)
{
  arr_free(f->trees);
}

static uint32_t part_1(char const *input_str)
{
  Forest   f            = forest_parse(input_str);
  uint32_t square_count = 0;
  for (Point *p = f.trees; p < arr_end(f.trees); ++p) {
    uint32_t const xleft = p->x;
    uint32_t const ytop  = p->y;
    uint32_t const xstop = f.cols - xleft;
    uint32_t const ystop = f.rows - ytop;
    uint32_t       span  = xstop;
    if (ystop < span) {
      span = ystop;
    }
    uint32_t const stop = xleft + span;
    uint32_t       edge = 1;
    for (uint32_t xright = xleft + edge; xright < stop; ++xright, ++edge) {
      uint32_t ybottom = ytop + edge;
      if (forest_has_tree_at(&f, xright, ytop) &&
          forest_has_tree_at(&f, xleft, ybottom) &&
          forest_has_tree_at(&f, xright, ybottom)) {
        ++square_count;
      }
    }
  }
  forest_free(&f);
  return square_count;
}

static uint32_t part_2(char const *input_str)
{
  Forest   f            = forest_parse(input_str);
  uint32_t square_count = 0;
  for (Point *tree = f.trees; tree < arr_end(f.trees); ++tree) {
    uint32_t yoffset = f.rows - tree->y;
    if (tree->x < yoffset) {
      yoffset = tree->x;
    }
    uint32_t const ymax = tree->y + yoffset + 1;
    for (Point *next_tree = tree + 1; next_tree < arr_end(f.trees) && next_tree->y < ymax;
         ++next_tree) {
      if (next_tree->x <= tree->x) {
        continue;
      }
      int32_t const dy = (int32_t)(next_tree->x) - (int32_t)(tree->x);
      int32_t const dx = (int32_t)(tree->y) - (int32_t)(next_tree->y);
      if (forest_has_tree_at(&f,
                             (uint32_t)((int32_t)(tree->x) + dx),
                             (uint32_t)((int32_t)(tree->y) + dy)) &&
          forest_has_tree_at(&f,
                             (uint32_t)((int32_t)(next_tree->x) + dx),
                             (uint32_t)((int32_t)(next_tree->y) + dy))) {
        ++square_count;
      }
    }
  }
  forest_free(&f);
  return square_count;
}

static void t_part_1(void)
{
  REQUIRE(1 == part_1("#...#\n"
                      ".....\n"
                      ".....\n"
                      ".....\n"
                      "#...#\n"));
  REQUIRE(1 == part_1(".#..#\n"
                      ".....\n"
                      ".....\n"
                      ".#..#\n"
                      ".....\n"));
  REQUIRE(1 == part_1(".....\n"
                      ".....\n"
                      ".##..\n"
                      ".##..\n"
                      ".....\n"));
  REQUIRE(1 == part_1("#.###\n"
                      ".##.#\n"
                      "##.##\n"
                      ".#.#.\n"
                      ".##.#\n"));
  REQUIRE(2 == part_1("#..#\n"
                      ".##.\n"
                      ".##.\n"
                      "#..#\n"));
  REQUIRE(2 == part_1("#...#\n"
                      ".....\n"
                      "..#.#\n"
                      ".....\n"
                      "#.#.#\n"));
  REQUIRE(2 == part_1("#...#..\n"
                      ".......\n"
                      "..#...#\n"
                      ".......\n"
                      "#...#..\n"
                      ".......\n"
                      "..#...#\n"));
  REQUIRE(2 == part_1(".##..\n"
                      ".##.#\n"
                      ".....\n"
                      "#.##.\n"
                      "..##.\n"));
  REQUIRE(5 == part_1("#.#.#\n"
                      ".....\n"
                      "#.#.#\n"
                      ".....\n"
                      "#.#.#\n"));
  REQUIRE(30 == part_1("#####\n"
                       "#####\n"
                       "#####\n"
                       "#####\n"
                       "#####\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(part_1(input) == 340);
}

static void t_part_2(void)
{
  REQUIRE(1 == part_2("#...#\n"
                      ".....\n"
                      ".....\n"
                      ".....\n"
                      "#...#\n"));
  REQUIRE(1 == part_2(".#...\n"
                      "....#\n"
                      ".....\n"
                      "#....\n"
                      "...#.\n"));
  REQUIRE(1 == part_2("..#..\n"
                      ".....\n"
                      "#...#\n"
                      ".....\n"
                      "..#..\n"));
  REQUIRE(1 == part_2("....#..\n"
                      ".......\n"
                      "#......\n"
                      ".......\n"
                      "......#\n"
                      ".......\n"
                      "..#....\n"));
  REQUIRE(6 == part_2("#..#..#\n"
                      ".......\n"
                      ".......\n"
                      "#..#..#\n"
                      ".......\n"
                      ".......\n"
                      "#..#..#\n"));
  REQUIRE(6 == part_2("..#....\n"
                      "....#..\n"
                      ".#....#\n"
                      "...#...\n"
                      "#....#.\n"
                      "..#....\n"
                      "....#..\n"));
  REQUIRE(5 == part_2("#.###\n"
                      ".##.#\n"
                      "##.##\n"
                      ".#.#.\n"
                      ".##.#\n"));
  REQUIRE(196 == part_2("#######\n"
                        "#######\n"
                        "#######\n"
                        "#######\n"
                        "#######\n"
                        "#######\n"
                        "#######\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(part_2(input) == 1353);
}

static void b_part_1(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t answer = part_1(input);
  black_box(&answer);
}

static void b_part_2(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t answer = part_2(input);
  black_box(&answer);
}

void register_2026_day_3(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_3_part_1", t_part_1})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_3_part_1", b_part_1})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_3_part_2", t_part_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_3_part_2", b_part_2})) == OK);
}
