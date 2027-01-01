#pragma once

/* Every day the runner knows about, in run order. To add a day, define its `Day` global
 * in the day's file, then add it to both lists below.
 *
 * Include this from main.c only: it defines the DAYS array. */

#include "harness.h"

extern Day const DAY_2015_1, DAY_2015_2;
extern Day const DAY_2016_1, DAY_2016_2, DAY_2016_3, DAY_2016_4, DAY_2016_6, DAY_2016_7;
extern Day const DAY_2021_1, DAY_2021_2, DAY_2021_3, DAY_2021_4, DAY_2021_5, DAY_2021_6;
extern Day const DAY_2026_1, DAY_2026_2, DAY_2026_3, DAY_2026_4, DAY_2026_5, DAY_2026_6,
  DAY_2026_8;

static Day const *const DAYS[] = {
  // ========== 2015 ==========
  &DAY_2015_1,
  &DAY_2015_2,
  // ========== 2016 ==========
  &DAY_2016_1,
  &DAY_2016_2,
  &DAY_2016_3,
  &DAY_2016_4,
  &DAY_2016_6,
  &DAY_2016_7,
  // ========== 2021 ==========
  &DAY_2021_1,
  &DAY_2021_2,
  &DAY_2021_3,
  &DAY_2021_4,
  &DAY_2021_5,
  &DAY_2021_6,
  // ========== 2026 ==========
  &DAY_2026_1,
  &DAY_2026_2,
  &DAY_2026_3,
  &DAY_2026_4,
  &DAY_2026_5,
  &DAY_2026_6,
  &DAY_2026_8,
};
