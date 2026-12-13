// clang-format off
/**
--- Day 1: Dusty Shed ---

"So, you know how we've been having such bad weather?" The Elf's hat is almost blown off her head as she leads you further into the
outskirts of the North Pole complex. "The planes haven't been able to fly for a while, which means we're getting quite low on supplies. If
we don't get new parts soon, we won't have time to make all the presents for Christmas!"

She leads you around a corner and toward a building you've never been inside. "Of course, we haven't always used planes." You almost trip
over a long piece of metal as she slowly pushes open a rusty door on the side of the building. It takes your vision a few moments to adjust
to the darkness; at first, all you can make out is dust and cobwebs.

"That brings us to our backup plan." You finally manage to resolve the large machine in the middle of the room: it's a giant Christmas
train! Elves are hurriedly cleaning, organizing, loading, and otherwise preparing the train for immediate departure.

The Elf carefully leads you through the chaos. "There's an old rail network that reaches enough of the important facilities near here to get
us what we need, if you're quick." Clearly, the Elves have already decided that you will be going on this mission.

To save Christmas, the Elves need you to return with the supplies they need by December 12th.

Collect stars by solving puzzles. Two puzzles will be made available on each day; the second puzzle is unlocked when you complete the
first. Each puzzle grants one star. Good luck!

There are only six more types of things that the Elves need to find and load on the train before it can depart. All of the crates, tanks, boxes,
and bins are labeled with the ID number of the type of thing they contain; the Elves have even found a list of each container's ID number
(your puzzle input) for you to reference.

Unfortunately, although there was clearly a careful inventory management system at work here once, those records seem to have been
lost, and so nobody remembers what each ID actually means.

You approach a group of Elves searching for the contraptions, gizmos, and apparatuses. They have had no luck searching through the
hundreds of crates, but one of the Elves seems to recall that they used to have a lot of apparatuses and gizmos and contraptions.

Maybe there's a faster way to find what they're looking for: identify the three most common IDs in the list. For example:

57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76

In this list, the three most common IDs are 76, 57, and 43. Surely, these are the IDs for the gizmos, contraptions, and apparatuses!
(Multiplying these IDs together gives 186276.)

Analyze your list of IDs. What do you get if you multiply together the three IDs which appear most often?

--- Part Two ---

That worked perfectly! The Elves quickly locate all the contraptions, apparatuses, and gizmos they need.

While they're loaded onto the train, you go to help the Elves looking for the remaining three types of things they need: thingamabobs,
thingamajigs, and screws. One of the Elves vaguely recalls her grandfather complaining about how he had to walk all the way across the
shed every time he needed a thingamajig, thingamabob, or a screw, since there were always so few containers of each.

This time, you'll need to identify the three least common IDs in the list. In the example list above, the three least common IDs are 45, 78,
and 55; these multiply together to produce 193050.

Analyze your list of IDs again. What do you get if you multiply together the three IDs which appear least often?

 */
// clang-format on

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <harness.h>
#include <util.h>

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2026/day_1.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2026/day_1.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

static inline uint32_t *parse(char *input_str)
{
  StrView input  = sv_from_str(input_str);
  input          = sv_trim(input);
  uint32_t *nums = NULL;
  while (!sv_is_empty(input)) {
    StrView  line  = sv_split_line(&input);
    uint32_t base  = 1;
    uint32_t value = 0;
    for (char *c = line.end - 1; c >= line.start; --c) {
      value += (uint32_t)(*c - '0') * base;
      base *= 10;
    }
    arr_push(nums, value);
  }
  return nums;
}

typedef struct
{
  uint32_t key;
  uint32_t value;
} Count;

static int cmp_count(void const *a, void const *b)
{
  uint32_t const aval = ((Count const *)a)->value;
  uint32_t const bval = ((Count const *)b)->value;
  if (aval < bval) {
    return -1;
  }
  else if (aval == bval) {
    return 0;
  }
  else {
    return 1;
  }
}

static int cmp_count_reverse(void const *a, void const *b)
{
  uint32_t const aval = ((Count const *)a)->value;
  uint32_t const bval = ((Count const *)b)->value;
  if (aval < bval) {
    return 1;
  }
  else if (aval == bval) {
    return 0;
  }
  else {
    return -1;
  }
}

static void solve(char *input_str, uint32_t output[2])
{
  uint32_t       *nums     = parse(input_str);
  uint32_t const *nums_end = arr_end(nums);
  Count          *counts   = NULL;
  for (uint32_t *it = nums; it < nums_end; ++it) {
    Count *entry = hmap_get_or_put(counts, *it, 0);
    entry->value += 1;
  }
  size_t const n_counts = hmap_len(counts);
  REQUIRE_WITH_MSG(n_counts > 2, "Solution requires at least 3");
  Count high[3] = {0}, low[3] = {0};
  memcpy(high, counts, 3 * sizeof(Count));
  memcpy(low, counts, 3 * sizeof(Count));
  qsort(high, 3, sizeof(Count), cmp_count);
  qsort(low, 3, sizeof(Count), cmp_count_reverse);
  Count const *counts_end = counts + n_counts;
  for (Count *c = counts + 3; c < counts_end; ++c) {
    if (c->value > high[0].value) {
      high[0] = *c;
      for (size_t i = 0; i < 2; i++) {
        if (high[i].value > high[i + 1].value) {
          Count temp  = high[i];
          high[i]     = high[i + 1];
          high[i + 1] = temp;
        }
      }
    }
    if (c->value < low[0].value) {
      low[0] = *c;
      for (size_t i = 0; i < 2; i++) {
        if (low[i].value < low[i + 1].value) {
          Count temp = low[i];
          low[i]     = low[i + 1];
          low[i + 1] = temp;
        }
      }
    }
  }
  // Sort the counts. The hashtable will go out of sync, but we don't care anymore.
  output[0] = high[0].key * high[1].key * high[2].key;
  output[1] = low[0].key * low[1].key * low[2].key;
  hmap_free(counts);
  arr_free(nums);
}

static char EXAMPLE[] =
  "57\n"
  "57\n"
  "55\n"
  "57\n"
  "76\n"
  "78\n"
  "57\n"
  "45\n"
  "43\n"
  "78\n"
  "43\n"
  "76\n"
  "43\n"
  "78\n"
  "57\n"
  "45\n"
  "57\n"
  "76\n"
  "43\n"
  "43\n"
  "76\n";

static void t_part_1_and_2(void)
{
  {
    uint32_t output[2] = {0};
    solve(EXAMPLE, output);
    REQUIRE(output[0] == 186276 && output[1] == 193050);
  }
  {
    uint32_t output[2] = {0};
    solve(INPUT, output);
    REQUIRE(output[0] == 392977760 && output[1] == 93999312);
  }
}

static void b_part_1_and_2(void)
{
  uint32_t output[2] = {0};
  solve(INPUT, output);
  black_box(output);
}

static Case const TESTS[] = {
  {"part_1_and_2", t_part_1_and_2},
};

static Case const BENCHES[] = {
  {"part_1_and_2", b_part_1_and_2},
};

Day const DAY_2026_1 = {
  .name      = "2026_day_1",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
