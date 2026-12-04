// Fake day: sums numbers, to exercise the harness. Not a puzzle.

#include <stdint.h>
#include <stdio.h>

#include "case.h"
#include "container.h"
#include "macros.h"

static uint64_t sum_to(uint64_t n)
{
  uint64_t *values = NULL;
  for (uint64_t i = 1; i <= n; ++i)
    REQUIRE(arr_push(values, i) == OK);
  uint64_t total = 0;
  for (size_t i = 0; i < arr_len(values); ++i)
    total += values[i];
  arr_free(values);
  return total;
}

static void t_sum_small(void)
{
  REQUIRE(sum_to(0) == 0);
  REQUIRE(sum_to(1) == 1);
  REQUIRE(sum_to(10) == 55);
}

static void t_sum_large(void)
{ REQUIRE(sum_to(100000) == 5000050000u); }

static void b_sum_large(void)
{
  uint64_t const total = sum_to(100000);
  black_box(&total);
}

void register_0000_day_1(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"0000_day1_sum_small", t_sum_small})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"0000_day1_sum_large", t_sum_large})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"0000_day1_sum_large", b_sum_large})) == OK);
}
