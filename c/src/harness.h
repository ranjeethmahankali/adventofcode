#pragma once

#include <stddef.h>

#if defined(_MSC_VER) && !defined(__clang__)
#include <intrin.h>  // _ReadWriteBarrier
#endif

/**
 * A named test or bench. The name is shown to users and matched by filters, e.g.
 * "2026_day4_part_1".
 */
typedef struct
{
  char const *name;
  void (*run)(void);
} Case;

/** The number of elements in an array. Only for real arrays, not pointers. */
#define ARRAY_LEN(a) (sizeof(a) / sizeof((a)[0]))

/**
 * One puzzle day: its tests and benches, and optionally a setup and a teardown. Each day
 * file defines one as a global, e.g. `Day const DAY_2026_2`, and days.h lists them all.
 *
 * Case names are short, e.g. "part_1". The runner shows them prefixed with the day's
 * name, e.g. "2026_day_2_part_1", and matches filters against that full name.
 */
typedef struct
{
  char const *name;  // e.g. "2026_day_2". Starts with the year.
  /* Each pass (tests, then benches) calls setup before the day's first selected case and
   * teardown after its last. Neither is called for a day with no selected cases in that
   * pass. Either may be NULL. */
  void (*setup)(void);
  void (*teardown)(void);
  Case const *tests;
  size_t      n_tests;
  Case const *benches;
  size_t      n_benches;
} Day;

/**
 * Makes the compiler assume the memory at `p` is read, so benches can't have their work
 * optimized away. Call it on the result of the work being measured.
 */
static inline void black_box(void const *p)
{
#if defined(_MSC_VER) && !defined(__clang__)
  // MSVC has no inline asm on x64. Storing to a volatile makes `p` escape, and the
  // barrier stops the compiler from moving memory accesses across this point.
  static void const *volatile sink;
  sink = p;
  _ReadWriteBarrier();
#else
  __asm__ volatile("" : : "r"(p) : "memory");
#endif
}

/** The length of the longest name among the `n` cases, for aligning output. */
int case_name_width(Case const *cases, size_t n);

/**
 * Prints the case name padded to `width` and flushes, so that if the case aborts, the
 * error message appears right after the name of the case that caused it.
 */
void print_case_name(Case const *c, int width);

/**
 * Runs each of the `n` cases, printing its name and then PASS. A failing case aborts the
 * program.
 */
void run_tests(Case const *cases, size_t n, int width);
