#include <stdint.h>

#include <case.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <util.h>

// STATIC is intentional. We want this linked separately in each translation unit.
static inline char const *read_input_once()
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_contents("inputs/2026/day_1.txt");
  }
  return INPUT;
}

static inline uint32_t *parse(char const *input_str)
{
  StrView input  = sv_from_str((char *)input_str);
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

static void solve(char const *input_str, uint32_t output[2])
{
  uint32_t       *nums   = parse(input_str);
  uint32_t const *end    = arr_end(nums);
  Count          *counts = NULL;
  for (uint32_t *it = nums; it < end; ++it) {
    Count *entry = hmap_get_or_put(counts, *it, 0);
    entry->value += 1;
  }
  // Sort the counts. The hashtable will go out of sync, but we don't care anymore.
  size_t const n_counts = hmap_len(counts);
  qsort(counts, n_counts, sizeof(Count), cmp_count);
  output[1] = counts[0].key * counts[1].key * counts[2].key;
  output[0] =
    counts[n_counts - 1].key * counts[n_counts - 2].key * counts[n_counts - 3].key;
  hmap_free(counts);
}

static const char EXAMPLE[] =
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

static void t_part_1_and_2()
{
  {
    uint32_t output[2] = {0};
    solve(EXAMPLE, output);
    REQUIRE(output[0] == 186276 && output[1] == 193050);
  }
  {
    char const *input = read_input_once();
    REQUIRE(input != NULL);
    uint32_t output[2] = {0};
    solve(input, output);
    REQUIRE(output[0] == 392977760 && output[1] == 93999312);
  }
}

static void b_part_1_and_2()
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t output[2] = {0};
  solve(input, output);
  black_box(output);
}

void register_2026_day_1(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day1_part_1_and_2", t_part_1_and_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day1_part_1_and_2", b_part_1_and_2})) == OK);
}
