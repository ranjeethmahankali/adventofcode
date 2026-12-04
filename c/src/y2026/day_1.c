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

static int cmp_u32(void const *a, void const *b)
{
  uint32_t const aval = *((uint32_t const *)a);
  uint32_t const bval = *((uint32_t const *)b);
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
  uint32_t *nums = parse(input_str);
  qsort(nums, arr_len(nums), sizeof(*nums), cmp_u32);
  uint32_t low_count[3] = {UINT32_MAX, UINT32_MAX, UINT32_MAX}, high_count[3] = {0};
  uint32_t low_best[3] = {0}, high_best[3] = {0};
  uint32_t const *end = arr_end(nums);
  for (uint32_t *it = nums; it < end;) {
    uint32_t id    = *it;
    uint32_t count = 0;
    while (*(++it) == id) {
      ++count;
    }
    {  // Check if this is top 3 lowest.
      uint32_t inserted_at = 3;
      for (uint32_t i = 0; i < 3; ++i) {
        if (count < low_count[i]) {
          low_count[i] = count;
          low_best[i]  = id;
          inserted_at  = i;
          break;
        }
      }
      for (uint32_t i = inserted_at; i < 2; ++i) {  // Sort the top 3 if needed.
        if (low_count[i] < low_count[i + 1]) {
          uint32_t temp    = low_count[i];
          low_count[i]     = low_count[i + 1];
          low_count[i + 1] = temp;
          temp             = low_best[i];
          low_best[i]      = low_best[i + 1];
          low_best[i + 1]  = temp;
        }
      }
    }
    {  // Check if this is top 3 highest.
      uint32_t inserted_at = 3;
      for (uint32_t i = 0; i < 3; ++i) {
        if (count > high_count[i]) {
          high_count[i] = count;
          high_best[i]  = id;
          inserted_at   = i;
          break;
        }
      }
      for (uint32_t i = inserted_at; i < 2; ++i) {  // Sort the top 3 if needed.
        if (high_count[i] > high_count[i + 1]) {
          uint32_t temp     = high_count[i];
          high_count[i]     = high_count[i + 1];
          high_count[i + 1] = temp;
          temp              = high_best[i];
          high_best[i]      = high_best[i + 1];
          high_best[i + 1]  = temp;
        }
      }
    }
  }
  // Compute products.
  output[0] = high_best[0] * high_best[1] * high_best[2];
  output[1] = low_best[0] * low_best[1] * low_best[2];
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
