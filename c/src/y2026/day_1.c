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

static void solve(char const *input_str, uint32_t output[2])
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
