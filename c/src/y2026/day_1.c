#include <stdint.h>

#include <case.h>
#include <stdio.h>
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

static void solve(char const *input, size_t output[2])
{
  (void)input;
  (void)output;
  REQUIRE(false);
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
    size_t output[2] = {0};
    solve(EXAMPLE, output);
    REQUIRE(output[0] == 186276 && output[1] == 193050);
  }
  {
    char const *input = read_input_once();
    REQUIRE(input != NULL);
    size_t output[2] = {0};
    solve(input, output);
    REQUIRE(output[0] == 392977760 && output[1] == 93999312);
  }
}

static void b_part_1_and_2()
{
  REQUIRE(false);
}

void register_2026_day_1(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day1_part_1_and_2", t_part_1_and_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day1_part_1_and_2", b_part_1_and_2})) == OK);
}
